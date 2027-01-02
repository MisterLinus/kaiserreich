//! Das Spielerpaket (Phase 3, Schritt 10).
//!
//! Die Spielleitung erstellt für einen Spieler eine Datei
//! `<Name>.kaiserreich-paket`. Darin steht nur, was dieser Spieler sehen
//! darf: Geheimes ist herausgeschnitten, nicht nur versteckt. Es fehlen
//! Bearbeitungsstände, die Lese-Ecke der Spielleitung, Präsentationen,
//! Papierkorb, Kanka-Daten und alles außerhalb der Arbeitsbereiche.
//!
//! Aufbau der Datei:
//!
//! ```text
//! "KRPAKET" 0x01 | Länge des Kopfs (u32, little endian) | Kopf (JSON)
//! danach: ein Zip-Archiv, mit dem Kontoschlüssel verschlüsselt (krypto.rs)
//! ```
//!
//! Der Kopf ist offen. Er enthält nur Namen, Kennungen und das Konto des
//! Spielers mit seinen verschlossenen Fächern, wie in `konten.toml`. Ohne
//! Passwort oder Startkennwort lässt sich der Rest nicht lesen.
//!
//! **Bilder:** Jedes Bild, das irgendwo im Arbeitsbereich benutzt wird, reist
//! mit. Was der Spieler noch nicht sehen darf, ist zusätzlich mit einem
//! eigenen Schlüssel je Bild verschlossen. Wird es später freigegeben, reist
//! nur noch dieser Schlüssel (ab Schritt 12 über den Server, bis dahin im
//! nächsten Paket). Bilder, die nirgends benutzt werden, bleiben daheim.
//!
//! **Nur Änderungen:** Die Spielleitung merkt sich je Konto, was sie zuletzt
//! geschickt hat (`spielerpakete/<Konto>.toml`). Jedes weitere Paket enthält
//! nur, was sich seither geändert hat, und baut auf dem vorigen auf.
//!
//! **Beim Spieler** wird das Paket in seinen Datenordner („Kaiserreich-Daten“)
//! ausgepackt und dort mit seinem Kontoschlüssel verschlüsselt abgelegt.
//! Seine Notizen, Lese-Ecke, Favoriten und Einstellungen fasst das Einlesen
//! nie an.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{BufReader, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::ablage;
use crate::aussehensfreigaben::{MENUE, ist_frei, paketdatei};
use crate::archiv;
use crate::artikel::Artikel;
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::FORMATVERSION;
use crate::kennung::Kennung;
use crate::konten;
use crate::krypto::{self, Schluessel, SchluesselId};
use crate::schutz;
use crate::wiki::Verzeichnis;
use crate::wiki::bilder::medienpfade;

/// Die Endung der Paketdatei.
pub const ENDUNG: &str = "kaiserreich-paket";
const MAGIE: &[u8; 8] = b"KRPAKET\x01";
/// Hier merkt sich die Spielleitung, was sie wem geschickt hat.
pub const ORDNER: &str = "spielerpakete";
const BILDSCHLUESSEL: &str = "bildschluessel.toml";
/// Beim Spieler: welches Paket zuletzt eingelesen wurde.
pub(crate) const STAND: &str = "spielerstand.toml";
/// Beim Spieler: was das letzte Paket neu oder geändert brachte.
pub const NEU_FUER_DICH: &str = "neu-fuer-dich.toml";
/// Diese Ordner eines Arbeitsbereichs gehören dem Spieler selbst und werden
/// von keinem Paket angefasst.
const EIGENES: &[&str] = &["lese-ecke"];
/// In diesen Ordnern einer Welt liegt beim Spieler nur, was die Spielleitung
/// geschickt hat. Nur hier wird nach Übriggebliebenem gesucht.
const GESCHICKTES: &[&str] = &["artikel", "medien", crate::praesentationen::ORDNER, crate::kommentare::ORDNER, crate::leseecke::GETEILT];

/// Ein Pfad zum Vergleichen: Windows unterscheidet nicht zwischen Groß und Klein.
pub(crate) fn vergleichspfad(pfad: &Path) -> String {
    pfad.to_string_lossy().replace('\\', "/").to_lowercase()
}

/// Größe und Zeit einer Datei als Prüfwert, ohne sie zu lesen.
fn dateistempel(pfad: &Path) -> Option<String> {
    let info = fs::metadata(pfad).ok()?;
    let stempel = info
        .modified()
        .ok()
        .and_then(|z| z.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |z| z.as_nanos());
    Some(format!("{}-{stempel}", info.len()))
}

/// Ohne Eintrag in den Einstellungen gilt als Weltdatum das aus Kanka, und
/// als Standardkalender der meistgenutzte. Beides kann ein Spieler nicht
/// selbst herausfinden: Die Herkunft fehlt in seinen Artikeln, und er sieht
/// nur einen Teil davon. Darum steht es bei ihm ausdrücklich da (0.4.7).
fn weltdatum_fuer_spieler(
    bereich: &Arbeitsbereich,
    verzeichnis: &Verzeichnis,
    sichtbar: &dyn Fn(&Kennung) -> bool,
    angaben: &mut crate::datenordner::Angaben,
) -> Ergebnis<()> {
    let aufbau = bereich.aufbau()?;
    let medien = bereich.medien_ordner();
    let wiki = crate::wiki::Wiki::neu(verzeichnis, &aufbau, &medien);
    let einst = &mut angaben.einstellungen.wiki;
    if let Some(k) = wiki.standardkalender(einst).filter(|k| sichtbar(k)) {
        einst.standardkalender = Some(k.als_str().to_string());
        einst.gegenwart = wiki.gegenwart(einst).map(|(d, _)| d);
    } else {
        // Einen Kalender, den er nicht sieht, nennt seine Kopie nicht.
        einst.standardkalender = None;
    }
    Ok(())
}

/// Die Kennung, unter der der Kontoschlüssel im Schlüsselbund liegt.
/// Nach einem Zwangs-Reset ist es ein anderer Schlüssel, also eine andere Kennung.
pub fn schluessel_id(konto: &Kennung, generation: u32) -> SchluesselId {
    let summe = Sha256::digest(
        [
            b"kaiserreich/spielerpaket/".as_slice(),
            konto.als_str().as_bytes(),
            b"/",
            &generation.to_le_bytes(),
        ]
        .concat(),
    );
    summe[..8]
        .try_into()
        .expect("Eine Prüfsumme ist lang genug")
}

fn bild_id(schluessel: &Schluessel) -> SchluesselId {
    let summe = Sha256::digest([b"kaiserreich/bild/".as_slice(), schluessel.bytes()].concat());
    summe[..8]
        .try_into()
        .expect("Eine Prüfsumme ist lang genug")
}

fn pruefsumme(bytes: &[u8]) -> String {
    schutz::hex(&Sha256::digest(bytes)[..16])
}

fn neue_kennung() -> String {
    schutz::hex(&krypto::zufall::<8>())
}

/// Der offene Kopf einer Paketdatei.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Kopf {
    formatversion: u32,
    /// Kennung dieses Pakets.
    paket: String,
    /// Das Paket, auf dem dieses aufbaut; fehlt bei einem ganzen Paket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    basis: Option<String>,
    konto: Kennung,
    name: String,
    anzeigename: String,
    erstellt: u64,
    generation: u32,
    /// `spielerkonto.toml`, wie sie beim Spieler liegen wird.
    kontoakte: String,
}

/// Eine Welt im Paket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Welt {
    pub(crate) id: Kennung,
    pub(crate) name: String,
    pub(crate) ordner: String,
}

/// `paket.toml` im Archiv.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Inhalt {
    #[serde(default)]
    welten: Vec<Welt>,
    /// Dateien, die beim Spieler wegfallen (Pfad ab dem Datenordner).
    #[serde(default)]
    entfernt: Vec<String>,
    /// Bilder, die jetzt freigegeben sind.
    #[serde(default)]
    freigaben: Vec<Freigabe>,
}

/// Ein verschlossenes Bild, das jetzt frei ist. Verschlossen liegt es beim
/// Spieler unter einem Namen ohne Bedeutung in `gesperrt/`; so verrät nicht
/// einmal der Dateiname, worum es geht.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Freigabe {
    /// Wohin es gehört (Pfad ab dem Datenordner).
    pfad: String,
    /// Sein Name in `gesperrt/`.
    name: String,
    schluessel: String,
}

/// Der Name eines verschlossenen Bildes: aus seinem Schlüssel abgeleitet,
/// also ohne den Schlüssel nicht zu erraten.
fn gesperrter_name(schluessel: &Schluessel) -> String {
    schutz::hex(
        &Sha256::digest([b"kaiserreich/bildname/".as_slice(), schluessel.bytes()].concat())[..16],
    )
}

/// Der Ordner beim Spieler, in dem verschlossene Bilder liegen.
pub(crate) const GESPERRT: &str = "gesperrt";

/// Was die Spielleitung einem Konto zuletzt geschickt hat.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Versand {
    #[serde(default = "format_version")]
    formatversion: u32,
    paket: String,
    erstellt: u64,
    generation: u32,
    /// Pfad ab dem Datenordner des Spielers und Prüfwert.
    #[serde(default)]
    dateien: BTreeMap<String, String>,
    /// Darunter die Mediendateien, die noch verschlossen sind.
    #[serde(default)]
    gesperrt: BTreeSet<String>,
}

fn format_version() -> u32 {
    FORMATVERSION
}

/// Wie es um das Paket eines Kontos steht (für die Kontenübersicht).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Paketstand {
    /// Wann das letzte Paket entstand (Sekunden seit 1970).
    pub letztes: Option<u64>,
    /// Wie viele Artikel sich seitdem für diesen Spieler geändert haben.
    pub geaendert: usize,
    /// Nach einem Zwangs-Reset ist das alte Paket nicht mehr lesbar.
    pub braucht_neues: bool,
    /// Ob sich für dieses Konto überhaupt ein Paket erstellen lässt.
    pub moeglich: bool,
}

/// Was beim Erstellen entstanden ist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Erstellt {
    pub datei: PathBuf,
    /// Ein ganzes Paket oder nur die Änderungen seit dem letzten.
    pub ganz: bool,
    pub welten: usize,
    pub artikel: usize,
    pub bilder: usize,
    pub gesperrte_bilder: usize,
    pub freigegebene_bilder: usize,
    /// Neue oder geänderte Präsentationen (Schritt 11).
    pub praesentationen: usize,
    pub entfernt: usize,
    pub bytes: u64,
}

/// Was beim Spieler eingelesen wurde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Eingelesen {
    pub anzeigename: String,
    pub name: String,
    pub welten: Vec<String>,
    pub neu: usize,
    pub geaendert: usize,
    pub entfernt: usize,
}

/// Ein Eintrag in „Neu für dich“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Neuigkeit {
    pub bereich: Kennung,
    pub kennung: Kennung,
    pub titel: String,
    /// „neu“ (zum ersten Mal sichtbar) oder „geaendert“.
    pub art: String,
    /// Wann der Eintrag kam (Sekunden seit 1970); 0 bei Einträgen von vor
    /// Schritt 12d.
    #[serde(default)]
    pub zeit: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NeuFuerDich {
    #[serde(default)]
    pub erstellt: u64,
    #[serde(default)]
    pub eintraege: Vec<Neuigkeit>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Spielerstand {
    paket: String,
    erstellt: u64,
    generation: u32,
    /// Die Ordner der Welten aus dem letzten Paket.
    #[serde(default)]
    orte: BTreeSet<String>,
}

/// Eine Datei, die ins Paket gehört.
pub(crate) enum Quelle {
    Text(Vec<u8>),
    Medium { pfad: PathBuf, gesperrt: bool },
}

pub(crate) struct Entwurf {
    pub(crate) welten: Vec<Welt>,
    /// Pfad ab dem Datenordner des Spielers.
    pub(crate) dateien: BTreeMap<String, (String, Quelle)>,
    pub(crate) artikel: BTreeMap<String, String>,
    /// Die Dateien der Präsentationen, zum Zählen.
    pub(crate) praesentationen: BTreeSet<String>,
    /// Lange Fassungen von Hintergründen, die ein Spieler nur auf Wunsch lädt
    /// (0.5.4): je Video seine Dateien. Nur das Archiv bietet sie an, ein
    /// Paket als Datei enthält sie nicht.
    pub(crate) auf_wunsch: BTreeMap<String, BTreeMap<String, (String, Quelle)>>,
}

impl Datenordner {
    fn paketordner(&self) -> PathBuf {
        self.wurzel.join(ORDNER)
    }

    fn versanddatei(&self, konto: &Kennung) -> PathBuf {
        self.paketordner().join(format!("{}.toml", konto.als_str()))
    }

    fn lies_versand(&self, konto: &Kennung) -> Option<Versand> {
        let text = ablage::lies_text(&self.versanddatei(konto)).ok()?;
        toml::from_str(&text).ok()
    }

    /// Der Schlüssel je Bild, der es verschließt, bis es freigegeben ist.
    /// Er bleibt für jedes Bild immer derselbe.
    fn bildschluessel(&self) -> BTreeMap<String, String> {
        ablage::lies_text(&self.paketordner().join(BILDSCHLUESSEL))
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Alles, was ein Spieler sehen darf, mit Prüfwerten. Medien werden noch
    /// nicht gelesen, nur gefunden.
    pub(crate) fn entwurf(&self, betrachter: &crate::sicht::Betrachter) -> Ergebnis<Entwurf> {
        let mut entwurf = Entwurf {
            welten: Vec::new(),
            dateien: BTreeMap::new(),
            artikel: BTreeMap::new(),
            praesentationen: BTreeSet::new(),
            auf_wunsch: BTreeMap::new(),
        };
        for eintrag in self.arbeitsbereiche()? {
            let Ok(bereich) = eintrag.ergebnis else {
                continue;
            };
            self.entwurf_fuer(&bereich, betrachter, &mut entwurf)?;
        }
        // 0.6.27: Hintergründe, Designs und Bogenstile gibt die Spielleitung je
        // Spieler frei. Hier fällt heraus, was dieser nicht bekommt.
        let welt = self.welt_fuers_paket()?;
        let konto = match betrachter {
            crate::sicht::Betrachter::Spieler { konto, .. } => Some(konto.als_str()),
            _ => None,
        };
        let leitung = betrachter.ist_spielleiter();
        self.menue_fuer_spieler(&mut entwurf, &|datei| leitung || ist_frei(&welt, MENUE, datei, konto));
        if let Some((rel, bytes)) = paketdatei(&welt, konto).filter(|_| !leitung) {
            entwurf.dateien.insert(rel, (pruefsumme(&bytes), Quelle::Text(bytes)));
        }
        self.menuemusik_fuer_spieler(&mut entwurf);
        // Schritt 15: Die Vorgaben für den Spieler-Assistenten reisen in
        // jeder Welt mit, die er bekommt. Fehlen sie, gilt bei ihm der
        // Werkszustand.
        if let Some(vorgabe) = self.spielervorgabe_fuer_paket() {
            let summe = pruefsumme(&vorgabe);
            for w in &entwurf.welten {
                entwurf.dateien.insert(
                    format!("{}/{}", w.ordner, crate::einrichtung::SPIELERDATEI),
                    (summe.clone(), Quelle::Text(vorgabe.clone())),
                );
            }
        }
        Ok(entwurf)
    }

    /// 0.4.7: Alle Stücke der Menümusik reisen mit (E-185), in denselben
    /// Ordner wie bei der Spielleitung.
    fn menuemusik_fuer_spieler(&self, entwurf: &mut Entwurf) {
        for pfad in self.menue_musik() {
            let Ok(rel) = pfad.strip_prefix(&self.wurzel) else {
                continue;
            };
            let rel = rel.to_string_lossy().replace('\\', "/");
            if let Some(pruefwert) = dateistempel(&pfad) {
                let quelle = Quelle::Medium {
                    pfad,
                    gesperrt: false,
                };
                entwurf.dateien.insert(rel, (pruefwert, quelle));
            }
        }
    }

    /// 0.4.1: Die eingeschalteten Hauptmenü-Hintergründe reisen mit, samt
    /// ihrer Reihenfolge und ihren Effekten, damit das Menü beim Spieler so
    /// aussieht wie bei der Spielleitung. Beim Spieler landen sie in seinem
    /// Ordner `hauptmenue/`. Ein Video reist nur, wenn die Spielleitung es
    /// freigeschaltet hat (0.5.3); sonst reist sein Standbild (0.4.4). Was für
    /// diesen Spieler nicht `frei` ist, kommt gar nicht vor (0.6.27).
    fn menue_fuer_spieler(&self, entwurf: &mut Entwurf, frei: &dyn Fn(&str) -> bool) {
        let ordner = crate::hauptmenue::MENUE_ORDNER;
        let mut mit = false;
        let (hintergruende, liste) = self.menue_hintergruende_fuer_spieler(frei);
        for (name, h) in hintergruende {
            let mut dazu = vec![(name.clone(), h.clone())];
            let effekte = crate::effekte::datei_zu(&h);
            if effekte.is_file() {
                dazu.push((format!("{name}{}", crate::effekte::ENDUNG), effekte));
            }
            for (datei, pfad) in dazu {
                let Some(pruefwert) = dateistempel(&pfad) else {
                    continue;
                };
                entwurf.dateien.insert(
                    format!("{ordner}/{datei}"),
                    (
                        pruefwert,
                        Quelle::Medium {
                            pfad,
                            gesperrt: false,
                        },
                    ),
                );
                mit = true;
            }
        }
        if mit && let Some(bytes) = liste {
            entwurf.dateien.insert(
                format!("{ordner}/hintergruende.toml"),
                (pruefsumme(&bytes), Quelle::Text(bytes)),
            );
        }
        for (video, dateien) in self.langfassungen_fuer_spieler().into_iter().filter(|(video, _)| frei(video)) {
            let gruppe = dateien
                .into_iter()
                .filter_map(|(rel, pfad)| {
                    let quelle = Quelle::Medium { pfad: pfad.clone(), gesperrt: false };
                    Some((format!("{ordner}/{rel}"), (dateistempel(&pfad)?, quelle)))
                })
                .collect();
            entwurf.auf_wunsch.insert(video, gruppe);
        }
    }

    fn entwurf_fuer(
        &self,
        bereich: &Arbeitsbereich,
        betrachter: &crate::sicht::Betrachter,
        entwurf: &mut Entwurf,
    ) -> Ergebnis<()> {
        let mut verzeichnis = Verzeichnis::neu(bereich.artikel_ordner());
        verzeichnis.aktualisiere()?;
        let fassungen = verzeichnis.fassungen(betrachter);
        if fassungen.is_empty() {
            return Ok(());
        }
        let ordner = bereich.ordnername();
        let vorne = format!("{ordner}/");
        entwurf.welten.push(Welt {
            id: bereich.angaben.id.clone(),
            name: bereich.angaben.name.clone(),
            ordner: ordner.clone(),
        });
        let mut text = |rel: String, bytes: Vec<u8>| {
            entwurf.dateien.insert(
                format!("{vorne}{rel}"),
                (pruefsumme(&bytes), Quelle::Text(bytes)),
            );
        };

        let mut angaben = bereich.angaben.clone();
        // Doppel und gemerkte Suchen (E-191) gehören der Spielleitung.
        angaben.einstellungen.wiki.keine_doppel.clear();
        angaben.einstellungen.wiki.suchen.clear();
        let sichtbar_ist = |k: &Kennung| fassungen.iter().any(|(_, a)| a.kopf.id == *k);
        weltdatum_fuer_spieler(bereich, &verzeichnis, &sichtbar_ist, &mut angaben)?;
        // Kategorien und Unter-Kategorien ohne einen Artikel für ihn reisen
        // nicht mit, auch nicht als Platz auf der Startseite.
        let belegte_kategorien: BTreeSet<&str> = fassungen.iter().map(|(_, a)| a.kopf.typ.as_str()).collect();
        let belegt: BTreeSet<(&str, &str)> = fassungen
            .iter()
            .filter_map(|(_, a)| Some((a.kopf.typ.as_str(), a.kopf.unter.as_deref()?)))
            .collect();
        angaben.einstellungen.wiki.zufall.retain(|q| match &q.unter {
            Some(u) => belegt.contains(&(q.kategorie.as_str(), u.as_str())),
            None => belegte_kategorien.contains(q.kategorie.as_str()),
        });
        angaben.einstellungen.wiki.ausgeblendet.retain(|k| belegte_kategorien.contains(k.as_str()));
        angaben.einstellungen.wiki.offen.retain(|k| belegte_kategorien.contains(k.as_str()));
        let angaben = toml::to_string(&angaben).expect("Angaben sind immer schreibbar");
        text("arbeitsbereich.toml".into(), angaben.into_bytes());
        // Bearbeitungsstände sieht nur die Spielleitung.
        let mut aufbau = bereich.aufbau()?;
        aufbau.staende.clear();
        aufbau.kategorien.retain(|k| belegte_kategorien.contains(k.kennung.as_str()));
        for k in &mut aufbau.kategorien {
            // Auch kein Feld nennt eine, die fehlt.
            for f in &mut k.felder {
                f.ziel.retain(|z| belegte_kategorien.contains(z.as_str()));
            }
            let bleibt = |u: &str| belegt.contains(&(k.kennung.as_str(), u));
            k.unter.retain(|u| bleibt(u));
            k.symbole.retain(|u, _| bleibt(u));
            // Frühere Namen braucht nur ein Import.
            k.unter_frueher.clear();
            k.frueher.clear();
        }
        text(
            crate::aufbau::DATEI.into(),
            toml::to_string(&aufbau)
                .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
                .into_bytes(),
        );

        let sichtbare_artikel: BTreeSet<String> = fassungen
            .iter()
            .map(|(_, a)| a.kopf.id.als_str().to_string())
            .collect();
        let mut sichtbar: BTreeSet<String> = BTreeSet::new();
        for (pfad, mut artikel) in fassungen {
            artikel.kopf.stand = None;
            let inhalt = artikel.schreibe()?;
            sichtbar.extend(medienpfade(&inhalt));
            // Im Paket heißt jede Datei nach ihrer Kennung: Ordnernamen der
            // Spielleitung verraten so nichts.
            let _ = pfad;
            let rel = format!("artikel/{}.md", artikel.kopf.id.als_str());
            entwurf
                .artikel
                .insert(format!("{vorne}{rel}"), artikel.kopf.titel.clone());
            text(rel, inhalt.into_bytes());
        }

        // Kommentare (0.5.3): nur, was die Spielleitung freigegeben hat, und
        // nur zu Artikeln, die er sieht.
        let konto = match betrachter {
            crate::sicht::Betrachter::Spieler { konto, .. } => Some(konto.als_str()),
            _ => None,
        };
        let heute = crate::kommentare::heute(&verzeichnis, &sichtbare_artikel);
        for (artikel, liste) in bereich.freigegebene_kommentare(konto, &self.kommentarnamen(), &heute) {
            text(
                format!("{}/{artikel}.json", crate::kommentare::ORDNER),
                serde_json::to_vec(&liste).expect("immer schreibbar"),
            );
        }

        // Ordner der Lese-Ecke, die die Spielleitung mit ihm teilt (0.6.5).
        let geteilt = bereich.geteilte_ordner(betrachter, &heute);
        if !geteilt.is_empty() {
            use crate::leseecke::{GETEILT, GETEILT_DATEI};
            text(format!("{GETEILT}/{GETEILT_DATEI}"), serde_json::to_vec(&geteilt).expect("immer schreibbar"));
        }

        // Kaiserle (0.4.6): für alle dieselbe Datei.
        if let Some(bytes) = self.raetselfassung_bytes(bereich) {
            text(crate::raetsel::SPIELERDATEI.into(), bytes);
        }
        // Die übrigen Spiele und die Ranglisten (0.6.24), auch für alle gleich.
        if let Some(bytes) = self.spielefassung_bytes(bereich) {
            text(crate::spiele::SPIELERDATEI.into(), bytes);
        }

        // Präsentationen, die er sehen darf (Schritt 11): PowerPoint ohne
        // ausgeblendete Folien, Sprechernotizen und Kommentare, Verweise nur
        // auf Artikel, die er sieht. Wer sie sonst sehen darf, verrät die
        // Kopie nicht; beim Spieler gilt sie für ihn.
        use crate::praesentationen::{self as pr, Dateiart, spielerkopie};
        let uebersicht = bereich.praesentationen()?;
        let mut drin: BTreeSet<String> = BTreeSet::new();
        for p in uebersicht
            .ordner
            .iter()
            .flat_map(|o| &o.praesentationen)
            .chain(&uebersicht.ohne_ordner)
        {
            let mut angaben = bereich.lies_angaben(&p.id)?;
            if !betrachter.darf_sehen(&angaben.sicht) {
                continue;
            }
            let roh = ablage::lies_bytes(&p.datei)?;
            let (daten, folien) = match angaben.art {
                Dateiart::Pptx => {
                    let k =
                        spielerkopie::pptx_fuer_spieler(&roh, &|k| sichtbare_artikel.contains(k))
                            .map_err(|_| Fehler::KeinePraesentation(p.name.clone()))?;
                    (k.daten, Some(k.folien))
                }
                Dateiart::Pdf => (roh, None),
            };
            angaben.sicht = crate::sicht::Sicht::Alle;
            angaben.weitere.clear();
            angaben.beigelegt.retain(|a| sichtbare_artikel.contains(a));
            angaben.verweise = std::mem::take(&mut angaben.verweise)
                .into_iter()
                .filter(|v| sichtbare_artikel.contains(&v.artikel))
                .filter_map(|mut v| {
                    if let Some(f) = &folien {
                        v.folie = f.get(v.folie as usize).copied().flatten()?;
                    }
                    Some(v)
                })
                .collect();
            let vorne_p = format!("{}/{}", pr::ORDNER, p.id);
            text(
                format!("{vorne_p}/{}", pr::ANGABEN),
                toml::to_string(&angaben)
                    .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
                    .into_bytes(),
            );
            let datei = format!("{vorne_p}/{}.{}", pr::DATEI, angaben.art.endung());
            text(datei.clone(), daten);
            entwurf.praesentationen.insert(format!("{vorne}{datei}"));
            drin.insert(p.id.clone());
        }
        if !drin.is_empty() {
            // Ordner ohne sichtbare Präsentation fallen weg, samt Namen.
            let mut ordnung = bereich.praesentationsordnung()?;
            for o in &mut ordnung.ordner {
                o.praesentationen.retain(|id| drin.contains(id));
            }
            ordnung.ordner.retain(|o| !o.praesentationen.is_empty());
            ordnung.ohne_ordner.retain(|id| drin.contains(id));
            text(
                format!("{}/{}", pr::ORDNER, pr::ORDNUNG),
                toml::to_string(&ordnung)
                    .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
                    .into_bytes(),
            );
        }

        // Benutzt ist ein Medium, wenn irgendeine Textdatei des Bereichs es
        // nennt (wie in „Bildverwendungen“ im Debug-Menü).
        let medien = bereich.medien_ordner();
        let medien_rel = medien
            .strip_prefix(&bereich.ordner)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"));
        let mut benutzt: BTreeSet<String> = BTreeSet::new();
        for t in archiv::sammle(&bereich.ordner, &|rel| medien_rel.as_deref() == Some(rel))?
            .iter()
            .filter(|t| t.ist_text())
        {
            if let Ok(inhalt) = ablage::lies_text(&t.pfad) {
                benutzt.extend(medienpfade(&inhalt));
            }
        }
        let medienvorne = medien_rel.as_deref().unwrap_or("medien");
        for d in archiv::sammle(&medien, &|_| false)? {
            if !benutzt.contains(&d.rel) {
                continue;
            }
            let gesperrt = !sichtbar.contains(&d.rel);
            let stempel = d
                .geaendert
                .and_then(|z| z.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|z| z.as_nanos())
                .unwrap_or(0);
            entwurf.dateien.insert(
                format!("{vorne}{medienvorne}/{}", d.rel),
                (
                    format!("{}-{stempel}", d.groesse),
                    Quelle::Medium {
                        pfad: d.pfad,
                        gesperrt,
                    },
                ),
            );
        }
        Ok(())
    }

    /// Wie es um das Paket eines Kontos steht.
    pub fn paketstand(&self, konto: &Kennung) -> Ergebnis<Paketstand> {
        let generation = self.kontogeneration(konto).ok_or(Fehler::KontoFehlt)?;
        let moeglich = self.paketkonto(konto).is_ok();
        let Some(versand) = self.lies_versand(konto) else {
            return Ok(Paketstand {
                letztes: None,
                geaendert: 0,
                braucht_neues: false,
                moeglich,
            });
        };
        let braucht_neues = versand.generation != generation;
        let geaendert = match self.paketkonto(konto) {
            Ok(pk) => {
                let entwurf = self.entwurf(&pk.betrachter)?;
                let jetzt: BTreeSet<&String> = entwurf.artikel.keys().collect();
                let neu_oder_anders = entwurf
                    .artikel
                    .keys()
                    .filter(|rel| {
                        versand.dateien.get(*rel) != entwurf.dateien.get(*rel).map(|(p, _)| p)
                    })
                    .count();
                let weg = versand
                    .dateien
                    .keys()
                    .filter(|rel| rel.contains("/artikel/") && !jetzt.contains(rel))
                    .count();
                neu_oder_anders + weg
            }
            Err(_) => 0,
        };
        Ok(Paketstand {
            letztes: Some(versand.erstellt),
            geaendert,
            braucht_neues,
            moeglich,
        })
    }

    /// Erstellt das Spielerpaket für ein Konto im Ordner `zielordner`.
    /// `ganz` erzwingt ein ganzes Paket statt nur der Änderungen. Geht nur,
    /// solange die Spielleitung angemeldet ist.
    pub fn erstelle_spielerpaket(
        &self,
        konto: &Kennung,
        zielordner: &Path,
        ganz: bool,
        jetzt: u64,
    ) -> Ergebnis<Erstellt> {
        let pk = self.paketkonto(konto)?;
        let vorher = self
            .lies_versand(konto)
            .filter(|v| !ganz && v.generation == pk.generation);
        let entwurf = self.entwurf(&pk.betrachter)?;
        let mut schluessel = self.bildschluessel();
        let schluessel_vorher = schluessel.len();

        let mut inhalt = Inhalt {
            welten: entwurf.welten.clone(),
            ..Default::default()
        };
        // Der Schlüssel eines Bildes, neu, falls es noch keinen hat.
        let mut schluessel_zu = |rel: &str| -> Ergebnis<Schluessel> {
            let k = schluessel
                .entry(rel.to_string())
                .or_insert_with(|| schutz::hex(Schluessel::neu().bytes()));
            schutz::aus_hex(k)
                .and_then(|b| Schluessel::aus(&b))
                .ok_or_else(|| Fehler::PaketUnlesbar("Ein Bildschlüssel ist beschädigt.".into()))
        };
        let mut versand = Versand {
            formatversion: FORMATVERSION,
            paket: neue_kennung(),
            erstellt: jetzt,
            generation: pk.generation,
            ..Default::default()
        };
        let mut mitnehmen: Vec<(&String, &Quelle)> = Vec::new();
        let (mut bilder, mut gesperrte) = (0, 0);
        for (rel, (pruefwert, quelle)) in &entwurf.dateien {
            versand.dateien.insert(rel.clone(), pruefwert.clone());
            let war = vorher
                .as_ref()
                .and_then(|v| v.dateien.get(rel).map(|p| (p, v.gesperrt.contains(rel))));
            match quelle {
                Quelle::Text(_) => {
                    if war.is_none_or(|(p, _)| p != pruefwert) {
                        mitnehmen.push((rel, quelle));
                    }
                }
                Quelle::Medium { gesperrt, .. } => {
                    if *gesperrt {
                        versand.gesperrt.insert(rel.clone());
                    }
                    match war {
                        // Unverändert und jetzt frei: Es reicht der Schlüssel.
                        Some((p, true)) if p == pruefwert && !*gesperrt => {
                            let k = schluessel_zu(rel)?;
                            inhalt.freigaben.push(Freigabe {
                                pfad: rel.clone(),
                                name: gesperrter_name(&k),
                                schluessel: schutz::hex(k.bytes()),
                            });
                        }
                        Some((p, war_gesperrt)) if p == pruefwert && war_gesperrt == *gesperrt => {}
                        Some((_, war_gesperrt)) => {
                            // Verändert, und dabei auf oder zu gegangen: Die
                            // alte Fassung fällt beim Spieler weg.
                            if war_gesperrt && !*gesperrt {
                                inhalt.entfernt.push(format!(
                                    "{GESPERRT}/{}",
                                    gesperrter_name(&schluessel_zu(rel)?)
                                ));
                            } else if !war_gesperrt && *gesperrt {
                                inhalt.entfernt.push(format!("welten/{rel}"));
                            }
                            mitnehmen.push((rel, quelle));
                        }
                        None => mitnehmen.push((rel, quelle)),
                    }
                }
            }
        }
        if let Some(v) = &vorher {
            for rel in v
                .dateien
                .keys()
                .filter(|rel| !entwurf.dateien.contains_key(*rel))
            {
                if v.gesperrt.contains(rel) {
                    inhalt.entfernt.push(format!(
                        "{GESPERRT}/{}",
                        gesperrter_name(&schluessel_zu(rel)?)
                    ));
                } else {
                    inhalt.entfernt.push(format!("welten/{rel}"));
                }
            }
        }

        crate::platte::create_dir_all(zielordner).map_err(Fehler::datei(zielordner))?;
        let ziel = archiv_freier_name(zielordner, &crate::dateiname::dateiname(&pk.anzeigename));
        let zwischen = zielordner.join(format!(".{}.tmp", versand.paket));
        let ergebnis = (|| -> Ergebnis<()> {
            let datei = crate::platte::erstelle(&zwischen).map_err(Fehler::datei(&zwischen))?;
            let mut zip = ZipWriter::new(BufWriter::new(datei));
            let text = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            let roh = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Stored)
                .large_file(true);
            let schreib = |zip: &mut ZipWriter<_>,
                           name: &str,
                           art: SimpleFileOptions,
                           bytes: &[u8]|
             -> Ergebnis<()> {
                zip.start_file(name, art)
                    .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
                zip.write_all(bytes).map_err(Fehler::datei(&zwischen))
            };
            for (rel, quelle) in &mitnehmen {
                match quelle {
                    Quelle::Text(bytes) => {
                        schreib(&mut zip, &format!("welten/{rel}"), text, bytes)?
                    }
                    Quelle::Medium { pfad, gesperrt } => {
                        let bytes = ablage::lies_bytes(pfad)?;
                        if *gesperrt {
                            let s = schluessel_zu(rel)?;
                            schreib(
                                &mut zip,
                                &format!("{GESPERRT}/{}", gesperrter_name(&s)),
                                roh,
                                &krypto::verschluessle(&s, bild_id(&s), &bytes),
                            )?;
                            gesperrte += 1;
                        } else {
                            schreib(&mut zip, &format!("welten/{rel}"), roh, &bytes)?;
                        }
                        bilder += 1;
                    }
                }
            }
            schreib(
                &mut zip,
                "paket.toml",
                text,
                toml::to_string(&inhalt)
                    .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
                    .as_bytes(),
            )?;
            zip.finish()
                .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
                .flush()
                .map_err(Fehler::datei(&zwischen))?;

            let kopf = Kopf {
                formatversion: FORMATVERSION,
                paket: versand.paket.clone(),
                basis: vorher.as_ref().map(|v| v.paket.clone()),
                konto: pk.kennung.clone(),
                name: pk.name.clone(),
                anzeigename: pk.anzeigename.clone(),
                erstellt: jetzt,
                generation: pk.generation,
                kontoakte: pk.kontoakte.clone(),
            };
            let kopf = serde_json::to_vec(&kopf).expect("Der Kopf ist immer schreibbar");
            let teil = ziel.with_extension("teil");
            let mut aus = BufWriter::new(crate::platte::erstelle(&teil).map_err(Fehler::datei(&teil))?);
            aus.write_all(MAGIE).map_err(Fehler::datei(&teil))?;
            aus.write_all(&(kopf.len() as u32).to_le_bytes())
                .map_err(Fehler::datei(&teil))?;
            aus.write_all(&kopf).map_err(Fehler::datei(&teil))?;
            let mut ein =
                BufReader::new(fs::File::open(&zwischen).map_err(Fehler::datei(&zwischen))?);
            krypto::verschluessle_strom(
                &pk.schluessel,
                schluessel_id(&pk.kennung, pk.generation),
                &mut ein,
                &mut aus,
            )
            .map_err(Fehler::datei(&teil))?;
            aus.flush().map_err(Fehler::datei(&teil))?;
            drop(aus);
            crate::platte::rename(&teil, &ziel).map_err(Fehler::datei(&ziel))
        })();
        let _ = crate::platte::remove_file(&zwischen);
        ergebnis?;

        drop(schluessel_zu);
        if schluessel.len() != schluessel_vorher {
            ablage::schreibe_atomar(
                &self.paketordner().join(BILDSCHLUESSEL),
                toml::to_string(&schluessel)
                    .expect("Schlüssel sind schreibbar")
                    .as_bytes(),
            )?;
        }
        ablage::schreibe_atomar(
            &self.versanddatei(konto),
            toml::to_string(&versand)
                .expect("Der Versand ist schreibbar")
                .as_bytes(),
        )?;
        let artikel = mitnehmen
            .iter()
            .filter(|(rel, _)| entwurf.artikel.contains_key(*rel))
            .count();
        let praesentationen = mitnehmen
            .iter()
            .filter(|(rel, _)| entwurf.praesentationen.contains(*rel))
            .count();
        Ok(Erstellt {
            bytes: fs::metadata(&ziel).map(|m| m.len()).unwrap_or(0),
            datei: ziel,
            ganz: vorher.is_none(),
            welten: entwurf.welten.len(),
            artikel,
            bilder,
            gesperrte_bilder: gesperrte,
            freigegebene_bilder: inhalt.freigaben.len(),
            praesentationen,
            entfernt: inhalt.entfernt.len(),
        })
    }

    // ---------- Beim Spieler ----------

    /// Liest ein Spielerpaket in diesen Datenordner ein. Beim ersten Mal
    /// entsteht er dabei. `passwort` ist das Passwort oder Startkennwort des
    /// Spielers; ist er schon angemeldet, genügt sein Schlüssel im Bund.
    pub fn lies_spielerpaket_ein(
        &self,
        paket: &Path,
        passwort: Option<&str>,
        jetzt: u64,
    ) -> Ergebnis<Eingelesen> {
        if self.wurzel.join(konten::DATEI).is_file() || self.wurzel.join("schutz.toml").is_file() {
            return Err(Fehler::KeinSpielerordner(self.wurzel.clone()));
        }
        let (kopf, start) = lies_kopf(paket)?;
        let eigenes = self.eigenes_spielerkonto();
        if let Some((k, _)) = &eigenes
            && k != &kopf.konto
        {
            return Err(Fehler::PaketFremd);
        }
        let id = schluessel_id(&kopf.konto, kopf.generation);
        let bisher = krypto::bekannter_schluessel(&id);
        let schluessel = match passwort.filter(|p| !p.trim().is_empty()) {
            Some(p) => konten::oeffne_kontoakte(&kopf.kontoakte, p, jetzt)
                .map(|(_, s)| s)
                .or_else(|e| bisher.clone().ok_or(e))?,
            None => bisher.clone().ok_or(Fehler::FalschesPasswort)?,
        };
        let stand: Option<Spielerstand> = ablage::lies_text(&self.wurzel.join(STAND))
            .ok()
            .and_then(|t| toml::from_str(&t).ok());
        let neuer_schluessel = eigenes.as_ref().is_some_and(|(_, g)| *g != kopf.generation);
        if let Some(basis) = &kopf.basis
            && (neuer_schluessel || stand.as_ref().map(|s| &s.paket) != Some(basis))
        {
            return Err(Fehler::PaketPasstNicht);
        }

        // Entschlüsseln in eine Zwischendatei; passt der Schlüssel nicht,
        // fällt das hier auf, bevor etwas geschrieben ist.
        let zwischen = self
            .wurzel
            .join(".app")
            .join(format!("paket-{}.tmp", kopf.paket));
        crate::platte::create_dir_all(zwischen.parent().expect("hat einen Ordner"))
            .map_err(Fehler::datei(&zwischen))?;
        krypto::merke_schluessel(id, schluessel.clone());
        let entpackt = (|| -> Ergebnis<()> {
            let mut ein = BufReader::new(fs::File::open(paket).map_err(Fehler::datei(paket))?);
            ein.seek(std::io::SeekFrom::Start(start))
                .map_err(Fehler::datei(paket))?;
            let mut aus =
                BufWriter::new(crate::platte::erstelle(&zwischen).map_err(Fehler::datei(&zwischen))?);
            krypto::entschluessle_strom(&mut ein, &mut aus, paket)
                .map_err(|_| Fehler::FalschesPasswort)?;
            aus.flush().map_err(Fehler::datei(&zwischen))
        })();
        if let Err(e) = entpackt {
            let _ = crate::platte::remove_file(&zwischen);
            if bisher.is_none() {
                krypto::vergiss_schluessel(id);
            }
            return Err(e);
        }
        let ergebnis = self.lege_paket_ab(&zwischen, &kopf, &schluessel, neuer_schluessel, jetzt);
        let _ = crate::platte::remove_file(&zwischen);
        ergebnis
    }

    fn lege_paket_ab(
        &self,
        zwischen: &Path,
        kopf: &Kopf,
        schluessel: &Schluessel,
        neuer_schluessel: bool,
        jetzt: u64,
    ) -> Ergebnis<Eingelesen> {
        let mut zip = ZipArchive::new(BufReader::new(
            fs::File::open(zwischen).map_err(Fehler::datei(zwischen))?,
        ))
        .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
        let inhalt: Inhalt = {
            let mut text = String::new();
            zip.by_name("paket.toml")
                .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
                .read_to_string(&mut text)
                .map_err(Fehler::datei(zwischen))?;
            toml::from_str(&text).map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
        };

        let id = schluessel_id(&kopf.konto, kopf.generation);
        let alte_id = self
            .eigenes_spielerkonto()
            .filter(|_| neuer_schluessel)
            .map(|(k, g)| schluessel_id(&k, g));
        self.stelle_wurzel_sicher()?;
        if self.eigenes_spielerkonto().is_none() || neuer_schluessel {
            self.uebernimm_spielerakte(&kopf.kontoakte)?;
        }
        krypto::merke_schluessel(id, schluessel.clone());
        krypto::verschluessle_unter(&self.wurzel, id);
        // Nach einem Zwangs-Reset: Alles Vorhandene bekommt den neuen
        // Schlüssel. Der alte liegt noch im Bund, wenn der Spieler angemeldet
        // war; sonst kommt das Eigene beiseite (siehe `kontowechsel.rs`).
        let alter = alte_id.and_then(|a| Some((a, krypto::bekannter_schluessel(&a)?)));
        self.gleiche_schluessel_an(None, &alter.into_iter().collect::<Vec<_>>())?;

        let orte = self.welt_orte(&inhalt.welten)?;
        // Ein Eintrag im Archiv oder in `entfernt`: `welten/<Welt>/…` oder
        // `gesperrt/<Name>`.
        let gesperrt_von = |name: &str| -> Option<PathBuf> {
            (!name.is_empty() && name.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| self.wurzel.join(GESPERRT).join(name))
        };
        let ziel_von = |rel: &str| self.ziel_in(&orte, rel);
        let welt_kennung = |rel: &str| -> Option<Kennung> {
            let welt = rel.split('/').next()?;
            inhalt
                .welten
                .iter()
                .find(|w| w.ordner == welt)
                .map(|w| w.id.clone())
        };

        let mut neu: Vec<Neuigkeit> = Vec::new();
        let (mut zahl_neu, mut zahl_anders) = (0, 0);
        let mut soll = std::collections::HashSet::new();
        for i in 0..zip.len() {
            let mut eintrag = zip
                .by_index(i)
                .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
            let name = eintrag.name().to_string();
            let (rel, ziel) = if let Some(rel) = name.strip_prefix("welten/") {
                (rel.to_string(), ziel_von(rel))
            } else if let Some(n) = name.strip_prefix(&format!("{GESPERRT}/")) {
                (String::new(), gesperrt_von(n))
            } else {
                continue;
            };
            let Some(ziel) = ziel else { continue };
            soll.insert(vergleichspfad(&ziel));
            let mut bytes = Vec::new();
            eintrag
                .read_to_end(&mut bytes)
                .map_err(Fehler::datei(zwischen))?;
            if rel.contains("/artikel/") && rel.ends_with(".md") {
                let vorher = ablage::lies_bytes(&ziel).ok();
                if vorher.as_deref() != Some(bytes.as_slice()) {
                    let art = if vorher.is_some() { "geaendert" } else { "neu" };
                    if art == "neu" {
                        zahl_neu += 1
                    } else {
                        zahl_anders += 1
                    }
                    if let (Ok(a), Some(bereich)) = (
                        Artikel::lies(&String::from_utf8_lossy(&bytes)),
                        welt_kennung(&rel),
                    ) {
                        neu.push(Neuigkeit {
                            bereich,
                            kennung: a.kopf.id.clone(),
                            titel: a.kopf.titel.clone(),
                            art: art.into(),
                            zeit: 0,
                        });
                    }
                }
            }
            if let Some(ordner) = ziel.parent() {
                crate::platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
            }
            ablage::schreibe_atomar(&ziel, &bytes)?;
        }
        let mut entfernt = 0;
        for rel in &inhalt.entfernt {
            let ziel = match (
                rel.strip_prefix("welten/"),
                rel.strip_prefix(&format!("{GESPERRT}/")),
            ) {
                (Some(r), _) => ziel_von(r),
                (_, Some(n)) => gesperrt_von(n),
                _ => None,
            };
            if let Some(ziel) = ziel
                && ziel.is_file()
            {
                ablage::entferne(&ziel).map_err(Fehler::datei(&ziel))?;
                entfernt += 1;
            }
        }
        // Ein ganzes Paket bringt alles mit: Was sonst noch da liegt, gehört
        // nicht mehr dazu, auch in Welten, die er nicht mehr sieht.
        let stand_vorher: Option<Spielerstand> = ablage::lies_text(&self.wurzel.join(STAND)).ok().and_then(|t| toml::from_str(&t).ok());
        let mut weltorte: BTreeSet<PathBuf> = orte.values().cloned().collect();
        if kopf.basis.is_none() {
            weltorte.extend(stand_vorher.iter().flat_map(|s| &s.orte).map(|o| self.wurzel.join(o)));
            let uebrig = self.raeume_welten_auf(weltorte.iter(), &soll)?;
            if uebrig > 0 {
                self.archivstand_nachsehen()?;
            }
            entfernt += uebrig;
        }
        for f in &inhalt.freigaben {
            let (Some(ziel), Some(quelle)) = (ziel_von(&f.pfad), gesperrt_von(&f.name)) else {
                continue;
            };
            let Some(bild) = schutz::aus_hex(&f.schluessel).and_then(|b| Schluessel::aus(&b))
            else {
                continue;
            };
            // Verschlossen Ankommendes legt `schreibe_atomar` ab, wie es ist:
            // Die Datei trägt nur das Schloss des Bildes.
            let Ok(verschlossen) = fs::read(&quelle) else {
                continue;
            };
            let bid = bild_id(&bild);
            krypto::merke_schluessel(bid, bild);
            let offen = krypto::entschluessle(&verschlossen, &quelle);
            krypto::vergiss_schluessel(bid);
            if let Ok(offen) = offen {
                if let Some(ordner) = ziel.parent() {
                    crate::platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
                }
                ablage::schreibe_atomar(&ziel, &offen)?;
                ablage::entferne(&quelle).map_err(Fehler::datei(&quelle))?;
            }
        }
        if let Some(alt) = alte_id
            && alt != id
        {
            krypto::vergiss_schluessel(alt);
        }

        let stand = Spielerstand {
            paket: kopf.paket.clone(),
            erstellt: kopf.erstellt,
            generation: kopf.generation,
            orte: orte.values().filter_map(|o| o.strip_prefix(&self.wurzel).ok()).map(|r| r.to_string_lossy().replace('\\', "/")).collect(),
        };
        ablage::schreibe_atomar(
            &self.wurzel.join(STAND),
            toml::to_string(&stand).expect("schreibbar").as_bytes(),
        )?;
        if !neu.is_empty() {
            let liste = NeuFuerDich {
                erstellt: jetzt,
                eintraege: neu,
            };
            ablage::schreibe_atomar(
                &self.wurzel.join(NEU_FUER_DICH),
                toml::to_string(&liste).expect("schreibbar").as_bytes(),
            )?;
        }
        Ok(Eingelesen {
            anzeigename: kopf.anzeigename.clone(),
            name: kopf.name.clone(),
            welten: inhalt.welten.iter().map(|w| w.name.clone()).collect(),
            neu: zahl_neu,
            geaendert: zahl_anders,
            entfernt,
        })
    }

    /// Wo jede Welt beim Spieler liegt: ein vorhandener Bereich derselben
    /// Kennung, sonst ein Ordner wie bei der Spielleitung.
    pub(crate) fn welt_orte(&self, welten: &[Welt]) -> Ergebnis<HashMap<String, PathBuf>> {
        let vorhanden: HashMap<String, PathBuf> = self
            .arbeitsbereiche()?
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .map(|b| (b.angaben.id.to_string(), b.ordner))
            .collect();
        Ok(welten
            .iter()
            .map(|w| {
                let ort = vorhanden
                    .get(&w.id.to_string())
                    .cloned()
                    .unwrap_or_else(|| self.wurzel.join(crate::dateiname::dateiname(&w.ordner)));
                (w.ordner.clone(), ort)
            })
            .collect())
    }

    /// Wohin eine Datei `<Welt>/…` beim Spieler gehört. Nie in sein Eigenes,
    /// nie aus dem Datenordner hinaus.
    pub(crate) fn ziel_in(&self, orte: &HashMap<String, PathBuf>, rel: &str) -> Option<PathBuf> {
        let (welt, rest) = rel.split_once('/')?;
        let erster = rest.split('/').next().unwrap_or_default();
        if rest.is_empty()
            || EIGENES.contains(&erster)
            || rest
                .split('/')
                .any(|t| t == ".." || t == "." || t.is_empty() || t.contains(['\\', ':']))
        {
            return None;
        }
        let ort = orte
            .get(welt)
            .cloned()
            .unwrap_or_else(|| self.wurzel.join(crate::dateiname::dateiname(welt)));
        Some(ort.join(rest))
    }

    /// Entfernt in diesen Welten eines Spielers, was dort liegt, aber nicht in
    /// `soll` steht ([`vergleichspfad`]). Nur in den Ordnern, die ganz von der
    /// Spielleitung kommen; Eigenes des Spielers bleibt.
    pub(crate) fn raeume_welten_auf<'a>(&self, orte: impl Iterator<Item = &'a PathBuf>, soll: &std::collections::HashSet<String>) -> Ergebnis<usize> {
        let mut entfernt = 0;
        for ort in orte.filter(|o| o.starts_with(&self.wurzel) && **o != self.wurzel) {
            for ordner in GESCHICKTES {
                for d in archiv::sammle(&ort.join(ordner), &|_| false)? {
                    if !soll.contains(&vergleichspfad(&d.pfad)) {
                        ablage::entferne(&d.pfad).map_err(Fehler::datei(&d.pfad))?;
                        entfernt += 1;
                    }
                }
            }
        }
        Ok(entfernt)
    }

    /// Die verschlossenen Bilder, die hier liegen. Leer, wenn hier schon ein
    /// Paket eingelesen wurde: Dessen Bilder warten auf das nächste Paket.
    pub(crate) fn gesperrte_ohne_paket(&self) -> Vec<String> {
        if self.wurzel.join(STAND).is_file() {
            return Vec::new();
        }
        archiv::sammle(&self.wurzel.join(GESPERRT), &|_| false).unwrap_or_default().into_iter().map(|d| d.rel).collect()
    }

    /// „Neu für dich“ aus dem letzten Paket.
    pub fn neu_fuer_dich(&self) -> NeuFuerDich {
        ablage::lies_text(&self.wurzel.join(NEU_FUER_DICH))
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Nach der Anmeldung eines Spielers an seinem PC: Ab jetzt lassen sich
    /// seine Daten lesen, und Neues wird mit seinem Schlüssel geschrieben.
    pub fn schliesse_spielerordner_auf(&self, anmeldung: &konten::Spieleranmeldung) {
        if let Some((_, generation)) = self.eigenes_spielerkonto() {
            let id = schluessel_id(&anmeldung.konto, generation);
            krypto::merke_schluessel(id, anmeldung.schluessel.clone());
            krypto::verschluessle_unter(&self.wurzel, id);
        }
    }

    /// Beim Abmelden: Die Daten sind wieder zu.
    pub fn schliesse_spielerordner_ab(&self) {
        if let Some((k, g)) = self.eigenes_spielerkonto() {
            krypto::schreibe_offen_unter(&self.wurzel);
            krypto::vergiss_schluessel(schluessel_id(&k, g));
        }
    }
}

/// Liest den offenen Kopf einer Paketdatei und wo der verschlüsselte Teil beginnt.
fn lies_kopf(paket: &Path) -> Ergebnis<(Kopf, u64)> {
    let mut ein = BufReader::new(fs::File::open(paket).map_err(Fehler::datei(paket))?);
    let mut magie = [0u8; 8];
    let mut laenge = [0u8; 4];
    let unlesbar = || Fehler::PaketUnlesbar("Das ist keine Paketdatei von Kaiserreich.".into());
    ein.read_exact(&mut magie).map_err(|_| unlesbar())?;
    if &magie != MAGIE {
        return Err(unlesbar());
    }
    ein.read_exact(&mut laenge).map_err(|_| unlesbar())?;
    let laenge = u32::from_le_bytes(laenge) as usize;
    if laenge > 4 * 1024 * 1024 {
        return Err(unlesbar());
    }
    let mut kopf = vec![0u8; laenge];
    ein.read_exact(&mut kopf).map_err(|_| unlesbar())?;
    let kopf: Kopf =
        serde_json::from_slice(&kopf).map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
    crate::format::pruefe_version(kopf.formatversion)?;
    Ok((kopf, (MAGIE.len() + 4 + laenge) as u64))
}

/// Wem ein Paket gehört, ohne es zu öffnen: Anzeigename und Spielername.
pub fn paket_fuer(paket: &Path) -> Ergebnis<(String, String)> {
    let (kopf, _) = lies_kopf(paket)?;
    Ok((kopf.anzeigename, kopf.name))
}

fn archiv_freier_name(ordner: &Path, name: &str) -> PathBuf {
    let erst = ordner.join(format!("{name}.{ENDUNG}"));
    if !erst.exists() {
        return erst;
    }
    (2..)
        .map(|n| ordner.join(format!("{name} ({n}).{ENDUNG}")))
        .find(|p| !p.exists())
        .expect("Es gibt immer einen freien Namen")
}

#[cfg(test)]
pub(crate) mod tests;
