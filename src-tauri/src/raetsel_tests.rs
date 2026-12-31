//! Abnahme der Rätselergebnisse von Ende zu Ende: ein echter Dienst auf
//! diesem PC, zwei Spieler, einer davon an zwei Geräten. Alles erfunden.

use super::*;
use crate::archivbefehle::tests::{alles, starte};
use kaiserreich_kern::raetsel::{Loesung, Raetselplan, Werte, tag_plus};

/// Ein Plan mit den Figuren f0 bis f5; an jedem der Tage ist f0 die Lösung.
fn fassung_mit(tage: &[&str]) -> Fassung {
    let werte = |i: usize| Werte { titel: format!("Figur {i}"), typ: "NPC".into(), woerter: 100, ..Default::default() };
    let mut f = Raetselplan::default().fassung(&BTreeMap::new());
    let l = Loesung { kennung: "f0".into(), werte: werte(0), tipps: vec![] };
    f.tage = tage.iter().map(|t| (t.to_string(), ARTEN.map(|a| (a, l.clone())).into())).collect();
    f.artikel = ARTEN.map(|a| (a, (0..6).map(|i| (format!("f{i}"), werte(i))).collect())).into();
    f
}

struct Person {
    weg: Weg,
    daten: Datenordner,
    konto: String,
    name: String,
}

impl Person {
    fn rate(&self, f: &Fassung, tag: &str, art: Raetselart, wen: &[&str]) {
        let mut s = self.daten.lies_raetselstand(&self.konto);
        wen.iter().for_each(|k| s.rate("welt", f, tag, art, k).unwrap());
        self.daten.schreibe_raetselstand(&self.konto, &s).unwrap();
    }
    fn gleiche_ab(&self, f: &Fassung, tag: &str) -> Mitspielende {
        gleiche_ab(&self.weg, &self.daten, &self.konto, &self.name, "welt", f, tag).unwrap()
    }
    fn tipps(&self, tag: &str, art: Raetselart) -> usize {
        self.daten.lies_raetselstand(&self.konto).spiel("welt", tag, art).map_or(0, |s| s.tipps.len())
    }
}

#[test]
fn ergebnisse_sieht_nur_wer_fertig_ist_und_ein_zweites_geraet_spielt_weiter() {
    use Raetselart::{Charakter, Ort};
    let w = starte();
    let heute = heute();
    let gestern = tag_plus(&heute, -1);
    let f = fassung_mit(&[&gestern, &heute]);
    let person = |name: &str| {
        let s = w.spieler(name);
        Person { weg: Weg::Spieler { fern: w.fern(), sitzung: s.sitzung.clone() }, daten: s.daten, konto: s.kennung.als_str().into(), name: name.into() }
    };
    let (bena, cora) = (person("bena"), person("cora"));
    let sl = Person { weg: Weg::Spielleitung { fern: w.fern(), anmeldung: format!("Bearer {}", w.zugang.schluessel) }, daten: w.spielleitung.clone(), konto: "spielleitung".into(), name: "Spielleitung".into() };

    // Bena löst beim zweiten Versuch, die Spielleitung gar nicht.
    bena.rate(&f, &heute, Charakter, &["f1", "f0"]);
    assert_eq!(bena.gleiche_ab(&f, &heute), BTreeMap::from([(Charakter, vec![])]));
    sl.rate(&f, &heute, Charakter, &["f1", "f2", "f3", "f4", "f5"]);
    assert_eq!(sl.gleiche_ab(&f, &heute)[&Charakter], [Mitspieler { konto: bena.konto.clone(), name: "bena".into(), geloest: true, versuche: 2 }]);

    // Cora hat erst angefangen: Sie erfährt nichts von den anderen.
    cora.rate(&f, &heute, Charakter, &["f3"]);
    assert!(cora.gleiche_ab(&f, &heute).is_empty());

    // Ihr zweites Gerät spielt dort weiter und beendet das Rätsel.
    let tmp = tempfile::tempdir().unwrap();
    let laptop = Person { weg: match &cora.weg { Weg::Spieler { sitzung, .. } => Weg::Spieler { fern: w.fern(), sitzung: sitzung.clone() }, _ => unreachable!() }, daten: Datenordner::neu(tmp.path().join("laptop")), konto: cora.konto.clone(), name: "cora".into() };
    assert!(laptop.gleiche_ab(&f, &heute).is_empty());
    assert_eq!(laptop.tipps(&heute, Charakter), 1);
    laptop.rate(&f, &heute, Charakter, &["f0"]);
    let alle = &laptop.gleiche_ab(&f, &heute)[&Charakter];
    assert_eq!(alle.iter().map(|m| (m.name.as_str(), m.geloest, m.versuche)).collect::<Vec<_>>(), [("bena", true, 2), ("Spielleitung", false, 5)]);

    // Das erste Gerät riet inzwischen offline weiter: Das beendete Ergebnis gilt.
    cora.rate(&f, &heute, Charakter, &["f4", "f5"]);
    cora.gleiche_ab(&f, &heute);
    let s = cora.daten.lies_raetselstand(&cora.konto);
    let spiel = s.spiel("welt", &heute, Charakter).unwrap();
    assert!(spiel.fertig && spiel.geloest && spiel.tipps.len() == 2);

    // Ein offline gespielter Tag kommt nach und zählt für seinen Tag, genau einmal.
    bena.rate(&f, &gestern, Ort, &["f0"]);
    bena.gleiche_ab(&f, &heute);
    bena.gleiche_ab(&f, &heute);
    assert!(bena.daten.lies_raetselstand(&bena.konto).spiele["welt"].values().flat_map(|t| t.values()).all(|s| s.gesendet));

    // Der Server kann nichts davon lesen, und Unbefugte bekommen nichts.
    let roh = alles(&w.dienstdaten.join("raetsel"));
    assert!(!roh.is_empty());
    for klar in ["figur", "\"f0\"", "bena\"", "tipps", "geloest"] {
        assert!(!roh.contains(klar), "{klar} steht im Klartext auf dem Server");
    }
    for (pfad, anmeldung) in [("/spieler/raetsel", "Sitzung falsch"), ("/admin/raetsel", "Bearer falsch"), ("/admin/raetsel/jahr", "Bearer falsch")] {
        let (s, _) = w.fern().rufe_roh("POST", pfad, anmeldung.into(), Some(json!({ "fragen": [], "faecher": [], "jahr": "2026" }))).unwrap();
        assert_ne!(s, 200, "{pfad}");
    }
}

#[test]
fn der_jahresrueckblick_rechnet_je_konto() {
    let w = starte();
    let id = w.bereich.angaben.id.als_str().to_string();
    let heute = heute();
    let bena = w.spieler("bena");
    let weg = Weg::Spieler { fern: w.fern(), sitzung: bena.sitzung.clone() };
    w.spielleitung.bereite_raetsel(&heute).unwrap();
    let mut f = w.spielleitung.bereitgelegte_raetsel(&w.bereich).unwrap();
    // Drei Tage hintereinander, zusammen im selben Jahr wie der letzte.
    let tage: Vec<String> = (1..=3).rev().map(|n| tag_plus(&heute, -n)).collect();
    let muster = fassung_mit(&tage.iter().map(String::as_str).collect::<Vec<_>>());
    (f.tage, f.artikel) = (muster.tage, muster.artikel);
    let konto = bena.kennung.als_str();
    let mut s = Spielstand::default();
    for (tag, wen) in tage.iter().zip([vec!["f0"], vec!["f1", "f2", "f0"], vec!["f1", "f2", "f3", "f4", "f5"]]) {
        wen.iter().for_each(|k| s.rate(&id, &f, tag, Raetselart::Ort, k).unwrap());
    }
    bena.daten.schreibe_raetselstand(konto, &s).unwrap();
    gleiche_ab(&weg, &bena.daten, konto, "bena", &id, &f, &heute).unwrap();

    let jahr = &tage[2][..4];
    let gleiches_jahr = tage.iter().filter(|t| t.starts_with(jahr)).count() as u32;
    let werte = jahreswerte(&w.spielleitung, &w.fern(), &format!("Bearer {}", w.zugang.schluessel), jahr).unwrap();
    assert_eq!(werte[konto].gespielt, gleiches_jahr);
    if gleiches_jahr == 3 {
        assert_eq!((werte[konto].geloest, werte[konto].versuche), (2, Some(2.0)));
    }
    assert!(!werte.contains_key("spielleitung"));
}

/// 0.4.7: Die Spielleitung heißt bei den anderen, wie sie sich nennt, und
/// ohne Admin-Passwort lässt sich trotzdem spielen.
#[test]
fn die_spielleitung_spielt_unter_ihrem_namen_und_auch_ohne_passwort() {
    let w = starte();
    let d = &w.spielleitung;
    assert_eq!(name_der_spielleitung(Some(d)), "Spielleitung");
    d.benenne_spielleitung("mira", "Mira").unwrap();
    assert_eq!(name_der_spielleitung(Some(d)), "Mira");
    assert!(!spielt_ohne_anmeldung(d), "mit Passwort braucht es die Anmeldung");

    let tmp = tempfile::tempdir().unwrap();
    let offen = Datenordner::neu(tmp.path().join("offen"));
    offen.lege_arbeitsbereich_an("Probe", kaiserreich_kern::datenordner::Art::Welt).unwrap();
    assert!(spielt_ohne_anmeldung(&offen));
    assert_eq!(name_der_spielleitung(Some(&offen)), "Spielleitung");
    let s = w.spieler("bena");
    assert!(!spielt_ohne_anmeldung(&s.daten), "am PC eines Spielers nicht");
}

/// 0.6.24: Wer im Dezember offline spielt und Anfang Januar nachreicht, geht
/// der Rangliste nicht verloren.
#[test]
fn anfang_januar_kommt_auch_das_alte_jahr_noch_dazu() {
    assert_eq!(offene_jahre("", "2026-12-31"), ["2025", "2026"]);
    assert_eq!(offene_jahre("2027-01-03", "2027-01-05"), ["2026", "2027"]);
    assert_eq!(offene_jahre("2027-01-08", "2027-01-20"), ["2026", "2027"]);
    assert_eq!(offene_jahre("2027-01-09", "2027-01-20"), ["2027"]);
}
