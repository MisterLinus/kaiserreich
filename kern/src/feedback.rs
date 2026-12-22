//! Feedback der Spieler an die Spielleitung (Schritt 12g).
//!
//! Ein Spieler schreibt, was ihm auffällt (Fehler, Wunsch, Sonstiges), und
//! hängt bis zu fünf Bilder an. Version und geöffnete Seite gehen von selbst
//! mit, der Fehlerbericht des Geräts nur, wenn er das Häkchen setzt (E-125).
//! Alles zusammen wird mit seinem Kontoschlüssel verschlossen; der Server
//! sieht nur Zeichensalat, und nur die App der Spielleitung öffnet es, weil
//! sie die Kontoschlüssel vergibt.
//!
//! Ohne Netz wartet das verschlossene Feedback im Ausgang und geht später
//! hinaus. Bei der Spielleitung liegt es nach dem Abholen offen im
//! Datenordner, mit dem Zustand neu, gelesen oder erledigt. Es reist mit dem
//! Abgleich zwischen ihren Geräten (Schritt 12f).
//!
//! ```text
//! <Datenordner>/feedback-ausgang/<Kennung>.txt   beim Spieler: verschlossen, wartet
//! <Datenordner>/feedback/<Kennung>/eintrag.json  bei der Spielleitung
//! <Datenordner>/feedback/<Kennung>/bild-1.jpg …
//! ```

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel};
use crate::schutz::{aus_hex, hex};

pub const ORDNER: &str = "feedback";
pub const AUSGANG: &str = "feedback-ausgang";
const EINTRAG: &str = "eintrag.json";
/// Höchstens so viele Bilder je Feedback (Linus, Plan 12g).
pub const BILDER_HOECHSTENS: usize = 5;
/// So lang darf der Text sein.
pub const TEXT_HOECHSTENS: usize = 20_000;
/// Vorsatz der verschlossenen Bytes, damit eine andere Form später auffällt.
const KOPF: &[u8] = b"KRFB1";

/// Was ein Spieler schickt, im Klartext.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Feedback {
    /// `fehler`, `wunsch` oder `sonstiges`.
    pub art: String,
    pub text: String,
    pub version: String,
    /// Die geöffnete Seite, wie der Tab sie nennt.
    pub seite: String,
    pub zeit: u64,
    /// Der bereinigte Fehlerbericht des Geräts, wenn er mitgehen sollte.
    pub bericht: Option<String>,
    /// Verkleinerte Bilder (JPEG).
    pub bilder: Vec<Vec<u8>>,
}

#[derive(Serialize, Deserialize)]
struct Kopf {
    art: String,
    text: String,
    version: String,
    seite: String,
    zeit: u64,
    #[serde(default)]
    bericht: Option<String>,
    bilder: Vec<u64>,
}

/// Wie weit die Spielleitung mit einem Feedback ist.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Neu,
    Gelesen,
    Erledigt,
}

/// Ein Feedback bei der Spielleitung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Eingang {
    pub id: String,
    /// Die Kennung des Kontos.
    pub konto: String,
    /// Wie die Spielleitung das Konto kennt.
    pub name: String,
    pub art: String,
    pub text: String,
    pub version: String,
    pub seite: String,
    pub zeit: u64,
    #[serde(default)]
    pub bericht: Option<String>,
    pub bilder: u32,
    #[serde(default)]
    pub status: Status,
}

/// Eine neue Kennung für ein Feedback: 32 Zeichen Hex.
pub fn neue_kennung() -> String {
    hex(&krypto::zufall::<16>())
}

/// Ist das eine Kennung, wie sie [`neue_kennung`] vergibt?
pub fn ist_kennung(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn zweck(konto: &Kennung, id: &str) -> Vec<u8> {
    format!("kaiserreich-feedback\0{}\0{id}", konto.als_str()).into_bytes()
}

/// Verschließt ein Feedback mit dem Kontoschlüssel. Die Kennung gehört dazu,
/// damit niemand ein Feedback unter anderer Kennung noch einmal einreicht.
pub fn versiegle(kontoschluessel: &Schluessel, konto: &Kennung, id: &str, f: &Feedback) -> String {
    let kopf = Kopf {
        art: f.art.clone(),
        text: f.text.clone(),
        version: f.version.clone(),
        seite: f.seite.clone(),
        zeit: f.zeit,
        bericht: f.bericht.clone(),
        bilder: f.bilder.iter().map(|b| b.len() as u64).collect(),
    };
    let k = serde_json::to_vec(&kopf).unwrap_or_default();
    let mut klar = Vec::with_capacity(KOPF.len() + 4 + k.len() + f.bilder.iter().map(Vec::len).sum::<usize>());
    klar.extend_from_slice(KOPF);
    klar.extend_from_slice(&(k.len() as u32).to_le_bytes());
    klar.extend_from_slice(&k);
    for b in &f.bilder {
        klar.extend_from_slice(b);
    }
    hex(&krypto::versiegle(kontoschluessel, &klar, &zweck(konto, id)))
}

pub(crate) fn oeffne_mit(kontoschluessel: &Schluessel, konto: &Kennung, id: &str, daten: &str) -> Option<Feedback> {
    let klar = krypto::entsiegle(kontoschluessel, &aus_hex(daten)?, &zweck(konto, id))?;
    let rest = klar.strip_prefix(KOPF)?;
    let laenge = u32::from_le_bytes(rest.get(..4)?.try_into().ok()?) as usize;
    let kopf: Kopf = serde_json::from_slice(rest.get(4..4 + laenge)?).ok()?;
    let mut pos = 4 + laenge;
    let mut bilder = Vec::new();
    for l in kopf.bilder.iter().take(BILDER_HOECHSTENS + 1) {
        let ende = pos.checked_add(usize::try_from(*l).ok()?)?;
        bilder.push(rest.get(pos..ende)?.to_vec());
        pos = ende;
    }
    Some(Feedback {
        art: kopf.art,
        text: kopf.text,
        version: kopf.version,
        seite: kopf.seite,
        zeit: kopf.zeit,
        bericht: kopf.bericht,
        bilder,
    })
}

/// Nur die bekannten Arten; alles andere zählt als „sonstiges“.
pub fn art(a: &str) -> &'static str {
    match a {
        "fehler" => "fehler",
        "wunsch" => "wunsch",
        _ => "sonstiges",
    }
}

impl Datenordner {
    // ---------- Beim Spieler: der Ausgang ----------

    /// Legt ein verschlossenes Feedback in den Ausgang.
    pub fn lege_feedback_bereit(&self, id: &str, daten: &str) -> Ergebnis<()> {
        if !ist_kennung(id) {
            return Err(Fehler::Feedback("Die Kennung des Feedbacks ist ungültig.".into()));
        }
        ablage::schreibe_atomar(&self.wurzel.join(AUSGANG).join(format!("{id}.txt")), daten.as_bytes())
    }

    /// Was im Ausgang wartet: Kennung und verschlossene Daten, das älteste zuerst.
    pub fn feedback_ausgang(&self) -> Vec<(String, String)> {
        let Ok(e) = std::fs::read_dir(self.wurzel.join(AUSGANG)) else {
            return Vec::new();
        };
        let mut aus: Vec<(std::time::SystemTime, String, String)> = e
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                let id = name.strip_suffix(".txt").filter(|i| ist_kennung(i))?.to_string();
                let zeit = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                let daten = ablage::lies_text(&e.path()).ok()?;
                Some((zeit, id, daten))
            })
            .collect();
        aus.sort();
        aus.into_iter().map(|(_, id, d)| (id, d)).collect()
    }

    /// Wie viele Feedbacks im Ausgang warten.
    pub fn feedback_wartend(&self) -> usize {
        std::fs::read_dir(self.wurzel.join(AUSGANG))
            .map(|e| e.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".txt")).count())
            .unwrap_or(0)
    }

    /// Ein Feedback ist beim Server angekommen.
    pub fn feedback_abgegeben(&self, id: &str) -> Ergebnis<()> {
        if !ist_kennung(id) {
            return Ok(());
        }
        let p = self.wurzel.join(AUSGANG).join(format!("{id}.txt"));
        if p.exists() {
            ablage::entferne(&p).map_err(Fehler::datei(&p))?;
        }
        Ok(())
    }

    // ---------- Bei der Spielleitung ----------

    fn feedbackordner(&self, id: &str) -> Ergebnis<std::path::PathBuf> {
        if !ist_kennung(id) {
            return Err(Fehler::Feedback("Dieses Feedback gibt es nicht.".into()));
        }
        Ok(self.wurzel.join(ORDNER).join(id))
    }

    /// Alle Feedbacks, das neueste zuerst.
    pub fn feedback_eingaenge(&self) -> Vec<Eingang> {
        let Ok(e) = std::fs::read_dir(self.wurzel.join(ORDNER)) else {
            return Vec::new();
        };
        let mut aus: Vec<Eingang> = e
            .flatten()
            .filter(|e| ist_kennung(&e.file_name().to_string_lossy()))
            .filter_map(|e| ablage::lies_text(&e.path().join(EINTRAG)).ok())
            .filter_map(|t| serde_json::from_str(&t).ok())
            .collect();
        aus.sort_by(|a, b| b.zeit.cmp(&a.zeit).then_with(|| a.id.cmp(&b.id)));
        aus
    }

    /// Liegt dieses Feedback schon hier?
    pub fn hat_feedback(&self, id: &str) -> bool {
        self.feedbackordner(id).is_ok_and(|o| o.join(EINTRAG).exists())
    }

    /// Legt ein abgeholtes Feedback ab. Die Bilder zuerst, damit ein
    /// Eintrag nie auf fehlende Bilder zeigt.
    pub fn speichere_feedback(&self, id: &str, konto: &Kennung, name: &str, f: &Feedback) -> Ergebnis<Eingang> {
        let o = self.feedbackordner(id)?;
        let bilder: Vec<&Vec<u8>> = f.bilder.iter().take(BILDER_HOECHSTENS).collect();
        for (i, b) in bilder.iter().enumerate() {
            ablage::schreibe_atomar(&o.join(format!("bild-{}.jpg", i + 1)), b)?;
        }
        let e = Eingang {
            id: id.into(),
            konto: konto.als_str().to_string(),
            name: name.into(),
            art: art(&f.art).into(),
            text: f.text.chars().take(TEXT_HOECHSTENS).collect(),
            version: f.version.chars().take(40).collect(),
            seite: f.seite.chars().take(200).collect(),
            zeit: f.zeit,
            bericht: f.bericht.clone(),
            bilder: bilder.len() as u32,
            status: Status::Neu,
        };
        ablage::schreibe_atomar(&o.join(EINTRAG), &serde_json::to_vec_pretty(&e).expect("immer schreibbar"))?;
        Ok(e)
    }

    /// Ein Bild eines Feedbacks, gezählt ab 1.
    pub fn feedback_bild(&self, id: &str, nr: u32) -> Ergebnis<Vec<u8>> {
        if !(1..=BILDER_HOECHSTENS as u32).contains(&nr) {
            return Err(Fehler::Feedback("Dieses Bild gibt es nicht.".into()));
        }
        ablage::lies_bytes(&self.feedbackordner(id)?.join(format!("bild-{nr}.jpg")))
    }

    /// Setzt den Zustand eines Feedbacks.
    pub fn setze_feedback_status(&self, id: &str, status: Status) -> Ergebnis<Eingang> {
        let p = self.feedbackordner(id)?.join(EINTRAG);
        let mut e: Eingang = serde_json::from_str(&ablage::lies_text(&p)?)
            .map_err(|_| Fehler::Feedback("Dieses Feedback ist unlesbar.".into()))?;
        if e.status != status {
            e.status = status;
            ablage::schreibe_atomar(&p, &serde_json::to_vec_pretty(&e).expect("immer schreibbar"))?;
        }
        Ok(e)
    }

    /// Löscht ein Feedback samt Bildern.
    pub fn loesche_feedback(&self, id: &str) -> Ergebnis<()> {
        let o = self.feedbackordner(id)?;
        if o.exists() {
            crate::platte::remove_dir_all(&o).map_err(Fehler::datei(&o))?;
            ablage::vermerke_aenderung();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe() -> Feedback {
        Feedback {
            art: "fehler".into(),
            text: "Der Knopf klemmt".into(),
            version: "0.3.1".into(),
            seite: "Übersicht".into(),
            zeit: 7,
            bericht: Some("Zeile 1".into()),
            bilder: vec![vec![0xff, 0xd8, 1, 2, 3], vec![0xff, 0xd8, 9]],
        }
    }

    #[test]
    fn verschlossen_steht_nichts_lesbar_und_nur_der_richtige_schluessel_oeffnet() {
        let k = Schluessel::neu();
        let konto = Kennung::neu();
        let id = neue_kennung();
        let d = versiegle(&k, &konto, &id, &probe());
        assert!(!d.contains(&hex(b"Knopf")));
        assert_eq!(oeffne_mit(&k, &konto, &id, &d), Some(probe()));
        assert_eq!(oeffne_mit(&Schluessel::neu(), &konto, &id, &d), None);
        assert_eq!(oeffne_mit(&k, &Kennung::neu(), &id, &d), None);
        assert_eq!(oeffne_mit(&k, &konto, &neue_kennung(), &d), None, "unter anderer Kennung gilt es nicht");
    }

    #[test]
    fn ausgang_und_eingang() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path().to_path_buf());
        let id = neue_kennung();
        d.lege_feedback_bereit(&id, "abcd").unwrap();
        assert_eq!(d.feedback_ausgang(), vec![(id.clone(), "abcd".to_string())]);
        assert_eq!(d.feedback_wartend(), 1);
        d.feedback_abgegeben(&id).unwrap();
        assert_eq!(d.feedback_wartend(), 0);
        assert!(d.lege_feedback_bereit("../x", "abcd").is_err());

        let konto = Kennung::neu();
        let e = d.speichere_feedback(&id, &konto, "Bena", &probe()).unwrap();
        assert_eq!(e.bilder, 2);
        assert!(d.hat_feedback(&id));
        assert_eq!(d.feedback_bild(&id, 2).unwrap(), vec![0xff, 0xd8, 9]);
        assert!(d.feedback_bild(&id, 3).is_err());
        assert!(d.feedback_bild("../../schutz", 1).is_err());
        assert_eq!(d.setze_feedback_status(&id, Status::Erledigt).unwrap().status, Status::Erledigt);
        assert_eq!(d.feedback_eingaenge()[0].status, Status::Erledigt);
        d.loesche_feedback(&id).unwrap();
        assert!(d.feedback_eingaenge().is_empty());
    }
}
