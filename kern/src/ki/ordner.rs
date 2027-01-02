//! Wo die KI ihre Dateien ablegt: Berichte, Protokoll, Entscheidungen,
//! Profile, Vorlagen und Bildangaben.
//!
//! ```text
//! ki-verwaltung/
//!   profile/<id>.json
//!   profile/bilder/<kennung>.<endung>
//!   vorlagen/<kennung>.json
//!   gespraech/              siehe [`super::gespraech`]
//!   bereiche/<Bereich-Kennung>/
//!     auftraege/<kennung>.json
//!     protokoll/<kennung>.json
//!     entscheidungen/<kennung>.json
//!     blickwinkel/<kennung>.json
//!     bildangaben.json
//! ```
//!
//! Der Ordner liegt an der Wurzel des Datenordners und nicht im
//! Arbeitsbereich: Sonst löschte ein Speicherplatz ihn mit, und das
//! Spielerpaket läse darin. Darin steht Text der Welt, deshalb gilt: Ist die
//! Verschlüsselung eingeschaltet und der Schlüssel nicht da, wird nichts
//! geschrieben, auch nicht offen.

use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::abgewiesen;
use super::akte::FORMAT;
use crate::ablage;
use crate::datenordner::{ARBEITSBEREICH_DATEI, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::krypto;

pub const ORDNER: &str = "ki-verwaltung";

#[derive(Debug, Clone)]
pub struct Kiordner {
    daten: Datenordner,
}

impl Kiordner {
    /// Heißt schon ein Arbeitsbereich so, bleibt die KI aus.
    pub fn neu(daten: &Datenordner) -> Ergebnis<Self> {
        if daten.wurzel.join(ORDNER).join(ARBEITSBEREICH_DATEI).exists() {
            return Err(abgewiesen(format!("Der Ordner „{ORDNER}“ gehört schon einem Arbeitsbereich. Benenne den Arbeitsbereich um, dann geht die KI.")));
        }
        Ok(Self { daten: daten.clone() })
    }

    fn wurzel(&self) -> PathBuf {
        self.daten.wurzel.join(ORDNER)
    }

    pub(super) fn bereiche(&self) -> PathBuf {
        self.wurzel().join("bereiche")
    }

    /// Alles, was zu einem Arbeitsbereich gehört.
    pub(crate) fn bereich(&self, bereich: &Kennung) -> PathBuf {
        self.bereiche().join(bereich.als_str())
    }

    pub fn auftraege(&self, bereich: &Kennung) -> PathBuf {
        self.bereich(bereich).join("auftraege")
    }

    pub fn protokoll(&self, bereich: &Kennung) -> PathBuf {
        self.bereich(bereich).join("protokoll")
    }

    pub fn entscheidungen(&self, bereich: &Kennung) -> PathBuf {
        self.bereich(bereich).join("entscheidungen")
    }

    /// Die eine Datei je Arbeitsbereich.
    pub fn bildangaben(&self, bereich: &Kennung) -> PathBuf {
        self.bereich(bereich).join("bildangaben.json")
    }

    pub fn profile(&self) -> PathBuf {
        self.wurzel().join("profile")
    }

    pub fn vorlagen(&self) -> PathBuf {
        self.wurzel().join("vorlagen")
    }

    /// Die Gesprächsfigur und ihre Blätter je Kampagne (0.6.22).
    pub fn gespraech(&self) -> PathBuf {
        self.wurzel().join("gespraech")
    }

    pub fn schreibe<T: Serialize>(&self, datei: &Path, wert: &T) -> Ergebnis<()> {
        self.schreibe_bytes(datei, &serde_json::to_vec_pretty(wert).expect("immer schreibbar"))
    }

    /// Verschlüsselt selbst. `schreibe_atomar` schriebe offen, wenn der
    /// Schlüssel fehlt, denn beim Sperren verschwindet er vor der Anmeldung.
    /// Der Schlüssel wird nur einmal geholt: Zwischen Nachsehen und
    /// Schreiben kann ihn dann niemand mehr wegnehmen.
    pub fn schreibe_bytes(&self, datei: &Path, bytes: &[u8]) -> Ergebnis<()> {
        match krypto::schreibschluessel(datei) {
            Some((id, schluessel)) => ablage::schreibe_atomar(datei, &krypto::verschluessle(&schluessel, id, bytes)),
            None if self.daten.schutzstand()?.verschluesselung => Err(Fehler::Gesperrt),
            None => ablage::schreibe_atomar(datei, bytes),
        }
    }
}

/// Liest eine Datei. Was eine neuere App geschrieben hat, wird nicht gelesen
/// und nicht verändert.
pub fn lies<T: DeserializeOwned>(datei: &Path) -> Ergebnis<T> {
    lies_bis(datei, FORMAT)
}

pub(super) fn lies_bis<T: DeserializeOwned>(datei: &Path, bekannt: u32) -> Ergebnis<T> {
    #[derive(Deserialize)]
    struct Kopf {
        format: u32,
    }
    // Nur die Stelle: Der Text des Fehlers zitiert sonst den Inhalt.
    let unlesbar = |e: serde_json::Error| Fehler::EinstellungUnlesbar { pfad: datei.to_path_buf(), grund: format!("Zeile {}, Spalte {}", e.line(), e.column()) };
    let bytes = ablage::lies_bytes(datei)?;
    let Kopf { format } = serde_json::from_slice(&bytes).map_err(unlesbar)?;
    if format > bekannt {
        return Err(Fehler::FormatZuNeu { gefunden: format, bekannt });
    }
    serde_json::from_slice(&bytes).map_err(unlesbar)
}

/// Alle Dateien eines Ordners, nach Namen geordnet.
#[derive(Debug, Clone)]
pub struct Alle<T> {
    pub werte: Vec<T>,
    /// Namen der Dateien, die sich nicht lesen lassen.
    pub unlesbar: Vec<String>,
    /// So viel Platz belegen alle zusammen.
    pub bytes: u64,
}

/// Fehlt der Ordner, ist die Liste leer. Eine unlesbare Datei stört die
/// anderen nicht; ist die App gesperrt, kommt gar nichts.
pub fn lies_alle<T: DeserializeOwned>(ordner: &Path) -> Ergebnis<Alle<T>> {
    lies_alle_bis(ordner, FORMAT)
}

/// Für Dateien mit einer eigenen Zählung der Formate.
pub(super) fn lies_alle_bis<T: DeserializeOwned>(ordner: &Path, bekannt: u32) -> Ergebnis<Alle<T>> {
    sammle(ordner, |datei| lies_bis(datei, bekannt).map(Some))
}

/// Jede Datei muss heißen, wie sie sich nennt, sonst gilt sie als unlesbar:
/// „Entfernen“ träfe sonst eine andere.
pub(super) fn lies_benannte<T: DeserializeOwned>(ordner: &Path, name: impl Fn(&T) -> &str) -> Ergebnis<Alle<T>> {
    sammle(ordner, |datei| Ok(Some(lies(datei)?).filter(|wert| datei.file_stem().is_some_and(|s| s == name(wert)))))
}

/// `None` von `lies` gilt als unlesbar.
fn sammle<T>(ordner: &Path, lies: impl Fn(&Path) -> Ergebnis<Option<T>>) -> Ergebnis<Alle<T>> {
    let mut alle = Alle { werte: Vec::new(), unlesbar: Vec::new(), bytes: 0 };
    let eintraege = match fs::read_dir(ordner) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(alle),
        Err(e) => return Err(Fehler::datei(ordner)(e)),
    };
    let mut dateien: Vec<PathBuf> = eintraege.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json") && p.is_file()).collect();
    dateien.sort();
    for datei in dateien {
        alle.bytes += fs::metadata(&datei).map_or(0, |m| m.len());
        match lies(&datei) {
            Ok(Some(wert)) => alle.werte.push(wert),
            Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
            Ok(None) | Err(_) => alle.unlesbar.push(datei.file_name().unwrap_or_default().to_string_lossy().into_owned()),
        }
    }
    Ok(alle)
}

/// Ob dieser Pfad ab dem Datenordner zur Verwaltung der KI gehört. Spieler
/// sehen davon nie etwas. Gefragt wird nach ihren Unterordnern, denn ein alter
/// Arbeitsbereich kann so heißen wie der Ordner, und der geht Spieler an.
pub fn ist_verwaltung(rel: &str) -> bool {
    matches!(rel.split('/').collect::<Vec<_>>()[..], [ORDNER, "profile" | "vorlagen" | "bereiche" | "gespraech", _, ..])
}

/// Ob dieser Pfad ab dem Datenordner ein Eintrag aus dem Archiv der
/// Entscheidungen ist.
pub fn ist_entscheidung(rel: &str) -> bool {
    let teile: Vec<&str> = rel.split('/').collect();
    matches!(teile[..], [ORDNER, "bereiche", _, "entscheidungen", datei] if datei.ends_with(".json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archiv;
    use crate::datenordner::Art;
    use crate::krypto::Kosten;
    use crate::spielerpaket::tests::{JETZT, auspacken, welt};

    /// Kommt sonst nirgends vor.
    const WORT: &str = "Quarzgeheimnis";

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Zettel {
        format: u32,
        text: String,
    }

    fn zettel(format: u32) -> Zettel {
        Zettel { format, text: format!("{WORT} karten/xylofant.png") }
    }

    fn kennung() -> Kennung {
        Kennung::parse("bereich000001").unwrap()
    }

    #[test]
    fn ki_verwaltung_ist_verschluesselt() {
        let w = welt();
        let ordner = Kiordner::neu(&w.daten).unwrap();
        let k = kennung();
        for (i, datei) in [ordner.auftraege(&k).join("a.json"), ordner.protokoll(&k).join("a.json"), ordner.entscheidungen(&k).join("a.json"), ordner.bildangaben(&k), ordner.profile().join("a.json"), ordner.vorlagen().join("a.json")].into_iter().enumerate() {
            ordner.schreibe(&datei, &zettel(1)).unwrap();
            let roh = fs::read(&datei).unwrap();
            assert!(krypto::ist_verschluesselt(&roh) && !String::from_utf8_lossy(&roh).contains(WORT), "{i}");
            assert_eq!(lies::<Zettel>(&datei).unwrap(), zettel(1), "{i}");
        }
        let bild = ordner.profile().join("bilder").join("bild00000001.png");
        ordner.schreibe_bytes(&bild, WORT.as_bytes()).unwrap();
        assert!(krypto::datei_ist_verschluesselt(&bild));
        assert_eq!(ablage::lies_bytes(&bild).unwrap(), WORT.as_bytes());
    }

    #[test]
    fn ohne_schluessel_wird_nichts_geschrieben() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let (anmeldung, _) = daten.richte_schutz_ein_mit("Admin Passwort 1", Kosten::PROBE, Kosten::PROBE).unwrap();
        daten.schliesse_auf(&anmeldung);
        let ordner = Kiordner::neu(&daten).unwrap();
        let datei = ordner.auftraege(&kennung()).join("a.json");
        // Ein Schutz ohne Verschlüsselung schreibt offen, wie überall.
        ordner.schreibe(&datei, &zettel(1)).unwrap();
        assert!(!krypto::datei_ist_verschluesselt(&datei));
        fs::remove_file(&datei).unwrap();

        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        ordner.schreibe(&datei, &zettel(1)).unwrap();
        // Der Schlüssel ist weg, die Anmeldung gibt es noch.
        krypto::vergiss_schluessel(anmeldung.id);
        let neue = ordner.auftraege(&kennung()).join("b.json");
        assert!(matches!(ordner.schreibe(&neue, &zettel(1)), Err(Fehler::Gesperrt)));
        let namen: Vec<_> = fs::read_dir(ordner.auftraege(&kennung())).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(namen, ["a.json"], "auch keine Hilfsdatei");
        assert!(krypto::datei_ist_verschluesselt(&datei));
    }

    #[test]
    fn belegter_ordner_wird_abgewiesen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        assert!(Kiordner::neu(&daten).is_ok());
        // Aus der Zeit, bevor der Name vergeben war.
        fs::rename(&welt.ordner, tmp.path().join(ORDNER)).unwrap();
        let fehler = Kiordner::neu(&daten).unwrap_err();
        assert_eq!((fehler.art(), fehler.to_string().as_str()), ("ki", "Der Ordner „ki-verwaltung“ gehört schon einem Arbeitsbereich. Benenne den Arbeitsbereich um, dann geht die KI."));
    }

    #[test]
    fn ki_verwaltung_reist_nur_wohin_sie_soll() {
        let w = welt();
        let ordner = Kiordner::neu(&w.daten).unwrap();
        let id = &w.bereich.angaben.id;
        ordner.schreibe(&ordner.auftraege(id).join("akte.json"), &zettel(1)).unwrap();
        ordner.schreibe(&ordner.entscheidungen(id).join("eintrag.json"), &zettel(1)).unwrap();
        // Was Claude zu Bildern geheimer Artikel schrieb, und eigene Profile.
        let angabe = serde_json::from_value(serde_json::json!({
            "pruefwert": "aa", "beschreibung": format!("{WORT} auf dem Tor"), "schlagworte": [WORT], "artikel": [], "modell": null, "akte": null, "geaendert": "2026-12-23T12:00:00Z"
        }));
        crate::ki::bildangaben::uebernimm(&ordner, id, "karten/xylofant.png", angabe.unwrap()).unwrap();
        ordner.schreibe(&ordner.profile().join("chronist.json"), &zettel(1)).unwrap();
        ordner.schreibe(&ordner.vorlagen().join("vorlage000001.json"), &zettel(1)).unwrap();
        ordner.schreibe_bytes(&ordner.profile().join("bilder").join("bild00000001.png"), WORT.as_bytes()).unwrap();
        let rel = format!("{ORDNER}/bereiche/{id}/auftraege/akte.json");
        let namen = |archiv: &Path| archiv::liste(archiv).unwrap().into_iter().map(|e| e.name).collect::<Vec<_>>();

        // Sicherung und Komplett-Export nehmen sie mit, verschlüsselt.
        let basis = w._tmp.path().join("Sicherungen");
        let sicherung = w.daten.sichere(&basis, crate::sicherung::Anlass::Hand, &Default::default()).unwrap().neu.unwrap();
        let archiv = w.daten.sicherungsfach_pfad(&basis).unwrap().join(sicherung.datei);
        assert!(namen(&archiv).contains(&rel));
        for neu in [format!("bereiche/{id}/bildangaben.json"), "profile/chronist.json".into(), "vorlagen/vorlage000001.json".into()] {
            assert!(namen(&archiv).contains(&format!("{ORDNER}/{neu}")), "{neu}");
        }
        // Bilder liegen neben dem Archiv.
        let bild = w.daten.sicherungsfach_pfad(&basis).unwrap().join("medien").join(ORDNER).join("profile").join("bilder").join("bild00000001.png");
        assert!(krypto::datei_ist_verschluesselt(&bild));
        assert!(krypto::ist_verschluesselt(&archiv::lies_eintrag(&archiv, &rel).unwrap().unwrap()));
        let export = w.daten.exportiere(&w._tmp.path().join("Export"), &[], &Default::default(), &mut |_, _| {}).unwrap();
        assert!(namen(&export.datei).contains(&rel));

        // Ein Speicherplatz des Arbeitsbereichs nicht. Laden lässt sie liegen.
        w.bereich.speichere_auf_platz(1, "Vorher").unwrap();
        let platz = archiv::sammle(&w.bereich.ordner, &|_| false).unwrap().into_iter().find(|d| d.rel.ends_with("platz-1.zip")).unwrap();
        assert!(!namen(&platz.pfad).iter().any(|n| n.contains(ORDNER) || n.contains("akte.json") || n.contains("bildangaben")));
        w.bereich.lade_von_platz(1).unwrap();
        assert_eq!(lies::<Zettel>(&ordner.auftraege(id).join("akte.json")).unwrap(), zettel(1));

        // Zu den Spielern kommt nichts davon, und das Bild, das nur eine Akte
        // nennt, gilt nicht als benutzt.
        let paket = w.daten.erstelle_spielerpaket(&w.konto, &w._tmp.path().join("Pakete"), false, JETZT).unwrap();
        for (name, inhalt) in auspacken(&w, &paket.datei) {
            assert!(!name.contains(ORDNER) && !String::from_utf8_lossy(&inhalt).contains(WORT), "{name}");
        }
        let plan = w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap();
        assert!(!plan.teile.is_empty());
        assert!(plan.teile.iter().all(|t| !t.pfad.contains(ORDNER) && !["akte.json", "eintrag.json", "bildangaben", "chronist", "vorlage000001", "bild00000001"].iter().any(|n| t.pfad.contains(n))));

        // Auch nicht in die persönliche Cloud.
        for wer in [crate::cloud::Wer::Spielleitung, crate::cloud::Wer::Spieler(w.konto.clone())] {
            let stand = serde_json::to_string(&w.daten.cloudstand(&wer, &Default::default()).unwrap()).unwrap();
            assert!(!stand.contains(WORT) && !stand.contains(ORDNER));
        }
    }

    #[test]
    fn neueres_format_und_unlesbares() {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&Datenordner::neu(tmp.path())).unwrap();
        let auftraege = ordner.auftraege(&kennung());
        assert!(lies_alle::<Zettel>(&auftraege).unwrap().werte.is_empty());
        ordner.schreibe(&auftraege.join("a.json"), &zettel(1)).unwrap();
        ordner.schreibe(&auftraege.join("b.json"), &zettel(2)).unwrap();
        fs::write(auftraege.join("c.json"), format!("{{\"format\": 1, \"text\": {{\"{WORT}\": 1}}}}")).unwrap();
        fs::write(auftraege.join(".d.json.x.tmp"), "halb").unwrap();
        assert!(matches!(lies::<Zettel>(&auftraege.join("b.json")), Err(Fehler::FormatZuNeu { gefunden: 2, bekannt: 1 })));
        assert!(!lies::<Zettel>(&auftraege.join("c.json")).unwrap_err().to_string().contains(WORT), "der Fehler zitiert nichts");
        let alle = lies_alle::<Zettel>(&auftraege).unwrap();
        assert_eq!((alle.werte, alle.unlesbar), (vec![zettel(1)], vec!["b.json".to_string(), "c.json".into()]));
        assert!(alle.bytes > 100);
    }

    #[test]
    fn was_zur_verwaltung_gehoert_sieht_kein_spieler() {
        for rel in ["ki-verwaltung/bereiche/bereich000001/blickwinkel/abc.json", "ki-verwaltung/bereiche/bereich000001/auftraege/abc.json", "ki-verwaltung/profile/x.json", "ki-verwaltung/gespraech/figur.json", "ki-verwaltung/gespraech/bilder/x.png", "ki-verwaltung/gespraech/blaetter/x.json"] {
            assert!(ist_verwaltung(rel), "{rel}");
        }
    }

    #[test]
    fn erkennt_entscheidungen() {
        assert!(ist_entscheidung("ki-verwaltung/bereiche/bereich000001/entscheidungen/abc.json"));
        for rel in ["ki-verwaltung/bereiche/bereich000001/auftraege/abc.json", "ki-verwaltung/bereiche/bereich000001/entscheidungen/abc.tmp", "ki-verwaltung/bereiche/bereich000001/entscheidungen/tief/abc.json", "Welt/ki-verwaltung/bereiche/x/entscheidungen/abc.json", "ki-verwaltung"] {
            assert!(!ist_entscheidung(rel), "{rel}");
        }
    }
}
