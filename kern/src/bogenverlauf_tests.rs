//! Verlauf, Kopie, Bild und Papierkorb. Alle Figuren sind erfunden.

use super::*;
use crate::bogen::{Punkte, Seite};
use crate::datenordner::Datenordner;

const HIER: Schreiber = Schreiber { wer: "spielleitung", geraet: "geraethier01" };
const DORT: Schreiber = Schreiber { wer: "konto-dort", geraet: "geraetdort01" };

fn ordner() -> (tempfile::TempDir, Bogenordner) {
    let tmp = tempfile::tempdir().unwrap();
    let o = Bogenordner::neu(&Datenordner::neu(tmp.path())).unwrap();
    (tmp, o)
}

fn punkte(b: &Bogen, n: i64) -> Bogen {
    Bogen { proben: vec![Punkte { id: "p1".into(), punkte: n, ..Default::default() }], ..b.clone() }
}

#[test]
fn der_verlauf_nennt_wer_wann_alt_und_neu() {
    let (_tmp, o) = ordner();
    let b = o.speichere_um(None, &Bogen::neu("Rosa"), HIER, 1_000).unwrap();
    let b1 = o.speichere_um(Some(&b), &punkte(&b, 2), HIER, 2_000).unwrap();
    // Kurz danach an derselben Stelle: eine Änderung, vom ersten zum letzten Wert.
    let b2 = o.speichere_um(Some(&b1), &punkte(&b1, 3), HIER, 3_000).unwrap();
    let b3 = o.speichere_um(Some(&b2), &Bogen { name: "Rose".into(), ..punkte(&b2, 5) }, DORT, 4_000).unwrap();
    let v = o.verlauf(&b.id);
    let kurz: Vec<_> = v.iter().map(|a| (a.am, a.wer.as_str(), a.ort.as_str(), a.alt.as_ref().map(|w| w.get("punkte").unwrap_or(w).to_string()), a.neu.as_ref().map(|w| w.get("punkte").unwrap_or(w).to_string()))).collect();
    let t = |s: &str| Some(s.to_string());
    assert_eq!(
        kurz,
        [
            (4_000, "konto-dort", "name", t("\"Rosa\""), t("\"Rose\"")),
            (4_000, "konto-dort", "proben/=p1", t("3"), t("5")),
            (3_000, "spielleitung", "proben/=p1", None, t("3")),
            (1_000, "spielleitung", "", None, None),
        ]
    );
    // Hin und gleich wieder zurück ist keine Änderung.
    let b4 = o.speichere_um(Some(&b3), &Bogen { name: "Rosi".into(), ..b3.clone() }, HIER, 5_000).unwrap();
    o.speichere_um(Some(&b4), &Bogen { name: "Rose".into(), ..b4.clone() }, HIER, 6_000).unwrap();
    assert_eq!(o.verlauf(&b.id), v);
    // Ein kaputter Verlauf eines Geräts hält weder das Speichern noch die anderen auf.
    std::fs::write(o.pfad(&b.id).with_file_name("verlauf-geraethier01.json"), "{").unwrap();
    let b5 = o.lies(&b.id).unwrap();
    o.speichere_um(Some(&b5), &Bogen { name: "Neu".into(), ..b5.clone() }, HIER, 9_000).unwrap();
    assert_eq!((o.lies(&b.id).unwrap().name.as_str(), o.verlauf(&b.id).len()), ("Neu", 2));
}

#[test]
fn eine_kopie_ist_ganz_fuer_sich() {
    let (_tmp, o) = ordner();
    let mut b = punkte(&Bogen::neu("Rosa"), 4);
    b.seiten = vec![Seite { id: "notizen".into(), art: "frei".into(), text: "Mag Regen".into(), ..Default::default() }];
    b.bild = o.lege_bild(&b.id, b"kein echtes Bild").unwrap();
    let b = o.speichere(None, &b, HIER).unwrap();
    let k = o.kopiere(&b.id, "Rosa (Kopie)", HIER).unwrap();
    assert_ne!((&k.id, &k.bild), (&b.id, &b.bild));
    assert_eq!((&k.proben, &k.seiten, k.name.as_str()), (&b.proben, &b.seiten, "Rosa (Kopie)"));
    assert_eq!(ablage::lies_bytes(&o.bildpfad(&k.id, &k.bild).unwrap()).unwrap(), b"kein echtes Bild");
    o.speichere(Some(&k), &punkte(&k, 1), HIER).unwrap();
    assert_eq!(o.lies(&b.id).unwrap(), b, "das Original bleibt, wie es war");
    assert!(o.bildpfad(&b.id, "../bogen.json").is_none() && o.bildpfad(&b.id, "bild-../x.jpg").is_none());
}

#[test]
fn weggeworfen_und_zurueckgeholt() {
    let (tmp, o) = ordner();
    let mut b = Bogen::neu("Rosa");
    b.bild = o.lege_bild(&b.id, b"bild").unwrap();
    let b = o.speichere(None, &b, HIER).unwrap();
    o.wirf_weg(&b.id).unwrap();
    assert!(o.alle().is_empty());
    let daten = Datenordner::neu(tmp.path());
    let korb = daten.papierkorb().unwrap();
    assert_eq!((korb[0].art, korb[0].name.as_str()), (Art::Charakterbogen, "Rosa"));
    daten.stelle_wieder_her(&korb[0].id).unwrap();
    assert_eq!(o.lies(&b.id).unwrap(), b);
    assert!(o.bildpfad(&b.id, &b.bild).is_some() && o.verlauf(&b.id).len() == 1);
}
