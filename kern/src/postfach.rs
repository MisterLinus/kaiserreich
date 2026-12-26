//! Das Postfach der Spielleitung (0.5.3): Feedback, Notizen und Kommentare
//! der Spieler an einem Ort.
//!
//! Feedback (`feedback.rs`) und Kommentare (`kommentare.rs`) tragen ihren
//! Zustand selbst. Die Notizen kommen bei jedem Abholen als ganze Liste aus
//! der Cloud der Spieler; welche davon gelesen oder erledigt sind, steht
//! hier, je Notiz in einer eigenen Datei. So reist der Vermerk mit dem
//! Abgleich zu den anderen Geräten, ohne dass zwei sich in die Quere kommen.
//! Ändert der Spieler die Notiz, gilt sie wieder als neu.
//!
//! ```text
//! <Datenordner>/postfach/<Prüfwert aus Konto und Notiz>.json
//! ```

use std::path::PathBuf;

pub use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::cloud::Spielernotiz;
use crate::datenordner::Datenordner;
use crate::fehler::Ergebnis;
use crate::feedback::Status;
use crate::kommentare::Stand;
use crate::schutz::hex;

pub const ORDNER: &str = "postfach";

#[derive(Serialize, Deserialize)]
struct Vermerk {
    /// Die Fassung der Notiz, zu der der Vermerk gehört.
    geaendert: Timestamp,
    status: Status,
}

/// Eine Notiz eines Spielers im Postfach.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Postnotiz {
    pub konto: String,
    #[serde(flatten)]
    pub notiz: Spielernotiz,
    pub status: Status,
}

impl Datenordner {
    /// Der Name der Datei kommt nie vom Spieler: Seine Kennung der Notiz
    /// könnte alles enthalten.
    fn vermerkdatei(&self, konto: &str, notiz: &str) -> PathBuf {
        let mut h = Sha256::new();
        h.update(konto.as_bytes());
        h.update([0]);
        h.update(notiz.as_bytes());
        self.wurzel.join(ORDNER).join(format!("{}.json", &hex(&h.finalize())[..32]))
    }

    /// Die freigegebenen Notizen aller Spieler, die neueste zuerst.
    pub fn postnotizen(&self) -> Vec<Postnotiz> {
        let mut aus: Vec<Postnotiz> = Vec::new();
        for (konto, wert) in self.spielerkonten_cloud().unwrap_or_default() {
            let notizen: Vec<Spielernotiz> = wert.get("notizen").cloned().and_then(|n| serde_json::from_value(n).ok()).unwrap_or_default();
            // „Nur für mich“ kommt nie hierher; das sichert schon der Weg.
            for notiz in notizen.into_iter().filter(|n| n.notiz.fuer_admin) {
                let vermerk: Option<Vermerk> = ablage::lies_text(&self.vermerkdatei(&konto, &notiz.notiz.id)).ok().and_then(|t| serde_json::from_str(&t).ok());
                let status = vermerk.filter(|v| v.geaendert == notiz.notiz.geaendert).map(|v| v.status).unwrap_or_default();
                aus.push(Postnotiz { konto: konto.clone(), notiz, status });
            }
        }
        aus.sort_by(|a, b| b.notiz.notiz.geaendert.cmp(&a.notiz.notiz.geaendert).then_with(|| a.notiz.notiz.id.cmp(&b.notiz.notiz.id)));
        aus
    }

    /// Vermerkt, wie weit die Spielleitung mit einer Notiz ist.
    pub fn setze_notizstatus(&self, konto: &str, notiz: &str, geaendert: Timestamp, status: Status) -> Ergebnis<()> {
        let v = Vermerk { geaendert, status };
        ablage::schreibe_atomar(&self.vermerkdatei(konto, notiz), &serde_json::to_vec(&v).expect("immer schreibbar"))
    }

    /// Wie viel im Postfach neu ist: Feedback, Notizen, Kommentare und Hinweise zu Bögen.
    pub fn post_neu(&self) -> usize {
        let feedback = self.feedback_eingaenge().iter().filter(|e| e.status == Status::Neu).count();
        let notizen = self.postnotizen().iter().filter(|n| n.status == Status::Neu).count();
        let kommentare: usize = self
            .arbeitsbereiche()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .map(|b| b.kommentare().iter().filter(|k| k.stand == Stand::Wartet && !k.gelesen).count())
            .sum();
        let boegen = self.bogenhinweise().iter().filter(|h| h.status == Status::Neu).count();
        feedback + notizen + kommentare + boegen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn gelesenes_bleibt_gelesen_bis_die_notiz_sich_aendert() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path().to_path_buf());
        let lege = |zeit: &str| {
            let notiz = |id: &str, admin: bool| serde_json::json!({"bereich": "welt00001", "notiz": {"id": id, "text": "Hallo", "fuer_admin": admin, "geaendert": zeit}});
            let k = BTreeMap::from([("bena".to_string(), serde_json::json!({"notizen": [notiz("../../n1", true), notiz("n2", false)]}))]);
            d.speichere_spielerkonten_cloud(&k).unwrap();
        };
        lege("2026-12-23T10:00:00Z");
        let n = d.postnotizen();
        assert_eq!(n.len(), 1, "„Nur für mich“ erscheint nie");
        assert_eq!((n[0].status, d.post_neu()), (Status::Neu, 1));
        d.setze_notizstatus("bena", "../../n1", n[0].notiz.notiz.geaendert, Status::Gelesen).unwrap();
        assert_eq!((d.postnotizen()[0].status, d.post_neu()), (Status::Gelesen, 0));
        assert_eq!(std::fs::read_dir(tmp.path().join(ORDNER)).unwrap().count(), 1, "der Vermerk bleibt im eigenen Ordner");
        lege("2026-12-23T11:00:00Z");
        assert_eq!((d.postnotizen()[0].status, d.post_neu()), (Status::Neu, 1));
    }

    /// Der Vermerk reist zum anderen PC, die Liste der Notizen nicht.
    #[test]
    fn der_vermerk_gehoert_zum_geraeteabgleich() {
        assert!(crate::geraete::gehoert_dazu("postfach/0123.json"));
        assert!(crate::geraete::gehoert_dazu("Welt/kommentare/0123.json"));
        assert!(!crate::geraete::gehoert_dazu("cloud/spielerkonten.json"));
    }
}
