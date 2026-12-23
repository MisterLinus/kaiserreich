//! Bildangaben: angenommene Beschreibungen und Schlagworte zu Bildern (0.5.0,
//! ab Schritt 6), eine Datei je Arbeitsbereich.
//!
//! Sie sind nur für die Spielleitung. Was zu einem Bild in einem geheimen
//! Artikel steht, verriete sonst den Artikel. Deshalb liegen sie in
//! `ki-verwaltung/` und nie bei den Bildern: Spielerpaket, Spielerarchiv und
//! Cloud lesen dort nicht ([`super::ordner`]).

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Kifehler, abgewiesen};
use super::akte::FORMAT;
use super::ordner::{self, Kiordner};
use super::profile::ergaenze;
use crate::ablage;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::wiki::Wiki;
use crate::wiki::listen::ist_liste;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bildangaben {
    pub format: u32,
    /// Nach dem Pfad ab dem Medienordner.
    pub bilder: BTreeMap<String, Bildangabe>,
    #[serde(flatten)]
    pub weitere: Map<String, Value>,
}

impl Default for Bildangaben {
    fn default() -> Self {
        Self { format: FORMAT, bilder: BTreeMap::new(), weitere: Map::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bildangabe {
    /// Der Bilddatei, wie sie beim Annehmen war. Passt er nicht mehr, wurde sie
    /// ausgetauscht.
    pub pruefwert: String,
    pub beschreibung: String,
    pub schlagworte: Vec<String>,
    pub artikel: Vec<Kennung>,
    pub modell: Option<String>,
    pub akte: Option<Kennung>,
    pub geaendert: Timestamp,
    /// Entfernte bleiben stehen, sonst brächte sie das andere Gerät zurück.
    #[serde(default)]
    pub entfernt: bool,
    #[serde(flatten)]
    pub weitere: Map<String, Value>,
}

/// Lesen, Ändern und Schreiben gehören zusammen: Zwei Fenster und der
/// Geräteabgleich ändern dieselbe Datei.
static PFLEGE: Mutex<()> = Mutex::new(());

fn pflege() -> MutexGuard<'static, ()> {
    PFLEGE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Fehlt die Datei, ist sie leer. Ist sie beschädigt, sagt der Fehler, was zu
/// tun ist, und nennt keinen Pfad.
pub fn lies(ordner: &Kiordner, bereich: &Kennung) -> Ergebnis<Bildangaben> {
    let datei = ordner.bildangaben(bereich);
    if !datei.exists() {
        return Ok(Bildangaben::default());
    }
    ordner::lies(&datei).map_err(|f| match f {
        Fehler::EinstellungUnlesbar { .. } => Kifehler::BildangabenBeschaedigt.into(),
        f => f,
    })
}

/// Ob es die Datei gibt und ihr Inhalt beschädigt ist. Klemmt nur die Platte,
/// fehlt der Schlüssel oder ist sie aus einer neueren App, gilt sie als heil.
pub fn ist_beschaedigt(ordner: &Kiordner, bereich: &Kennung) -> bool {
    matches!(ordner::lies::<Bildangaben>(&ordner.bildangaben(bereich)), Err(Fehler::EinstellungUnlesbar { .. }))
}

/// Hebt die beschädigte Datei daneben auf und beginnt eine leere. Gelöscht wird
/// nichts, und es bleibt eine Datei da: Sonst löschte der Geräteabgleich auch
/// die heile auf dem anderen Gerät, statt beide zu vereinen.
pub fn lege_beiseite(ordner: &Kiordner, bereich: &Kennung) -> Ergebnis<()> {
    let _sperre = pflege();
    if !ist_beschaedigt(ordner, bereich) {
        return Err(abgewiesen("Die Datei mit den Bildangaben ist nicht beschädigt."));
    }
    let datei = ordner.bildangaben(bereich);
    let roh = ablage::lies_bytes(&datei)?;
    ordner.schreibe_bytes(&datei.with_file_name(format!("bildangaben-beschaedigt-{}.txt", Kennung::neu())), &roh)?;
    ordner.schreibe(&datei, &Bildangaben::default())
}

/// Damit eine Änderung beim Abgleich gewinnt, auch wenn die Uhr zurückgestellt
/// wurde.
fn spaeter_als(wann: Timestamp, bisher: Option<&Bildangabe>) -> Timestamp {
    bisher.map_or(wann, |b| wann.max(b.geaendert.checked_add(SignedDuration::from_millis(1)).unwrap_or(b.geaendert)))
}

/// Legt die Angabe ab. Eine frühere zu diesem Bild gilt danach nicht mehr, nur
/// was die App darin nicht kennt, bleibt.
pub fn uebernimm(ordner: &Kiordner, bereich: &Kennung, pfad: &str, mut angabe: Bildangabe) -> Ergebnis<()> {
    let _sperre = pflege();
    let mut alle = lies(ordner, bereich)?;
    let bisher = alle.bilder.get(pfad);
    angabe.geaendert = spaeter_als(angabe.geaendert, bisher);
    ergaenze(&mut angabe.weitere, bisher.map(|b| b.weitere.clone()).unwrap_or_default());
    alle.bilder.insert(pfad.into(), angabe);
    ordner.schreibe(&ordner.bildangaben(bereich), &alle)
}

/// Setzt `entfernt` und leert den Inhalt. Gibt es keine Angabe, geschieht nichts.
pub fn entferne(ordner: &Kiordner, bereich: &Kennung, pfad: &str) -> Ergebnis<()> {
    let _sperre = pflege();
    let mut alle = lies(ordner, bereich)?;
    let Some(da) = alle.bilder.get_mut(pfad).filter(|a| !a.entfernt) else { return Ok(()) };
    da.geaendert = spaeter_als(Timestamp::now(), Some(da));
    da.entfernt = true;
    (da.beschreibung, da.schlagworte, da.artikel) = Default::default();
    ordner.schreibe(&ordner.bildangaben(bereich), &alle)
}

/// Nur, wenn `nach` keine Angabe hat. Die von `von` bleibt stehen.
pub fn uebertrage(ordner: &Kiordner, bereich: &Kennung, von: &str, nach: &str) -> Ergebnis<()> {
    let _sperre = pflege();
    let mut alle = lies(ordner, bereich)?;
    let bisher = alle.bilder.get(nach);
    let Some(mut angabe) = alle.bilder.get(von).filter(|a| !a.entfernt && bisher.is_none_or(|b| b.entfernt)).cloned() else { return Ok(()) };
    // Behält sonst ihre Zeit: Beschrieb das andere Gerät `nach` später selbst, gilt das.
    angabe.geaendert = spaeter_als(angabe.geaendert, bisher);
    ergaenze(&mut angabe.weitere, bisher.map(|b| b.weitere.clone()).unwrap_or_default());
    alle.bilder.insert(nach.into(), angabe);
    ordner.schreibe(&ordner.bildangaben(bereich), &alle)
}

/// Ob dieser Pfad ab dem Datenordner die Bildangaben eines Arbeitsbereichs sind.
pub(crate) fn ist_bildangaben(rel: &str) -> bool {
    matches!(rel.split('/').collect::<Vec<_>>()[..], [ordner::ORDNER, "bereiche", _, "bildangaben.json"])
}

/// Vereint die Datei mit der eines anderen Geräts: Je Bild gilt das neuere
/// `geaendert`. Beide Geräte kommen dabei zum selben Ergebnis. `false`, wenn
/// sich eine der beiden nicht lesen lässt.
pub(crate) fn vereine_datei(ordner: &Kiordner, pfad: &Path, fremd: &[u8]) -> Ergebnis<bool> {
    let _sperre = pflege();
    let dort = match serde_json::from_slice::<Bildangaben>(fremd) {
        Ok(d) if d.format <= FORMAT => d,
        _ => return Ok(false),
    };
    let hier: Bildangaben = match ordner::lies(pfad) {
        Ok(h) => h,
        Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
        Err(_) => return Ok(false),
    };
    let text = |a: &Bildangabe| serde_json::to_string(a).expect("immer schreibbar");
    let mut neu = hier.clone();
    for (bild, a) in dort.bilder {
        // Bei gleicher Zeit entscheidet der Text, damit beide dieselbe nehmen.
        let gilt = neu.bilder.get(&bild).is_none_or(|b| (a.geaendert, text(&a)) > (b.geaendert, text(b)));
        if gilt {
            neu.bilder.insert(bild, a);
        }
    }
    for (name, wert) in dort.weitere {
        if neu.weitere.get(&name).is_none_or(|w| wert.to_string().cmp(&w.to_string()).is_gt()) {
            neu.weitere.insert(name, wert);
        }
    }
    // Verglichen wird, was in der Datei steht, samt der Reihenfolge: Sonst
    // schickten zwei Geräte sie einander immer wieder zu.
    neu.weitere.sort_keys();
    let datei = |b: &Bildangaben| serde_json::to_string(b).expect("immer schreibbar");
    if datei(&neu) != datei(&hier) {
        ordner.schreibe(pfad, &neu)?;
    }
    Ok(true)
}

/// Die Bilder, die ein Artikel zeigt, so geschrieben wie darin: Hauptbild,
/// Kopfbild und die im Text. Eingebettete Listen zeigen Bilder anderer Artikel
/// und zählen nicht.
pub fn bilder_im_artikel(wiki: &Wiki, kennung: &Kennung) -> Ergebnis<Vec<String>> {
    const MARKE: &str = "data-medien=\"";
    let artikel = wiki.verzeichnis.lies(kennung)?;
    let mut aus: Vec<String> = [&artikel.kopf.bild, &artikel.kopf.kopfbild].into_iter().flatten().map(|b| b.trim().to_string()).collect();
    let texte: Vec<String> = artikel.absaetze.iter().filter(|a| !ist_liste(&a.text)).map(|a| a.text.clone()).collect();
    for html in wiki.vorschau(&texte) {
        for stueck in html.split(MARKE).skip(1) {
            let roh = stueck.split('"').next().unwrap_or_default();
            aus.push(roh.replace("&quot;", "\"").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"));
        }
    }
    let mut gesehen = HashSet::new();
    aus.retain(|b| !b.is_empty() && gesehen.insert(b.clone()));
    Ok(aus)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::plan::tests::{k, mit_welt};
    use super::*;
    use crate::datenordner::Datenordner;
    use crate::wiki::tests::artikel;

    #[test]
    fn bildangaben_heben_unbekanntes_auf() {
        let datei = json!({
            "format": 1, "von_morgen": 7,
            "bilder": { "karten/muehle.png": {
                "pruefwert": "00000000000000aa", "beschreibung": "Eine Mühle am Bach.", "schlagworte": ["Mühle"], "artikel": ["muehle0001"],
                "modell": "claude-sonnet-5-6", "akte": "aktea00000001", "geaendert": "2026-12-23T18:00:00Z", "entfernt": false,
                "geprueft_von": "Linus"
            } }
        });
        let da: Bildangaben = serde_json::from_value(datei.clone()).unwrap();
        assert!(!da.bilder["karten/muehle.png"].entfernt);
        assert_eq!(json!(da), datei);
        assert_eq!(json!(Bildangaben::default()), json!({ "format": 1, "bilder": {} }));

        // Auch wenn sich dieses oder ein anderes Bild ändert, es umzieht oder ein Gerät dazukommt.
        let (_tmp, ordner, b) = aufbau();
        ordner.schreibe(&ordner.bildangaben(&b), &da).unwrap();
        uebernimm(&ordner, &b, "anderes.png", angabe("x", FRUEH)).unwrap();
        uebernimm(&ordner, &b, BILD, angabe("neu", FRUEH)).unwrap();
        uebertrage(&ordner, &b, BILD, "kopie.png").unwrap();
        entferne(&ordner, &b, BILD).unwrap();
        assert!(vereine_datei(&ordner, &ordner.bildangaben(&b), &serde_json::to_vec(&json!({ "format": 1, "bilder": { "dort.png": datei["bilder"][BILD] } })).unwrap()).unwrap());
        let da = lies(&ordner, &b).unwrap();
        for bild in [BILD, "kopie.png", "dort.png"] {
            assert_eq!(da.bilder[bild].weitere, *json!({ "geprueft_von": "Linus" }).as_object().unwrap(), "{bild}");
        }
        assert!(da.bilder["anderes.png"].weitere.is_empty() && da.weitere.contains_key("von_morgen"));
    }

    #[test]
    fn beschaedigte_datei_laesst_sich_beiseitelegen() {
        let (_tmp, ordner, b) = aufbau();
        let pfad = ordner.bildangaben(&b);
        assert!(lege_beiseite(&ordner, &b).is_err(), "es gibt noch keine");
        uebernimm(&ordner, &b, BILD, angabe("da", FRUEH)).unwrap();
        assert!(!ist_beschaedigt(&ordner, &b) && lege_beiseite(&ordner, &b).is_err(), "eine heile bleibt");
        std::fs::write(&pfad, br#"{"format":2,"bilder":{}}"#).unwrap();
        assert!(!ist_beschaedigt(&ordner, &b) && lege_beiseite(&ordner, &b).is_err(), "eine neuere auch");

        std::fs::write(&pfad, "{ halb").unwrap();
        for grund in [lies(&ordner, &b).unwrap_err(), uebernimm(&ordner, &b, BILD, angabe("x", FRUEH)).unwrap_err(), uebertrage(&ordner, &b, BILD, "y.png").unwrap_err()] {
            assert!(grund.to_string().contains("beiseitelegen") && !grund.to_string().contains("bereich000001"), "{grund}");
        }
        assert!(ist_beschaedigt(&ordner, &b));
        lege_beiseite(&ordner, &b).unwrap();
        assert_eq!(lies(&ordner, &b).unwrap(), Bildangaben::default());
        let daneben: Vec<_> = std::fs::read_dir(pfad.parent().unwrap()).unwrap().flatten().map(|e| e.path()).filter(|p| *p != pfad).collect();
        assert_eq!(daneben.iter().map(|p| std::fs::read(p).unwrap()).collect::<Vec<_>>(), [b"{ halb"]);
        // Die heile Datei des anderen Geräts bringt ihre Angaben zurück.
        let dort = Bildangaben { bilder: [(BILD.to_string(), angabe("dort", FRUEH))].into(), ..Default::default() };
        assert!(vereine_datei(&ordner, &pfad, &serde_json::to_vec(&dort).unwrap()).unwrap());
        assert_eq!(lies(&ordner, &b).unwrap().bilder[BILD].beschreibung, "dort");
    }

    const BILD: &str = "karten/muehle.png";

    fn aufbau() -> (tempfile::TempDir, Kiordner, Kennung) {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&Datenordner::neu(tmp.path())).unwrap();
        (tmp, ordner, Kennung::parse("bereich000001").unwrap())
    }

    fn angabe(beschreibung: &str, geaendert: &str) -> Bildangabe {
        Bildangabe {
            pruefwert: "00000000000000aa".into(),
            beschreibung: beschreibung.into(),
            schlagworte: vec!["Mühle".into()],
            artikel: Vec::new(),
            modell: None,
            akte: None,
            geaendert: geaendert.parse().unwrap(),
            entfernt: false,
            weitere: Map::new(),
        }
    }

    const FRUEH: &str = "2026-12-23T08:00:00Z";
    const SPAET: &str = "2026-12-23T09:00:00Z";
    /// Eine Uhr, die falsch ging.
    const MORGEN: &str = "2099-01-01T00:00:00Z";

    #[test]
    fn uebernehmen_und_entfernen_gelten_immer_als_neuer() {
        let (_tmp, ordner, b) = aufbau();
        assert_eq!(lies(&ordner, &b).unwrap(), Bildangaben::default());
        entferne(&ordner, &b, BILD).unwrap();
        uebertrage(&ordner, &b, BILD, "x.png").unwrap();
        assert!(!ordner.bildangaben(&b).exists(), "ohne Angaben entsteht keine Datei");

        uebernimm(&ordner, &b, BILD, angabe("alt", MORGEN)).unwrap();
        uebernimm(&ordner, &b, BILD, angabe("neu", FRUEH)).unwrap();
        let da = lies(&ordner, &b).unwrap().bilder[BILD].clone();
        assert!(da.beschreibung == "neu" && da.geaendert > MORGEN.parse().unwrap());
        entferne(&ordner, &b, BILD).unwrap();
        let weg = lies(&ordner, &b).unwrap().bilder[BILD].clone();
        assert!(weg.entfernt && weg.geaendert > da.geaendert && weg.beschreibung.is_empty() && weg.schlagworte.is_empty());
        entferne(&ordner, &b, BILD).unwrap();
        assert_eq!(lies(&ordner, &b).unwrap().bilder[BILD], weg, "zweimal entfernen ändert nichts");
    }

    #[test]
    fn uebertragen_ueberschreibt_keine_angabe() {
        let (_tmp, ordner, b) = aufbau();
        uebernimm(&ordner, &b, "a.png", angabe("A", FRUEH)).unwrap();
        uebernimm(&ordner, &b, "b.png", angabe("B", FRUEH)).unwrap();
        uebertrage(&ordner, &b, "a.png", "b.png").unwrap();
        uebertrage(&ordner, &b, "a.png", "c.png").unwrap();
        let da = lies(&ordner, &b).unwrap().bilder;
        assert_eq!((&da["a.png"], da["b.png"].beschreibung.as_str(), &da["c.png"]), (&angabe("A", FRUEH), "B", &angabe("A", FRUEH)));
        // Eine entfernte ist keine Angabe, aber die übertragene muss beim Abgleich gewinnen.
        entferne(&ordner, &b, "b.png").unwrap();
        let weg = lies(&ordner, &b).unwrap().bilder["b.png"].geaendert;
        uebertrage(&ordner, &b, "a.png", "b.png").unwrap();
        let da = lies(&ordner, &b).unwrap().bilder;
        assert!(da["b.png"].beschreibung == "A" && !da["b.png"].entfernt && da["b.png"].geaendert > weg);
        // Und eine entfernte zieht nicht um.
        entferne(&ordner, &b, "c.png").unwrap();
        uebertrage(&ordner, &b, "c.png", "d.png").unwrap();
        assert!(!lies(&ordner, &b).unwrap().bilder.contains_key("d.png"));
    }

    #[test]
    fn zwei_geraete_werden_vereint() {
        let datei = |bilder: &[(&str, Bildangabe)], weitere: Value| Bildangaben {
            bilder: bilder.iter().map(|(p, a)| (p.to_string(), a.clone())).collect(),
            weitere: weitere.as_object().unwrap().clone(),
            ..Default::default()
        };
        let weg = Bildangabe { entfernt: true, ..angabe("", SPAET) };
        let eins = datei(&[("nur1.png", angabe("eins", FRUEH)), ("beide.png", angabe("alt", FRUEH)), ("weg.png", weg.clone()), ("gleich.png", angabe("x", FRUEH))], json!({ "von_morgen": 1 }));
        let zwei = datei(&[("nur2.png", angabe("zwei", FRUEH)), ("beide.png", angabe("neu", SPAET)), ("weg.png", angabe("noch da", FRUEH)), ("gleich.png", angabe("y", FRUEH))], json!({ "auch_neu": 2 }));
        let vereine = |hier: &Bildangaben, dort: &Bildangaben| {
            let (_tmp, ordner, b) = aufbau();
            let pfad = ordner.bildangaben(&b);
            ordner.schreibe(&pfad, hier).unwrap();
            assert!(vereine_datei(&ordner, &pfad, &serde_json::to_vec(dort).unwrap()).unwrap());
            (lies(&ordner, &b).unwrap(), std::fs::read_to_string(&pfad).unwrap())
        };
        let (a, b) = (vereine(&eins, &zwei), vereine(&zwei, &eins));
        assert_eq!(a, b, "beide Geräte kommen zum selben, Byte für Byte");
        let da = a.0.bilder;
        assert_eq!((da.len(), da["beide.png"].beschreibung.as_str(), &da["weg.png"]), (5, "neu", &weg));
        assert_eq!(a.0.weitere.len(), 2);
    }

    #[test]
    fn unlesbares_wird_nicht_vereint_und_nicht_ueberschrieben() {
        let (_tmp, ordner, b) = aufbau();
        let pfad = ordner.bildangaben(&b);
        let gut = serde_json::to_vec(&Bildangaben::default()).unwrap();
        assert!(!vereine_datei(&ordner, &pfad, &gut).unwrap(), "hier gibt es noch keine");
        uebernimm(&ordner, &b, BILD, angabe("da", FRUEH)).unwrap();
        for fremd in [&b"{"[..], br#"{"format":2,"bilder":{}}"#] {
            assert!(!vereine_datei(&ordner, &pfad, fremd).unwrap());
        }
        assert_eq!(lies(&ordner, &b).unwrap().bilder[BILD].beschreibung, "da");
        std::fs::write(&pfad, br#"{"format":2,"bilder":{}}"#).unwrap();
        assert!(!vereine_datei(&ordner, &pfad, &gut).unwrap());
        assert!(matches!(uebernimm(&ordner, &b, BILD, angabe("x", FRUEH)), Err(Fehler::FormatZuNeu { .. })));
        assert_eq!(std::fs::read(&pfad).unwrap(), br#"{"format":2,"bilder":{}}"#);
    }

    #[test]
    fn erkennt_die_datei() {
        assert!(ist_bildangaben("ki-verwaltung/bereiche/bereich000001/bildangaben.json"));
        for rel in ["ki-verwaltung/bildangaben.json", "Welt/ki-verwaltung/bereiche/x/bildangaben.json", "ki-verwaltung/bereiche/x/auftraege/bildangaben.json", "Welt/bildangaben.json"] {
            assert!(!ist_bildangaben(rel), "{rel}");
        }
    }

    #[test]
    fn findet_die_bilder_eines_artikels() {
        let kopf = "bild: haupt.png\nkopfbild: breit/kopf.jpg\n";
        let text = "![Tor](karten/tor&turm.png) und ![x](haupt.png)\n\n<!--^ab0002-->\nKein Bild: `![y](code.png)` [Mühle](artikel:muehle0001)\n\n```liste\nkategorie = \"welt\"\n```";
        let mit_bild = |id, titel| artikel(id, titel, "welt", "Orte", kopf, text);
        mit_welt(&[("Stadt.md", mit_bild("stadt0001", "Stadt")), ("Leer.md", artikel("leer00001", "Leer", "welt", "Orte", "", "Nichts."))], |w| {
            assert_eq!(bilder_im_artikel(w.voll, &k("stadt0001")).unwrap(), ["haupt.png", "breit/kopf.jpg", "karten/tor&turm.png"]);
            assert!(bilder_im_artikel(w.voll, &k("leer00001")).unwrap().is_empty());
            assert!(bilder_im_artikel(w.voll, &k("fehlt0001")).is_err());
        });
    }
}
