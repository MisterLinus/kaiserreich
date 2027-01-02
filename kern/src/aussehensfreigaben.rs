//! Freigaben für Hintergründe des Hauptmenüs, Designs und Bogenstile (0.6.27).
//!
//! Sie stehen in derselben Liste wie die Freigaben fürs Profil
//! ([`Spielerwelt::freigaben`]), erkennbar an ihrer Art, und nennen in `name`
//! die Datei, das Design oder den Stil. Was dort nicht steht, ist für alle
//! frei: So bleibt nach dem Update jedem alles. Ausgenommen sind die Designs
//! aus [`GESPERRT`], die erst die Spielleitung freigibt (0.6.29). Zu den
//! Spielern reisen sie mit dem Wiki-Paket, das jeder bekommt, nicht mit den
//! Regeln.

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::dateiname::vergleichsform;
use crate::datenordner::Datenordner;
use crate::fehler::Ergebnis;
use crate::hauptmenue::MENUE_ORDNER;
use crate::spielerwelt::{Freigabe, Spielerwelt, Weltordner};

pub const MENUE: &str = "menue";
pub const DESIGN: &str = "design";
pub const BOGENSTIL: &str = "bogenstil";

/// Was sich einzeln freigeben lässt. Alles andere ist immer für jeden da,
/// damit nie jemand ohne Design oder Stil dasteht. Dieselbe Liste steht in
/// `aussehen.ts` und `bogenstil.ts`. Rabenschwarz (0.6.29) fehlt mit Absicht:
/// Was hier nicht steht, kann ein Spieler weder wählen noch behalten.
const STEUERBAR: [(&str, &[&str]); 2] = [
    (DESIGN, &["tiefenwald", "sternenregen", "valcon", "mylrie", "obsidian", "akte", "purpursee", "bibliothek", "flammen"]),
    (BOGENSTIL, &["glut", "muschel", "kristall", "wald", "stern", "purpursee", "bibliothek", "flammen"]),
];
/// Ohne Eintrag nur für die Spielleitung, als Design wie als Bogenstil (0.6.29).
const GESPERRT: [&str; 3] = ["purpursee", "bibliothek", "flammen"];

/// Was ohne jeden Eintrag gilt.
fn ab_werk(art: &str, name: &str) -> bool {
    art == MENUE || !GESPERRT.contains(&name)
}
fn steuerbar(art: &str) -> &'static [&'static str] {
    STEUERBAR.iter().find(|(a, _)| *a == art).map_or(&[], |(_, l)| l)
}

const DATEI: &str = "freigaben.toml";

/// Auf jedem Gerät dieselbe Kennung, damit zwei PCs der Spielleitung denselben
/// Eintrag ändern. Dieselbe Regel steht in `profilfreigaben.ts`.
pub fn kennung(art: &str, name: &str) -> String {
    let mut aus = format!("{art}-");
    for c in vergleichsform(name).chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() { aus.push(c) } else { aus.push_str(&format!("_{:x}_", c as u32)) }
    }
    aus
}

/// Ob ein Konto etwas benutzen darf. Ohne Konto zählt nur „für alle“.
pub fn ist_frei(w: &Spielerwelt, art: &str, name: &str, konto: Option<&str>) -> bool {
    let name = vergleichsform(name);
    let mut da = w.freigaben.iter().filter(|f| f.art == art && vergleichsform(&f.name) == name).peekable();
    if da.peek().is_none() { ab_werk(art, &name) } else { da.all(|f| f.gilt(konto.unwrap_or_default())) }
}

/// Was ein Spieler wählen darf. `None` heißt: alles, auch was nur der
/// Spielleitung gehört. Ein Paket von vor 0.6.29 meint damit „ab Werk“.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Frei {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bogenstil: Option<Vec<String>>,
}

/// Die Liste für ein Konto. Sie nennt seit 0.6.29 immer alles, was frei ist.
pub fn frei_fuer(w: &Spielerwelt, konto: Option<&str>) -> Frei {
    let liste = |art: &str| {
        Some(steuerbar(art).iter().filter(|n| ist_frei(w, art, n, konto)).map(|n| n.to_string()).collect())
    };
    Frei { design: liste(DESIGN), bogenstil: liste(BOGENSTIL) }
}

impl Datenordner {
    /// Die Spielerwelt fürs Wiki-Paket. Lässt sie sich nicht lesen, gibt es kein
    /// Paket: Sonst reiste, was für jemanden gesperrt ist.
    pub(crate) fn welt_fuers_paket(&self) -> Ergebnis<Spielerwelt> {
        match Weltordner::neu(self) {
            Ok(o) => o.lies(),
            // Ein Arbeitsbereich trägt ihren Namen. Dann gibt es sie nicht.
            Err(_) => Ok(Spielerwelt::default()),
        }
    }

    /// Was beim Spieler ankam. Ohne Datei gilt, was ab Werk frei ist.
    pub fn aussehen_frei(&self) -> Frei {
        let da: Frei = ablage::lies_text(&self.menue_ordner().join(DATEI)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default();
        let werk = frei_fuer(&Spielerwelt::default(), None);
        Frei { design: da.design.or(werk.design), bogenstil: da.bogenstil.or(werk.bogenstil) }
    }
}

/// Ob sich zwischen zwei Ständen an diesen Arten etwas geändert hat.
pub fn anders(alt: &Spielerwelt, neu: &Spielerwelt, arten: &[&str]) -> bool {
    let liste = |w: &Spielerwelt| w.freigaben.iter().filter(|f| arten.contains(&f.art.as_str())).cloned().collect::<Vec<_>>();
    liste(alt) != liste(neu)
}

/// Die Datei, die zu einem Spieler reist, mit ihrem Platz im Paket.
pub(crate) fn paketdatei(w: &Spielerwelt, konto: Option<&str>) -> Option<(String, Vec<u8>)> {
    let frei = frei_fuer(w, konto);
    // Solange nichts eingestellt ist, reist nichts: Das weiß jede App selbst.
    (frei != frei_fuer(&Spielerwelt::default(), None)).then(|| (format!("{MENUE_ORDNER}/{DATEI}"), toml::to_string(&frei).expect("immer schreibbar").into_bytes()))
}

/// Sperrt einen Hintergrund, der gleich dazukommt, zunächst für alle.
pub fn sperre_neuen(w: &Spielerwelt, datei: &str) -> Spielerwelt {
    let mut neu = w.clone();
    let id = kennung(MENUE, datei);
    neu.freigaben.retain(|f| f.id != id);
    neu.freigaben.push(Freigabe { id, art: MENUE.into(), name: datei.into(), ..Default::default() });
    neu
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spielerwelt::Verweis;

    fn mit(art: &str, name: &str, alle: bool, fuer: &[&str]) -> Freigabe {
        Freigabe { id: kennung(art, name), art: art.into(), name: name.into(), alle, fuer: fuer.iter().map(|k| Verweis { id: k.to_string(), ..Default::default() }).collect(), ..Default::default() }
    }

    #[test]
    fn ohne_eintrag_ist_alles_frei_und_gesperrtes_fehlt_in_der_liste() {
        let mut w = Spielerwelt::default();
        let werk = frei_fuer(&w, Some("anna"));
        assert_eq!(werk.design, Some(["tiefenwald", "sternenregen", "valcon", "mylrie", "obsidian", "akte"].map(String::from).to_vec()), "die drei besonderen gehören zuerst nur der Spielleitung");
        assert_eq!(werk.bogenstil, Some(["glut", "muschel", "kristall", "wald", "stern"].map(String::from).to_vec()));
        assert!(paketdatei(&w, Some("anna")).is_none(), "nach dem Update reist nichts Neues");
        w.freigaben = vec![mit(DESIGN, "tiefenwald", false, &["anna"]), mit(BOGENSTIL, "glut", false, &[]), mit(BOGENSTIL, "wald", true, &[])];
        assert_eq!(frei_fuer(&w, Some("anna")), Frei { design: werk.design, bogenstil: Some(vec!["muschel".into(), "kristall".into(), "wald".into(), "stern".into()]) });
        assert_eq!(frei_fuer(&w, Some("bert")).design.unwrap()[0], "sternenregen");
        let (ort, bytes) = paketdatei(&w, Some("bert")).unwrap();
        assert_eq!(ort, "hauptmenue/freigaben.toml");
        let text = String::from_utf8(bytes).unwrap();
        assert!(!text.contains("glut") && !text.contains("tiefenwald"), "{text}");
        assert_eq!(toml::from_str::<Frei>(&text).unwrap(), frei_fuer(&w, Some("bert")));
    }

    /// 0.6.29: Einzeln freigegeben kommt ein besonderes Design dazu, Rabenschwarz nie.
    #[test]
    fn die_besonderen_gibt_erst_die_spielleitung_frei() {
        let w = Spielerwelt { freigaben: vec![mit(DESIGN, "flammen", false, &["anna"]), mit(BOGENSTIL, "purpursee", true, &[]), mit(DESIGN, "raben", true, &[])], ..Default::default() };
        let hat = |konto: &str, name: &str| frei_fuer(&w, Some(konto)).design.unwrap().iter().any(|d| d == name);
        assert!(hat("anna", "flammen") && !hat("bert", "flammen") && !hat("anna", "purpursee"));
        assert!(!hat("anna", "raben"), "auch mit Eintrag nicht");
        assert!(frei_fuer(&w, None).bogenstil.unwrap().contains(&"purpursee".to_string()));
    }

    #[test]
    fn ein_neuer_hintergrund_ist_fuer_niemanden_frei_ein_alter_fuer_alle() {
        let w = sperre_neuen(&Spielerwelt::default(), "Sturm über Ähre.mp4");
        assert!(!ist_frei(&w, MENUE, "sturm über ähre.MP4", Some("anna")));
        assert!(ist_frei(&w, MENUE, "Alt.png", Some("anna")) && ist_frei(&w, MENUE, "Alt.png", None));
        // Dieselben Kennungen bildet die Oberfläche, siehe `profilfreigaben.test.ts`.
        assert_eq!(kennung(MENUE, "Sturm über Ähre.mp4"), "menue-sturm_20__fc_ber_20__e4_hre_2e_mp4");
        assert_eq!(sperre_neuen(&w, "Sturm über Ähre.mp4").freigaben.len(), 1);
    }
}
