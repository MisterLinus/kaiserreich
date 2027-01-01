//! Freigaben für Hintergründe des Hauptmenüs, Designs und Bogenstile (0.6.27).
//!
//! Sie stehen in derselben Liste wie die Freigaben fürs Profil
//! ([`Spielerwelt::freigaben`]), erkennbar an ihrer Art, und nennen in `name`
//! die Datei, das Design oder den Stil. Was dort nicht steht, ist für alle
//! frei: So bleibt nach dem Update jedem alles. Zu den Spielern reisen sie mit
//! dem Wiki-Paket, das jeder bekommt, nicht mit den Regeln.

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
/// `profilfreigaben.ts`.
const STEUERBAR: [(&str, &[&str]); 2] = [(DESIGN, &["tiefenwald"]), (BOGENSTIL, &["glut", "muschel", "kristall", "wald"])];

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
    w.freigaben.iter().filter(|f| f.art == art && vergleichsform(&f.name) == name).all(|f| f.gilt(konto.unwrap_or_default()))
}

/// Was ein Spieler wählen darf. `None` heißt: alles.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Frei {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bogenstil: Option<Vec<String>>,
}

/// Die Liste für ein Konto. Ist nichts gesperrt, bleibt sie leer.
pub fn frei_fuer(w: &Spielerwelt, konto: Option<&str>) -> Frei {
    let liste = |art: &str| {
        let alle = STEUERBAR.iter().find(|(a, _)| *a == art).map_or(&[][..], |(_, l)| l);
        let frei: Vec<String> = alle.iter().filter(|n| ist_frei(w, art, n, konto)).map(|n| n.to_string()).collect();
        (frei.len() < alle.len()).then_some(frei)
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

    /// Was beim Spieler ankam. Ohne Datei ist alles frei, wie vor 0.6.27.
    pub fn aussehen_frei(&self) -> Frei {
        ablage::lies_text(&self.menue_ordner().join(DATEI)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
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
    (frei != Frei::default()).then(|| (format!("{MENUE_ORDNER}/{DATEI}"), toml::to_string(&frei).expect("immer schreibbar").into_bytes()))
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
        assert_eq!(frei_fuer(&w, Some("anna")), Frei::default());
        assert!(paketdatei(&w, Some("anna")).is_none(), "nach dem Update reist nichts Neues");
        w.freigaben = vec![mit(DESIGN, "tiefenwald", false, &["anna"]), mit(BOGENSTIL, "glut", false, &[]), mit(BOGENSTIL, "wald", true, &[])];
        assert_eq!(frei_fuer(&w, Some("anna")), Frei { design: None, bogenstil: Some(vec!["muschel".into(), "kristall".into(), "wald".into()]) });
        assert_eq!(frei_fuer(&w, Some("bert")).design, Some(vec![]));
        let (ort, bytes) = paketdatei(&w, Some("bert")).unwrap();
        assert_eq!(ort, "hauptmenue/freigaben.toml");
        let text = String::from_utf8(bytes).unwrap();
        assert!(!text.contains("glut") && !text.contains("tiefenwald"), "{text}");
        assert_eq!(toml::from_str::<Frei>(&text).unwrap(), frei_fuer(&w, Some("bert")));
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
