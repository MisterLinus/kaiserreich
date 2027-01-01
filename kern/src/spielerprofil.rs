//! Siegel und Spielertyp im Profil (0.6.26).
//!
//! Das Siegel ist eines von zwölf Zeichen in einer von acht Wachsfarben. Zwei
//! Spieler können ohne Verbindung dasselbe wählen. Dann behält es, wer es
//! zuerst hatte, und der andere erfährt davon und wählt neu.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bogen::{Bogen, leer};
use crate::kampagne;
use crate::regelwerk::Regelwerk;
use crate::spielerwelt::{Akte, GEFALLEN, PROFIL, Weltsicht};

/// Dieselben Listen wie in `siegel.ts`.
const ZEICHEN: [&str; 12] = ["wolf", "rabe", "hirsch", "drache", "eule", "schlange", "schwert", "kelch", "mond", "sonne", "flamme", "eiche"];
const WACHS: [&str; 8] = ["rot", "orange", "gold", "gruen", "tuerkis", "blau", "violett", "grau"];

/// Ob die App dieses Siegel kennt.
pub fn ist_siegel(wert: &str) -> bool {
    wert.split_once(':').is_some_and(|(z, f)| ZEICHEN.contains(&z) && WACHS.contains(&f))
}

/// Was am Profilbogen steht, wenn es ein Siegel ist.
pub(crate) fn gewaehlt(b: &Bogen) -> Option<&str> {
    b.profil.iter().find(|p| p.id == "siegel").map(|p| p.wert.as_str()).filter(|w| ist_siegel(w))
}

/// Was ein Spieler am liebsten spielt. Was niemand weiß, bleibt leer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spielertyp {
    /// Bei Gleichstand alle, die vorn liegen.
    #[serde(skip_serializing_if = "leer")]
    pub voelker: Vec<String>,
    #[serde(skip_serializing_if = "leer")]
    pub klassen: Vec<String>,
    #[serde(skip_serializing_if = "leer")]
    pub level: u32,
    #[serde(skip_serializing_if = "leer")]
    pub tode: u32,
}

/// Was am häufigsten vorkommt, bei Gleichstand alle nach dem Alphabet.
fn haeufigste(alle: impl Iterator<Item = String>) -> Vec<String> {
    let mut zahl: BTreeMap<String, usize> = BTreeMap::new();
    alle.map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).for_each(|x| *zahl.entry(x).or_default() += 1);
    let hoechste = zahl.values().copied().max().unwrap_or(0);
    zahl.into_iter().filter(|(_, n)| *n == hoechste).map(|(x, _)| x).collect()
}

/// `zeigt` nennt die Völker, die der Betrachter an lebenden Charakteren
/// ohnehin sieht, `None` bei Besitzer und Spielleitung.
pub(crate) fn typ(boegen: &[&Bogen], akten: &[&Akte], r: &Regelwerk, zeigt: Option<&[&str]>) -> Option<Spielertyp> {
    let boegen: Vec<&&Bogen> = boegen.iter().filter(|b| b.art == "charakter").collect();
    // Gibt es zu einer Akte einen Bogen, zählt der Bogen.
    let ohne: Vec<&&Akte> = akten.iter().filter(|a| !boegen.iter().any(|b| b.id.als_str() == a.bogen)).collect();
    if boegen.is_empty() && ohne.is_empty() {
        return None;
    }
    let personen: Vec<kampagne::Person> = boegen.iter().map(|b| kampagne::person(b, r)).collect();
    let klasse = |b: &Bogen| {
        let wahl = |art: &str| b.wahl.iter().find(|w| w.art == art && !w.entfallen).and_then(|w| r.eintrag(&w.vorlage));
        let eine = wahl("klasse").or_else(|| wahl("unterklasse").and_then(|u| u.bezug.iter().filter_map(|k| r.eintrag(k)).find(|k| k.liste == "klasse")));
        eine.filter(|e| !e.verdeckt).map_or(String::new(), |e| e.name.clone())
    };
    let gefallen = |b: &Bogen| b.zustand == GEFALLEN || akten.iter().any(|a| a.stand == GEFALLEN && a.bogen == b.id.als_str());
    let mut voelker = haeufigste(personen.iter().map(|p| p.volk.clone()).chain(ohne.iter().map(|a| a.volk.clone())));
    if let Some(zeigt) = zeigt {
        // Anderen nennt die Karte nur ein Volk, das jeder wählen kann, oder eines,
        // das sie ohnehin sehen. Was nur in einer Akte steht, kennt vielleicht niemand.
        // Liegt es vorn, fehlt die Zeile: Das zweite wäre falsch.
        let fremd = |v: &String| !r.liste("volk").any(|e| e.name.trim().to_lowercase() == v.to_lowercase() && e.ist_offen()) && !zeigt.contains(&v.as_str());
        if voelker.iter().any(fremd) {
            voelker.clear();
        }
    }
    Some(Spielertyp {
        voelker,
        klassen: haeufigste(boegen.iter().map(|b| klasse(b))),
        level: personen.iter().map(|p| p.level).max().unwrap_or(0),
        tode: (boegen.iter().filter(|b| gefallen(b)).count() + ohne.iter().filter(|a| a.stand == GEFALLEN).count()) as u32,
    })
}

/// Trägt die Siegel ein. Jedes gehört dem, der es zuerst gewählt hat.
pub(crate) fn trage_siegel_ein(w: &mut Weltsicht, boegen: &[Bogen], leitung: bool) {
    let seit = |b: &Bogen| b.buch.iter().filter(|(ort, _)| ort.starts_with("profil/=siegel")).map(|(_, v)| v.am).max().unwrap_or(i64::MAX);
    let mut alle: Vec<(i64, &str, &str)> = boegen.iter().filter(|b| b.art == PROFIL && w.spieler.iter().any(|s| s.konto == b.besitzer)).filter_map(|b| Some((seit(b), b.besitzer.as_str(), gewaehlt(b)?))).collect();
    alle.sort_unstable();
    let mut wem: BTreeMap<&str, &str> = BTreeMap::new();
    for (_, konto, wert) in &alle {
        wem.entry(wert).or_insert(konto);
    }
    for s in &mut w.spieler {
        let wahl = alle.iter().find(|(_, k, _)| *k == s.konto).map(|(.., wert)| *wert);
        let seins = wahl.is_some_and(|x| wem[x] == s.konto);
        let aus = s.profil.bloecke.iter().any(|b| b == "-siegel");
        if s.mein {
            s.profil.siegelstreit = wahl.is_some() && !seins;
            s.siegelvergeben = wem.iter().filter(|(_, k)| **k != s.konto).map(|(x, _)| x.to_string()).collect();
        }
        s.profil.siegel = wahl.filter(|_| s.mein || seins && (leitung || !aus)).unwrap_or_default().into();
    }
}
