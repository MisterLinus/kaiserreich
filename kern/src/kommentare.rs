//! Kommentare der Spieler unter Artikeln (0.5.3).
//!
//! Ein Spieler schreibt einen Kommentar unter einen Artikel. Er geht als
//! [`Sendung`] denselben verschlossenen Weg wie das Feedback (`feedback.rs`)
//! zur Spielleitung; der Dienst sieht nur Zeichensalat und braucht dafür
//! nichts Neues. Die Spielleitung gibt ihn von Hand frei, lässt ihn verdeckt
//! oder löscht ihn. Erst was sie freigibt, reist mit dem Wiki zu allen, die
//! den Artikel sehen, und zwar genau in der freigegebenen Fassung.
//!
//! Ändert der Spieler ihn, wartet die neue Fassung wieder; die freigegebene
//! bleibt solange stehen. Löscht der Spieler ihn, verschwindet er überall.
//! Kommentare eines gelöschten Kontos bleiben bei der Spielleitung, reisen
//! aber nicht mehr mit.
//!
//! ```text
//! <Welt>/kommentare/<Kennung>.json     bei der Spielleitung: ein Kommentar mit allem
//! <Welt>/kommentare/<Artikel>.json     beim Spieler: nur Freigegebenes
//! <Welt>/lese-ecke/<Nutzer>.toml       beim Spieler: seine eigenen
//! ```

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::feedback::{self, Feedback, ist_kennung};
use crate::kennung::Kennung;
use crate::krypto::Schluessel;

pub const ORDNER: &str = "kommentare";
/// Die Art, unter der eine [`Sendung`] im Feedback reist.
pub const ART: &str = "kommentar";
/// So lang darf ein Kommentar sein.
pub const TEXT_HOECHSTENS: usize = 4_000;
/// So lange merkt sich der Spieler, dass er einen Kommentar gelöscht hat.
const GELOESCHT_MERKEN: u64 = 30 * 24 * 3600;

/// Was ein Spieler schickt: eine neue Fassung oder die Bitte, sie zu löschen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sendung {
    pub bereich: String,
    pub artikel: String,
    pub id: String,
    /// Zählt mit jeder Änderung hoch. Eine ältere überholt nie eine neuere.
    pub fassung: u32,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub weg: bool,
}

/// Ein eigener Kommentar beim Spieler, in seiner Lese-Ecke.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Eigener {
    pub id: String,
    pub artikel: String,
    pub text: String,
    pub fassung: u32,
    pub zeit: u64,
    /// Gelöscht, aber in seinem Wiki vielleicht noch zu sehen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub weg: bool,
}

/// Was die Spielleitung über die neueste Fassung entschieden hat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stand {
    #[default]
    Wartet,
    Freigegeben,
    Verdeckt,
}

/// Die Fassung, die andere sehen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Freigabe {
    pub text: String,
    pub zeit: u64,
    pub fassung: u32,
}

/// Ein Kommentar bei der Spielleitung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kommentar {
    pub id: String,
    pub konto: String,
    /// Wie das Konto hieß, als der Kommentar kam.
    pub name: String,
    pub artikel: String,
    pub text: String,
    pub zeit: u64,
    pub fassung: u32,
    #[serde(default)]
    pub stand: Stand,
    /// Im Postfach schon aufgeklappt.
    #[serde(default)]
    pub gelesen: bool,
    #[serde(default)]
    pub freigabe: Option<Freigabe>,
    /// Gelöscht. Der Vermerk ohne Text bleibt liegen: Sonst brächte eine
    /// ältere Fassung, die später eintrifft, den Kommentar zurück.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub weg: bool,
}

/// Ein freigegebener Kommentar, wie ihn ein Spieler bekommt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gezeigt {
    pub id: String,
    pub name: String,
    pub text: String,
    pub zeit: u64,
    pub fassung: u32,
    /// Von dem Spieler selbst, für den diese Datei entstand.
    #[serde(default)]
    pub eigen: bool,
}

/// Was die Spielleitung mit einem Kommentar tut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Schritt {
    Gelesen,
    Freigeben,
    /// Die neueste Fassung bleibt verdeckt. Eine früher freigegebene bleibt stehen.
    Verdecken,
    /// Auch die freigegebene Fassung verschwindet bei den Spielern.
    Zurueckziehen,
    Loeschen,
}

/// Prüft und säubert den Text eines Kommentars.
pub fn pruefe_text(text: &str) -> Ergebnis<String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Fehler::Feedback("Schreib bitte erst etwas in den Kommentar.".into()));
    }
    if text.chars().count() > TEXT_HOECHSTENS {
        return Err(Fehler::Feedback(format!("Der Kommentar ist zu lang (höchstens {TEXT_HOECHSTENS} Zeichen).")));
    }
    Ok(text.to_string())
}

/// Liest eine Sendung aus einem geöffneten Feedback. `None`, wenn es keine
/// ist oder sie nicht stimmt; dann bleibt es gewöhnliches Feedback.
pub fn sendung(f: &Feedback) -> Option<Sendung> {
    if f.art != ART {
        return None;
    }
    let s: Sendung = serde_json::from_str(&f.text).ok()?;
    let gut = ist_kennung(&s.id) && Kennung::parse(&s.bereich).is_ok() && Kennung::parse(&s.artikel).is_ok();
    (gut && (s.weg || pruefe_text(&s.text).is_ok())).then_some(s)
}

/// Vereint die eigenen Kommentare zweier Geräte: Je Kommentar gilt die
/// höhere Fassung, bei gleicher die gelöschte, sonst die spätere.
pub fn vereine(a: &[Eigener], b: &[Eigener]) -> Vec<Eigener> {
    let mut aus: BTreeMap<&str, &Eigener> = BTreeMap::new();
    for k in a.iter().chain(b) {
        match aus.get(k.id.as_str()) {
            Some(v) if (v.fassung, v.weg, v.zeit) >= (k.fassung, k.weg, k.zeit) => {}
            _ => {
                aus.insert(&k.id, k);
            }
        }
    }
    aus.into_values().cloned().collect()
}

impl Arbeitsbereich {
    fn kommentardatei(&self, name: &str) -> std::path::PathBuf {
        self.ordner.join(ORDNER).join(format!("{name}.json"))
    }

    // ---------- Bei der Spielleitung ----------

    /// Alle Kommentare dieses Arbeitsbereichs, der älteste zuerst.
    pub fn kommentare(&self) -> Vec<Kommentar> {
        let Ok(e) = std::fs::read_dir(self.ordner.join(ORDNER)) else {
            return Vec::new();
        };
        let mut aus: Vec<Kommentar> = e
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().strip_suffix(".json").is_some_and(ist_kennung))
            .filter_map(|e| ablage::lies_text(&e.path()).ok())
            .filter_map(|t| serde_json::from_str::<Kommentar>(&t).ok())
            .filter(|k| !k.weg)
            .collect();
        aus.sort_by(|a, b| a.zeit.cmp(&b.zeit).then_with(|| a.id.cmp(&b.id)));
        aus
    }

    fn lies_kommentar(&self, id: &str) -> Ergebnis<Option<Kommentar>> {
        if !ist_kennung(id) {
            return Err(Fehler::Feedback("Diesen Kommentar gibt es nicht.".into()));
        }
        let p = self.kommentardatei(id);
        if !p.is_file() {
            return Ok(None);
        }
        serde_json::from_str(&ablage::lies_text(&p)?).map(Some).map_err(|_| Fehler::Feedback("Dieser Kommentar ist unlesbar.".into()))
    }

    fn schreibe_kommentar(&self, k: &Kommentar) -> Ergebnis<()> {
        ablage::schreibe_atomar(&self.kommentardatei(&k.id), &serde_json::to_vec_pretty(k).expect("immer schreibbar"))
    }

    /// Löscht den Text und merkt sich nur, bis zu welcher Fassung.
    fn entferne_kommentar(&self, k: Kommentar) -> Ergebnis<()> {
        self.schreibe_kommentar(&Kommentar { text: String::new(), freigabe: None, stand: Stand::Verdeckt, gelesen: true, weg: true, ..k })
    }

    /// Nimmt eine Sendung an. Gibt, ob sich etwas zum Ansehen getan hat.
    /// Ein Spieler kommt nur an seine eigenen Kommentare heran.
    pub fn nimm_kommentar_an(&self, konto: &Kennung, name: &str, zeit: u64, s: &Sendung) -> Ergebnis<bool> {
        let vorher = self.lies_kommentar(&s.id)?;
        if vorher.as_ref().is_some_and(|v| v.konto != konto.als_str()) {
            return Ok(false);
        }
        // Kannte das zweite Gerät des Spielers die letzte Fassung noch nicht,
        // zählt seine Nummer zu niedrig. Später geschrieben gilt trotzdem.
        // Fassung 1 ist nie eine Änderung, sondern nur noch einmal die erste.
        let spaeter = !s.weg && s.fassung > 1 && vorher.as_ref().is_some_and(|v| !v.weg && v.fassung >= s.fassung && zeit > v.zeit && v.text != s.text.trim());
        if !spaeter && vorher.as_ref().is_some_and(|v| v.weg && s.weg || v.fassung >= s.fassung && !s.weg) {
            return Ok(false);
        }
        let neu = Kommentar {
            id: s.id.clone(),
            konto: konto.als_str().to_string(),
            name: name.to_string(),
            // Er bleibt, wo er steht: Sonst erschiene Freigegebenes ungefragt unter einem anderen Artikel.
            artikel: vorher.as_ref().map_or_else(|| s.artikel.clone(), |v| v.artikel.clone()),
            text: if s.weg { String::new() } else { pruefe_text(&s.text)? },
            zeit,
            fassung: s.fassung.max(vorher.as_ref().map_or(0, |v| v.fassung + u32::from(spaeter))),
            stand: Stand::Wartet,
            gelesen: false,
            freigabe: vorher.and_then(|v| v.freigabe),
            weg: false,
        };
        if s.weg {
            self.entferne_kommentar(neu)?;
            return Ok(false);
        }
        self.schreibe_kommentar(&neu)?;
        Ok(true)
    }

    /// Führt einen Schritt der Spielleitung aus. `fassung` ist die, die sie
    /// vor sich hatte: Kam inzwischen eine neuere, wird die nicht ungelesen
    /// freigegeben.
    pub fn entscheide_kommentar(&self, id: &str, fassung: u32, schritt: Schritt) -> Ergebnis<()> {
        let mut k = self.lies_kommentar(id)?.filter(|k| !k.weg).ok_or_else(|| Fehler::Feedback("Diesen Kommentar gibt es nicht mehr.".into()))?;
        if k.fassung != fassung {
            return Err(Fehler::Feedback("Der Spieler hat den Kommentar inzwischen geändert. Sieh dir bitte die neue Fassung an.".into()));
        }
        match schritt {
            Schritt::Loeschen => return self.entferne_kommentar(k),
            Schritt::Gelesen => {}
            Schritt::Freigeben => {
                k.freigabe = Some(Freigabe { text: k.text.clone(), zeit: k.zeit, fassung: k.fassung });
                k.stand = Stand::Freigegeben;
            }
            Schritt::Verdecken => k.stand = Stand::Verdeckt,
            Schritt::Zurueckziehen => {
                k.freigabe = None;
                k.stand = Stand::Verdeckt;
            }
        }
        k.gelesen = true;
        self.schreibe_kommentar(&k)
    }

    /// Was von den Kommentaren zu den Spielern darf, je Artikel: nur
    /// freigegebene Fassungen, nur zu Artikeln aus `heute`, nur von Konten
    /// aus `namen`. `heute` nennt zu einer Kennung den Artikel, unter dem sie
    /// jetzt steht, falls der Betrachter ihn sieht.
    pub fn freigegebene_kommentare(&self, betrachter: Option<&str>, namen: &BTreeMap<String, String>, heute: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, Vec<Gezeigt>> {
        let mut aus: BTreeMap<String, Vec<Gezeigt>> = BTreeMap::new();
        for k in self.kommentare() {
            let (Some(f), Some(name), Some(artikel)) = (k.freigabe, namen.get(&k.konto), heute(&k.artikel)) else {
                continue;
            };
            aus.entry(artikel).or_default().push(Gezeigt { id: k.id, name: name.clone(), text: f.text, zeit: f.zeit, fassung: f.fassung, eigen: betrachter == Some(k.konto.as_str()) });
        }
        aus
    }

    // ---------- Beim Spieler ----------

    /// Die freigegebenen Kommentare zu einem Artikel, wie sie ankamen.
    pub fn gezeigte_kommentare(&self, artikel: &Kennung) -> Vec<Gezeigt> {
        ablage::lies_text(&self.kommentardatei(artikel.als_str())).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// Merkt einen eigenen Kommentar in der Lese-Ecke. Alte Vermerke über
    /// Gelöschtes fallen dabei weg.
    pub fn merke_eigenen_kommentar(&self, nutzer: &str, k: Eigener, jetzt: u64) -> Ergebnis<()> {
        let mut ecke = self.lese_ecke(nutzer)?;
        ecke.kommentare = vereine(&ecke.kommentare, &[k]);
        ecke.kommentare.retain(|k| !k.weg || k.zeit + GELOESCHT_MERKEN > jetzt);
        self.schreibe_lese_ecke(nutzer, &ecke)
    }
}

/// Verschließt eine Sendung für den Ausgang des Spielers.
pub fn versiegle(schluessel: &Schluessel, konto: &Kennung, id: &str, s: &Sendung, zeit: u64) -> String {
    let f = Feedback {
        art: ART.into(),
        text: serde_json::to_string(s).expect("immer schreibbar"),
        version: crate::APP_VERSION.into(),
        zeit,
        ..Feedback::default()
    };
    feedback::versiegle(schluessel, konto, id, &f)
}

/// Die Artikel, die ein Betrachter sieht, als Frage für [`Arbeitsbereich::freigegebene_kommentare`].
pub(crate) fn heute<'a>(verzeichnis: &'a crate::wiki::Verzeichnis, sichtbar: &'a BTreeSet<String>) -> impl Fn(&str) -> Option<String> + 'a {
    move |k| {
        let k = Kennung::parse(k).ok()?;
        let e = verzeichnis.echt(&k).als_str();
        sichtbar.contains(e).then(|| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::{Art, Datenordner};

    const A: &str = "0123456789abcdef0123456789abcdef";

    fn bereich() -> (tempfile::TempDir, Arbeitsbereich) {
        let tmp = tempfile::tempdir().unwrap();
        let b = Datenordner::neu(tmp.path().to_path_buf()).lege_arbeitsbereich_an("Probe", Art::Welt).unwrap();
        (tmp, b)
    }

    fn s(fassung: u32, text: &str) -> Sendung {
        Sendung { bereich: "welt00001".into(), artikel: "hafen0001".into(), id: A.into(), fassung, text: text.into(), weg: false }
    }

    fn sichtbar(b: &Arbeitsbereich, konto: &Kennung) -> Vec<String> {
        let namen = BTreeMap::from([(konto.als_str().to_string(), "Bena".to_string())]);
        b.freigegebene_kommentare(None, &namen, &|k| Some(k.to_string())).into_values().flatten().map(|g| g.text).collect()
    }

    #[test]
    fn nichts_geht_ohne_freigabe_hinaus_und_eine_aenderung_wartet_wieder() {
        let (_t, b) = bereich();
        let konto = Kennung::neu();
        assert!(b.nimm_kommentar_an(&konto, "Bena", 5, &s(1, " Erste ")).unwrap());
        assert!(sichtbar(&b, &konto).is_empty());
        b.entscheide_kommentar(A, 1, Schritt::Gelesen).unwrap();
        assert_eq!(b.kommentare()[0].stand, Stand::Wartet);
        b.entscheide_kommentar(A, 1, Schritt::Freigeben).unwrap();
        assert_eq!(sichtbar(&b, &konto), ["Erste"]);

        // Die neue Fassung wartet, die freigegebene bleibt.
        assert!(b.nimm_kommentar_an(&konto, "Bena", 6, &s(2, "Zweite")).unwrap());
        assert_eq!((b.kommentare()[0].stand, b.kommentare()[0].gelesen), (Stand::Wartet, false));
        assert_eq!(sichtbar(&b, &konto), ["Erste"]);
        // Wer noch die alte vor sich hat, gibt die neue nicht frei.
        assert!(b.entscheide_kommentar(A, 1, Schritt::Freigeben).is_err());
        b.entscheide_kommentar(A, 2, Schritt::Verdecken).unwrap();
        assert_eq!(sichtbar(&b, &konto), ["Erste"]);
        b.entscheide_kommentar(A, 2, Schritt::Freigeben).unwrap();
        assert_eq!(sichtbar(&b, &konto), ["Zweite"]);
        b.entscheide_kommentar(A, 2, Schritt::Zurueckziehen).unwrap();
        assert!(sichtbar(&b, &konto).is_empty());

        // Dieselbe oder eine ältere Fassung noch einmal ändert nichts.
        assert!(!b.nimm_kommentar_an(&konto, "Bena", 9, &s(2, "Zweite")).unwrap());
        assert!(!b.nimm_kommentar_an(&konto, "Bena", 9, &s(1, "Erste")).unwrap());
        assert_eq!(b.kommentare()[0].stand, Stand::Verdeckt);
    }

    #[test]
    fn nur_das_eigene_konto_aendert_und_loescht() {
        let (_t, b) = bereich();
        let (konto, fremd) = (Kennung::neu(), Kennung::neu());
        b.nimm_kommentar_an(&konto, "Bena", 5, &s(1, "Meiner")).unwrap();
        b.nimm_kommentar_an(&fremd, "Cora", 6, &s(9, "Gekapert")).unwrap();
        let weg = Sendung { weg: true, text: String::new(), ..s(9, "") };
        b.nimm_kommentar_an(&fremd, "Cora", 6, &weg).unwrap();
        assert_eq!(b.kommentare()[0].text, "Meiner");
        b.nimm_kommentar_an(&konto, "Bena", 7, &weg).unwrap();
        assert!(b.kommentare().is_empty());
    }

    #[test]
    fn ein_geloeschtes_konto_und_ein_unsichtbarer_artikel_bleiben_daheim() {
        let (_t, b) = bereich();
        let konto = Kennung::neu();
        b.nimm_kommentar_an(&konto, "Bena", 5, &s(1, "Erste")).unwrap();
        b.entscheide_kommentar(A, 1, Schritt::Freigeben).unwrap();
        assert!(b.freigegebene_kommentare(None, &BTreeMap::new(), &|k| Some(k.to_string())).is_empty());
        let namen = BTreeMap::from([(konto.als_str().to_string(), "Bena".to_string())]);
        assert!(b.freigegebene_kommentare(None, &namen, &|_| None).is_empty());
        assert_eq!(b.kommentare().len(), 1, "gelöscht wird nichts");
        let je = b.freigegebene_kommentare(Some(konto.als_str()), &namen, &|k| Some(k.to_string()));
        assert!(je["hafen0001"][0].eigen);
        assert!(!serde_json::to_string(&je).unwrap().contains(konto.als_str()), "die Kennung des Kontos reist nicht mit");
    }

    #[test]
    fn ein_freigegebener_kommentar_wandert_nie_unter_einen_anderen_artikel() {
        let (_t, b) = bereich();
        let konto = Kennung::neu();
        b.nimm_kommentar_an(&konto, "Bena", 5, &s(1, "Erste")).unwrap();
        b.entscheide_kommentar(A, 1, Schritt::Freigeben).unwrap();
        b.nimm_kommentar_an(&konto, "Bena", 6, &Sendung { artikel: "krone0001".into(), ..s(2, "Zweite") }).unwrap();
        let k = &b.kommentare()[0];
        assert_eq!((k.artikel.as_str(), k.text.as_str(), k.stand), ("hafen0001", "Zweite", Stand::Wartet));
        let namen = BTreeMap::from([(konto.als_str().to_string(), "Bena".to_string())]);
        assert_eq!(b.freigegebene_kommentare(None, &namen, &|k| Some(k.to_string())).into_keys().collect::<Vec<_>>(), ["hafen0001"]);
    }

    #[test]
    fn was_ein_zweites_geraet_spaeter_schreibt_geht_nicht_verloren() {
        let (_t, b) = bereich();
        let konto = Kennung::neu();
        b.nimm_kommentar_an(&konto, "Bena", 5, &s(1, "Erste")).unwrap();
        b.nimm_kommentar_an(&konto, "Bena", 8, &s(2, "Am PC geändert")).unwrap();
        // Das zweite Gerät kannte Fassung 2 noch nicht.
        assert!(b.nimm_kommentar_an(&konto, "Bena", 9, &s(2, "Am Laptop geändert")).unwrap());
        let k = b.kommentare().remove(0);
        assert_eq!((k.text.as_str(), k.fassung, k.stand), ("Am Laptop geändert", 3, Stand::Wartet));
        // Älteres und Doppeltes, das erst jetzt eintrifft, ändert nichts.
        assert!(!b.nimm_kommentar_an(&konto, "Bena", 7, &s(2, "Alt")).unwrap());
        assert!(!b.nimm_kommentar_an(&konto, "Bena", 9, &s(2, "Am Laptop geändert")).unwrap());
        assert_eq!(b.kommentare(), [k]);
        // Gelöscht bleibt gelöscht.
        b.nimm_kommentar_an(&konto, "Bena", 10, &Sendung { weg: true, text: String::new(), ..s(4, "") }).unwrap();
        assert!(!b.nimm_kommentar_an(&konto, "Bena", 11, &s(3, "Wieder da")).unwrap());
        assert!(b.kommentare().is_empty());
    }

    #[test]
    fn unsinn_ist_keine_sendung() {
        let f = |text: String| Feedback { art: ART.into(), text, ..Feedback::default() };
        let gut = s(1, "Hallo");
        assert_eq!(sendung(&f(serde_json::to_string(&gut).unwrap())), Some(gut.clone()));
        for kaputt in [
            Sendung { id: "../../konten".into(), ..gut.clone() },
            Sendung { artikel: "../x".into(), ..gut.clone() },
            Sendung { text: "  ".into(), ..gut.clone() },
            Sendung { text: "x".repeat(TEXT_HOECHSTENS + 1), ..gut.clone() },
        ] {
            assert_eq!(sendung(&f(serde_json::to_string(&kaputt).unwrap())), None);
        }
        assert_eq!(sendung(&f("kein json".into())), None);
        assert_eq!(sendung(&Feedback { art: "wunsch".into(), text: serde_json::to_string(&gut).unwrap(), ..Feedback::default() }), None);
    }

    #[test]
    fn zwei_geraete_des_spielers_vereinen_je_kommentar_die_neuere_fassung() {
        let e = |id: &str, fassung, weg| Eigener { id: id.into(), artikel: "hafen0001".into(), text: format!("{id}{fassung}"), fassung, zeit: 1, weg };
        let a = [e("a", 1, false), e("b", 2, false), e("c", 1, true)];
        let b = [e("a", 2, false), e("b", 1, false), e("c", 1, false), e("d", 1, false)];
        let v = vereine(&a, &b);
        assert_eq!(v, vereine(&b, &a));
        assert_eq!(v, [e("a", 2, false), e("b", 2, false), e("c", 1, true), e("d", 1, false)]);
    }
}
