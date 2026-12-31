use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::blind::{self, Blindgruppe};
use super::rangliste::{Liste, rechne, tafel};
use super::stand::*;
use super::*;
use crate::kaiserleliste::Ergebnisliste;

const HEUTE: &str = "2027-01-15";
const GRUPPEN: [(Gruppe, &str); 6] = [
    (Gruppe::Charaktere, "lebewesen"),
    (Gruppe::Orte, "welt"),
    (Gruppe::Voelker, "voelker"),
    (Gruppe::Organisationen, "organisationen"),
    (Gruppe::Familien, "familien"),
    (Gruppe::Ereignisse, "ereignisse"),
];

fn erfunden(je: u32) -> Stoff {
    let mut s = Stoff::new();
    for (g, typ) in GRUPPEN {
        for i in 0..je {
            let lebt = matches!(g, Gruppe::Charaktere | Gruppe::Ereignisse);
            let stueck = Stueck {
                titel: format!("{typ} {}", (b'a' + (i % 26) as u8) as char).repeat(1 + (i / 26) as usize),
                typ: typ.into(),
                unter: if i % 2 == 0 { "Eins".into() } else { "Zwei".into() },
                gruppe: Some(g),
                woerter: 50 + i * i,
                erwaehnungen: 1 + i * 2,
                beginn: lebt.then_some(1000 + i as i32 * 3),
                ende: (g == Gruppe::Charaktere && i % 2 == 0).then_some(1050 + i as i32 * 3),
                bild: true,
            };
            s.insert(format!("{typ}{i:03}"), stueck);
        }
    }
    s
}

fn plan(s: &Stoff) -> Spieleplan {
    let mut p = Spieleplan::default();
    p.pflege(s, &Raetselplan::default(), HEUTE);
    p
}

fn mit<T>(s: &Stoff, tu: impl FnOnce(&Nachschlag) -> T) -> T {
    let titel = |k: &str| s.get(k).map(|x| x.titel.clone());
    let jahr = |j: i32| format!("Jahr {j}");
    tu(&Nachschlag { titel: &titel, jahr: &jahr })
}

fn pruefe_tage(p: &Spieleplan, s: &Stoff) {
    let mut davor = String::new();
    for (tag, t) in p.tage.range(HEUTE.to_string()..) {
        let h = t.hoeher.as_ref().unwrap();
        let thema = Thema::aus_wort(&h.thema).unwrap();
        assert_ne!(h.thema, davor, "{tag}");
        assert_eq!(h.karten.iter().map(|k| &k.0).collect::<HashSet<_>>().len(), KARTEN);
        assert!(h.karten.windows(2).all(|p| thema.messung.abstand(p[0].1, p[1].1)), "{tag}: {h:?}");
        assert!(h.karten.iter().all(|(k, _)| s[k].gruppe == Some(thema.gruppe)));
        davor = h.thema.clone();
        assert_eq!(t.raten.values().map(|b| &b.kennung).collect::<HashSet<_>>().len(), 3, "{tag}");
        let l = &t.raten[&Stufe::Leicht];
        assert_eq!(l.antworten.iter().map(|k| &s[k].titel).collect::<HashSet<_>>().len(), 4);
        assert_eq!(l.antworten.iter().filter(|k| **k == l.kennung).count(), 1);
    }
}

#[test]
fn neunzig_tage_nach_allen_regeln() {
    let s = erfunden(60);
    let mut p = plan(&s);
    assert!(p.tage.len() > 90);
    pruefe_tage(&p, &s);
    // Alle 14 Themen kommen vor, bevor sich eines häuft.
    let themen: Vec<_> = p.tage.values().take(14).map(|t| t.hoeher.clone().unwrap().thema).collect();
    assert_eq!(themen.iter().collect::<HashSet<_>>().len(), 14);
    // Kein Gesicht kommt wieder, bevor alle 60 dran waren.
    let gesichter: Vec<_> = p.tage.values().flat_map(|t| t.raten.values().map(|b| b.kennung.clone())).collect();
    assert_eq!(gesichter[..60].iter().collect::<HashSet<_>>().len(), 60);
    // Solange der Vorrat reicht, bleibt alles, wie es ist.
    let alt = p.clone();
    p.pflege(&s, &Raetselplan::default(), &tag_plus(HEUTE, 3));
    assert_eq!(p, alt);
    p.pflege(&s, &Raetselplan::default(), &tag_plus(HEUTE, 20));
    assert!(p.tage.contains_key(&tag_plus(HEUTE, 20 + VORRAT)) && !p.tage.contains_key(HEUTE));
}

#[test]
fn werte_stehen_eine_woche_vorher_fest() {
    let mut s = erfunden(60);
    let mut p = plan(&s);
    let alt = p.clone();
    for x in s.values_mut() {
        x.woerter += x.woerter / 200 + 1;
    }
    p.pflege(&s, &Raetselplan::default(), HEUTE);
    for n in 0..=FEST_AB {
        assert_eq!(p.tage[&tag_plus(HEUTE, n)], alt.tage[&tag_plus(HEUTE, n)]);
    }
    assert_ne!(p.tage, alt.tage);
    for t in p.tage.range(tag_plus(HEUTE, FEST_AB + 1)..).map(|(_, t)| t.hoeher.as_ref().unwrap()).filter(|h| h.thema.starts_with("laenge")) {
        assert!(t.karten.iter().all(|(k, w)| i64::from(s[k].woerter) == *w));
    }
    pruefe_tage(&p, &s);
}

#[test]
fn was_geheim_wird_verschwindet_ueberall() {
    let mut s = erfunden(60);
    let mut p = plan(&s);
    let heute = p.tage[HEUTE].clone();
    let h = heute.hoeher.clone().unwrap();
    let weg: Vec<String> = vec![h.karten[4].0.clone(), heute.raten[&Stufe::Schwer].kennung.clone(), heute.raten[&Stufe::Leicht].antworten.iter().find(|k| **k != heute.raten[&Stufe::Leicht].kennung).unwrap().clone()];
    for k in &weg {
        s.remove(k);
    }
    p.pflege(&s, &Raetselplan::default(), HEUTE);
    let f = p.fassung(&s, &BTreeSet::new(), HEUTE, None);
    let text = serde_json::to_string(&f).unwrap();
    assert!(weg.iter().all(|k| !text.contains(k)), "{weg:?}");
    pruefe_tage(&p, &s);
    // Das Thema bleibt, das Bild von „Leicht“ auch.
    assert_eq!(p.tage[HEUTE].hoeher.as_ref().unwrap().thema, h.thema);
    if !weg.contains(&heute.raten[&Stufe::Leicht].kennung) {
        assert_eq!(p.tage[HEUTE].raten[&Stufe::Leicht].kennung, heute.raten[&Stufe::Leicht].kennung);
    }
}

#[test]
fn der_haken_wirkt_ab_morgen_und_kaiserles_charakter_fehlt() {
    let s = erfunden(60);
    let mut p = plan(&s);
    let mut k = Raetselplan::default();
    let heute = p.tage[HEUTE].clone();
    let morgen = tag_plus(HEUTE, 1);
    k.ausgeschlossen = heute.raten.values().map(|b| b.kennung.clone()).chain(p.tage[&morgen].hoeher.iter().map(|h| h.karten[0].0.clone())).collect();
    let l = p.tage[&morgen].raten[&Stufe::Mittel].kennung.clone();
    k.tage.insert(morgen.clone(), [(Raetselart::Charakter, crate::raetsel::Loesung { kennung: l.clone(), werte: Default::default(), tipps: vec![] })].into());
    p.pflege(&s, &k, HEUTE);
    assert_eq!(p.tage[HEUTE], heute);
    assert!(p.tage[&morgen].raten.values().all(|b| b.kennung != l));
    for t in p.tage.range(morgen..).map(|(_, t)| t) {
        assert!(t.hoeher.iter().flat_map(|h| &h.karten).all(|(x, _)| !k.ausgeschlossen.contains(x)));
        assert!(t.raten.values().all(|b| !k.ausgeschlossen.contains(&b.kennung) && b.antworten.iter().all(|x| !k.ausgeschlossen.contains(x))));
    }
    let f = p.fassung(&s, &k.ausgeschlossen, HEUTE, None);
    assert!(f.karten.iter().all(|x| !k.ausgeschlossen.contains(&x.kennung)));
    // Beim Blindranking gilt der Haken nicht.
    assert!(k.ausgeschlossen.iter().all(|x| f.alle_sehen(x)));
}

#[test]
fn mit_zu_wenig_stoff_entfaellt_das_spiel() {
    let s = erfunden(3);
    let mut p = plan(&s);
    assert!(p.tage.values().all(|t| t.hoeher.is_none()));
    assert!(p.tage.values().all(|t| !t.raten.contains_key(&Stufe::Leicht)));
    p.pflege(&Stoff::new(), &Raetselplan::default(), HEUTE);
    assert!(p.tage.values().all(|t| t.raten.is_empty()));
}

#[test]
fn die_fassung_ist_verschlossen_und_kennt_keine_vergangenen_tage() {
    let s = erfunden(60);
    let mut p = plan(&s);
    let spaeter = tag_plus(HEUTE, 2);
    p.pflege(&s, &Raetselplan::default(), &spaeter);
    assert!(p.tage.contains_key(HEUTE));
    let f = p.fassung(&s, &BTreeSet::new(), &spaeter, None);
    assert_eq!(f.tage.keys().next(), Some(&spaeter));
    let b = f.als_datei();
    assert!(!String::from_utf8_lossy(&b).contains("lebewesen"));
    assert_eq!(oeffne_datei::<Spielefassung>(&b, SPIELERDATEI).unwrap(), f);
}

#[test]
fn mindestabstaende() {
    let l = Messung::Laenge;
    assert!(l.abstand(100, 90) && !l.abstand(100, 91) && !l.abstand(5, 5) && l.abstand(1, 2));
    let g = Messung::Geburt;
    assert!(g.abstand(1200, 1202) && !g.abstand(1200, 1201) && !g.abstand(-1, 1) && g.abstand(-1, 2));
}

// ---------- Spielen ----------

fn richtig(h: &Hoeherrunde, i: usize) -> bool {
    h.karten[i + 1].1 > h.karten[i].1
}

#[test]
fn hoeher_oder_tiefer_bis_zum_ende() {
    let s = erfunden(60);
    let p = plan(&s);
    let t = &p.tage[HEUTE];
    let h = t.hoeher.as_ref().unwrap();
    mit(&s, |n| {
        let mut b = Bereichsstand::default();
        let a = hoeher(Some(t), None, n);
        assert_eq!((a.lage, a.karten.len(), a.hoechstens), (Lage::Offen, 2, 19));
        assert!(a.karten[0].wert.is_some() && a.karten[1].wert.is_none());
        for i in 0..18 {
            b.entscheide(t, HEUTE, i, richtig(h, i)).unwrap();
            // Ein doppelter Klick zählt nicht.
            b.entscheide(t, HEUTE, i, !richtig(h, i)).unwrap();
        }
        let a = hoeher(Some(t), b.spiel(HEUTE, Spielart::Hoeher), n);
        assert_eq!((a.lage, a.punkte, a.karten.len()), (Lage::Angefangen, 18, 20));
        assert!(a.karten[19].wert.is_none());
        let mut falsch = b.clone();
        b.entscheide(t, HEUTE, 18, richtig(h, 18)).unwrap();
        let x = b.spiel(HEUTE, Spielart::Hoeher).unwrap();
        assert!(x.fertig && x.geloest && x.ganz && x.punkte == 19);
        assert!(b.entscheide(t, HEUTE, 19, true).is_err());
        falsch.entscheide(t, HEUTE, 18, !richtig(h, 18)).unwrap();
        let a = hoeher(Some(t), falsch.spiel(HEUTE, Spielart::Hoeher), n);
        assert_eq!((a.lage, a.punkte, a.geloest, a.karten.len()), (Lage::Fertig, 18, false, 20));
        assert_eq!((a.karten[19].richtig, a.karten[18].richtig, a.karten[0].richtig), (Some(false), Some(true), None));
    });
    // Ein früher Fehler zeigt nur, was gespielt wurde.
    mit(&s, |n| {
        let mut b = Bereichsstand::default();
        b.entscheide(t, HEUTE, 0, !richtig(h, 0)).unwrap();
        assert_eq!(hoeher(Some(t), b.spiel(HEUTE, Spielart::Hoeher), n).karten.len(), 2);
    });
}

#[test]
fn charakterraten_mit_je_einem_versuch() {
    let s = erfunden(60);
    let p = plan(&s);
    let (t, f) = (&p.tage[HEUTE], p.fassung(&s, &BTreeSet::new(), HEUTE, None));
    mit(&s, |n| {
        let mut b = Bereichsstand::default();
        assert!(raten(Some(t), &b, HEUTE, n).iter().all(|r| r.loesung.is_none() && r.lage == Lage::Offen));
        // Nur was zur Wahl steht, und nur Namen aus der Liste.
        let fremd = f.charaktere.iter().find(|k| !t.raten[&Stufe::Leicht].antworten.contains(k)).unwrap();
        assert!(b.rate(t, HEUTE, Stufe::Leicht, fremd, &f, n).is_err());
        assert!(b.rate(t, HEUTE, Stufe::Mittel, "welt001", &f, n).is_err());
        assert!(b.tage.is_empty());
        let schwer = t.raten[&Stufe::Schwer].kennung.clone();
        b.rate(t, HEUTE, Stufe::Schwer, &schwer, &f, n).unwrap();
        assert!(b.rate(t, HEUTE, Stufe::Schwer, &schwer, &f, n).is_err());
        let falsch = f.charaktere.iter().find(|k| **k != t.raten[&Stufe::Mittel].kennung).unwrap();
        b.rate(t, HEUTE, Stufe::Mittel, falsch, &f, n).unwrap();
        let ganz = |b: &Bereichsstand, a| b.spiel(HEUTE, a).unwrap().ganz;
        assert!(!ganz(&b, Spielart::Schwer) && !ganz(&b, Spielart::Mittel));
        let leicht = t.raten[&Stufe::Leicht].kennung.clone();
        b.rate(t, HEUTE, Stufe::Leicht, &leicht, &f, n).unwrap();
        assert!(ganz(&b, Spielart::Leicht));
        let a = raten(Some(t), &b, HEUTE, n);
        assert_eq!(a.iter().map(|r| r.punkte).collect::<Vec<_>>(), [1, 0, 3]);
        assert!(a.iter().all(|r| r.loesung.is_some()));
    });
}

fn fassung_mit(karten: &[(&str, i32)]) -> Spielefassung {
    let mut f = plan(&Stoff::new()).fassung(&Stoff::new(), &BTreeSet::new(), HEUTE, None);
    f.karten = karten.iter().map(|(k, j)| Zeitkarte { kennung: k.to_string(), art: Kartenart::Ereignis, jahr: *j }).collect();
    f
}

fn jahr(f: &Spielefassung, k: &Kartenverweis) -> i32 {
    f.karten.iter().find(|z| z.kennung == k.kennung).unwrap().jahr
}

#[test]
fn der_zeitstrahl_bis_alle_liegen_oder_eine_falsch() {
    let f = fassung_mit(&[("a", -20), ("b", -1), ("c", 1), ("d", 1), ("e", 300)]);
    let mut b = Bereichsstand::default();
    b.beginne_zeitstrahl(&f, HEUTE).unwrap();
    for n in 0..4 {
        let r = b.zeit.runde.clone().unwrap();
        let j = jahr(&f, r.aktuell.as_ref().unwrap());
        // Gleiches Jahr: Einmal davor, einmal dahinter.
        let stelle = if n % 2 == 0 { r.gelegt.iter().filter(|g| jahr(&f, g) < j).count() } else { r.gelegt.iter().filter(|g| jahr(&f, g) <= j).count() };
        b.lege(&f, stelle, n, HEUTE).unwrap();
        b.lege(&f, 0, n, HEUTE).unwrap_or(());
    }
    let r = b.zeit.runde.clone().unwrap();
    assert!(r.fertig && r.falsch.is_none() && r.punkte == 4 && r.gelegt.len() == 5);
    assert_eq!(r.gelegt.iter().map(|k| &k.kennung).collect::<HashSet<_>>().len(), 5);
    assert_eq!(r.gelegt.iter().map(|k| jahr(&f, k)).collect::<Vec<_>>(), [-20, -1, 1, 1, 300]);
    assert_eq!(b.zeit.rekord, 4);

    let f = fassung_mit(&[("a", 10), ("b", 20)]);
    b.beginne_zeitstrahl(&f, HEUTE).unwrap();
    let titel = |k: &str| Some(k.to_uppercase());
    let worte = |j: i32| format!("Jahr {j}");
    let n = Nachschlag { titel: &titel, jahr: &worte };
    let a = zeitstrahl(&f, &b.zeit, &n);
    assert!(a.laeuft && a.aktuell.as_ref().unwrap().jahr.is_none());
    let r = b.zeit.runde.clone().unwrap();
    let falsch = usize::from(jahr(&f, r.aktuell.as_ref().unwrap()) < jahr(&f, &r.gelegt[0]));
    b.lege(&f, falsch, 0, HEUTE).unwrap();
    let a = zeitstrahl(&f, &b.zeit, &n);
    assert!(a.fertig && !a.vollstaendig && a.aktuell.unwrap().jahr.is_some());
    assert_eq!((a.falsch, a.richtig, a.rekord), (Some(falsch), Some(1 - falsch), 4));
    assert!(b.lege(&f, 0, 0, HEUTE).is_err());
}

#[test]
fn dichte_jahre_ueberwiegen_nicht_und_geheimes_faellt_heraus() {
    let viele: Vec<(String, i32)> = (0..400).map(|i| (format!("v{i}"), 1224 + i % 5)).chain((0..45).map(|i| (format!("e{i}"), i * 10))).collect();
    let f = fassung_mit(&viele.iter().map(|(k, j)| (k.as_str(), *j)).collect::<Vec<_>>());
    let mut dicht = 0;
    for _ in 0..200 {
        let mut b = Bereichsstand::default();
        b.beginne_zeitstrahl(&f, HEUTE).unwrap();
        dicht += u32::from(b.zeit.runde.unwrap().aktuell.unwrap().kennung.starts_with('v'));
    }
    assert!(dicht < 60, "{dicht}");
    let mut b = Bereichsstand::default();
    let f = fassung_mit(&[("a", 1), ("b", 2), ("c", 3)]);
    b.beginne_zeitstrahl(&f, HEUTE).unwrap();
    let r = b.zeit.runde.clone().unwrap();
    let weg = [r.aktuell.unwrap().kennung, r.gelegt[0].kennung.clone()];
    let rest: Vec<_> = [("a", 1), ("b", 2), ("c", 3)].into_iter().filter(|(k, _)| !weg.iter().any(|w| w == k)).collect();
    b.bereinige(&fassung_mit(&rest));
    let r = b.zeit.runde.unwrap();
    assert!(!r.fertig && r.gelegt.is_empty() && r.aktuell.unwrap().kennung == rest[0].0);
}

#[test]
fn ein_name_mit_seinem_jahr_ist_keine_karte() {
    let mut s = Stoff::new();
    for (k, titel, j) in [("a", "Schlacht von 1224", 1224), ("b", "Schlacht am Fluss", 1224), ("c", "Die 12 Eide", 1224)] {
        s.insert(k.into(), Stueck { titel: titel.into(), gruppe: Some(Gruppe::Ereignisse), beginn: Some(j), ende: Some(j), ..Default::default() });
    }
    let karten: Vec<_> = zeitkarten(&s, &BTreeSet::new()).into_iter().map(|k| k.kennung).collect();
    assert_eq!(karten, ["b", "c"]);
}

#[test]
fn ein_rekord_wird_je_tag_hoechstens_einmal_gemeldet() {
    let mut z = Zeitstand { offen: [("2027-01".to_string(), 7)].into(), ..Default::default() };
    assert_eq!(z.zu_melden(HEUTE, 7), [(HEUTE.to_string(), 7)]);
    z.gemeldet.insert(HEUTE.into(), 7);
    assert!(z.zu_melden(HEUTE, 7).is_empty() && z.offen.is_empty());
    // Ein zweiter Rekord am selben Tag nimmt den Tag davor.
    z.offen.insert("2027-01".into(), 9);
    assert_eq!(z.zu_melden(HEUTE, 7), [("2027-01-14".to_string(), 9)]);
    // Am Ersten ist kein früherer Tag des Monats frei: Er wartet bis morgen.
    let mut z = Zeitstand { offen: [("2027-02".to_string(), 9)].into(), gemeldet: [("2027-02-01".to_string(), 5)].into(), ..Default::default() };
    assert!(z.zu_melden("2027-02-01", 7).is_empty());
    assert_eq!(z.zu_melden("2027-02-02", 7), [("2027-02-02".to_string(), 9)]);
}

#[test]
fn zweites_geraet_und_verschlossene_briefe() {
    let s = erfunden(60);
    let p = plan(&s);
    let (t, f) = (&p.tage[HEUTE], p.fassung(&s, &BTreeSet::new(), HEUTE, None));
    let h = t.hoeher.as_ref().unwrap();
    let mut a = Bereichsstand::default();
    for i in 0..3 {
        a.entscheide(t, HEUTE, i, richtig(h, i)).unwrap();
    }
    let brief = Brief { name: "Tinka".into(), spiel: a.spiel(HEUTE, Spielart::Hoeher).unwrap().clone() };
    let zu = f.verschliesse_brief("welt", HEUTE, Spielart::Hoeher, &brief).unwrap();
    assert_eq!(f.oeffne_brief("welt", HEUTE, Spielart::Hoeher, &zu), Some(brief.clone()));
    assert!(f.oeffne_brief("welt", HEUTE, Spielart::Leicht, &zu).is_none() && f.oeffne_brief("welt", "2027-01-14", Spielart::Hoeher, &zu).is_none());
    let mut b = Bereichsstand::default();
    b.uebernimm(HEUTE, Spielart::Hoeher, &brief.spiel);
    b.entscheide(t, HEUTE, 3, richtig(h, 3)).unwrap();
    // Ein älterer Stand setzt nichts zurück, ein fertiger gilt immer.
    b.uebernimm(HEUTE, Spielart::Hoeher, &brief.spiel);
    assert_eq!(b.spiel(HEUTE, Spielart::Hoeher).unwrap().schritte.len(), 4);
    b.uebernimm(HEUTE, Spielart::Hoeher, &Tagesspiel { punkte: 2, fertig: true, ganz: true, ..Default::default() });
    assert_eq!(b.spiel(HEUTE, Spielart::Hoeher).unwrap().punkte, 2);
    b.uebernimm(HEUTE, Spielart::Zeitstrahl, &Tagesspiel { punkte: 12, fertig: true, ..Default::default() });
    assert_eq!((b.zeit.rekord, b.tage[HEUTE].len()), (12, 1));
}

#[test]
fn die_gemeinsame_serie_zaehlt_jeden_tag_mit_einem_beendeten_spiel() {
    let s = erfunden(60);
    let f = plan(&s).fassung(&s, &BTreeSet::new(), HEUTE, None);
    let mut b = Bereichsstand::default();
    let fertig = |ganz| Eigenes { spiel: Tagesspiel { fertig: true, ganz, ..Default::default() }, gesendet: true };
    let tag = |n| tag_plus(HEUTE, n);
    b.tage.insert(tag(-1), [(Spielart::Hoeher, fertig(true))].into());
    b.tage.insert(tag(-2), [(Spielart::Leicht, fertig(false)), (Spielart::Mittel, fertig(true))].into());
    // Nur eine der drei Stufen: Der Tag zählt nicht.
    b.tage.insert(tag(-4), [(Spielart::Leicht, fertig(false))].into());
    let mut k = crate::raetsel::Spielstand::default();
    let spiel = |fertig| crate::raetsel::Spiel { fertig, ..Default::default() };
    let tage = k.spiele.entry("welt".into()).or_default();
    tage.insert(tag(-3), [(Raetselart::Charakter, spiel(true)), (Raetselart::Ort, spiel(true))].into());
    tage.insert(tag(-5), [(Raetselart::Charakter, spiel(true))].into());
    let u = mit(&s, |n| uebersicht(&f, &b, &Kaiserle { fassung: None, stand: &k }, "welt", HEUTE, n));
    assert_eq!((u.serie, u.laengste), (3, 3));
    assert_eq!((u.kaiserle.lage, u.hoeher.lage, u.raten.lage, u.raten.von), (Lage::Fehlt, Lage::Offen, Lage::Offen, 3));
}

// ---------- Blindranking ----------

fn gruppe(typ: &str, unter: Option<&str>) -> Blindgruppe {
    Blindgruppe { typ: typ.into(), unter: unter.map(Into::into) }
}

#[test]
fn blindranking_mit_code_und_vergleich() {
    let mut s = erfunden(12);
    let f = plan(&s).fassung(&s, &BTreeSet::new(), HEUTE, None);
    let (mut a, mut b) = (Bereichsstand::default(), Bereichsstand::default());
    let code = mit(&s, |n| {
        let wahl = [gruppe("welt", Some("Eins")), gruppe("welt", None), gruppe("voelker", Some("Zwei"))];
        assert_eq!(blind::verfuegbar(&f, &wahl, n), 18);
        assert!(a.beginne_blind(&f, &wahl, 20, "", n).is_err() && a.beginne_blind(&f, &wahl, 7, "", n).is_err() && a.beginne_blind(&f, &[], 5, "", n).is_err());
        a.beginne_blind(&f, &wahl, 5, "  Wohin zuerst?  ", n).unwrap();
        for (i, platz) in [3, 0, 4, 1].into_iter().enumerate() {
            a.setze_blind(&f, i, platz, HEUTE, n).unwrap();
        }
        assert!(a.setze_blind(&f, 4, 3, HEUTE, n).is_err());
        a.setze_blind(&f, 0, 2, HEUTE, n).unwrap();
        let l = blind::ansicht(&f, &a.blind, "Tinka", n).lauf.unwrap();
        assert_eq!((l.schritt, l.plaetze.iter().flatten().count(), l.motto.as_str()), (4, 4, "Wohin zuerst?"));
        a.setze_blind(&f, 4, 2, HEUTE, n).unwrap();
        assert!(a.blind.lauf.is_none());
        let l = blind::ansicht(&f, &a.blind, "Tinka", n).listen.remove(0);
        assert!(l.text.starts_with("Blindranking: Wohin zuerst?\n1. ") && l.text.lines().count() == 6);
        l.code.unwrap()
    });
    let artikel = a.blind.listen[0].artikel.clone();
    assert!(artikel.iter().all(|k| !code.contains(k.as_str())));
    mit(&s, |n| {
        assert!(b.beginne_blind_mit(&f, "BLIND-abc", n).is_err() && b.beginne_blind_mit(&f, &code[..code.len() - 8], n).is_err());
        b.beginne_blind_mit(&f, &format!(" {code}\n"), n).unwrap();
        assert_eq!(b.blind.lauf.as_ref().unwrap().artikel, artikel);
        let v = blind::ansicht(&f, &b.blind, "Ole", n);
        assert_eq!(v.lauf.as_ref().unwrap().gegen.as_deref(), Some("Tinka"));
        assert!(v.lauf.unwrap().plaetze.iter().all(Option::is_none));
        b.setze_blind(&f, 0, 4, HEUTE, n).unwrap();
    });
    // Ein gesetzter und ein kommender Artikel werden geheim.
    s.remove(&artikel[0]);
    s.remove(&artikel[2]);
    let f = {
        let mut neu = f.clone();
        for l in neu.artikel.values_mut().flat_map(BTreeMap::values_mut) {
            l.retain(|k| s.contains_key(k));
        }
        neu
    };
    mit(&s, |n| {
        b.frische_blind(&f, HEUTE, n);
        let l = b.blind.lauf.clone().unwrap();
        assert_eq!((l.artikel.len(), l.plaetze.len()), (3, 0));
        let mut fremd = l.fremd.unwrap().plaetze;
        fremd.sort();
        assert_eq!(fremd, [0, 1, 2]);
        for i in 0..3 {
            b.setze_blind(&f, i, i, HEUTE, n).unwrap();
        }
        let l = blind::ansicht(&f, &b.blind, "Ole", n).listen.remove(0);
        assert_eq!((l.plaetze.len(), l.fremd.unwrap().plaetze.len()), (3, 3));
        // Auch die fertige Liste des anderen nennt die beiden nicht mehr.
        let l = blind::ansicht(&f, &a.blind, "Tinka", n).listen.remove(0);
        assert!(l.plaetze.len() == 3 && l.plaetze.iter().all(|k| !k.titel.is_empty()));
        let id = b.blind.listen[0].id.clone();
        b.loesche_blind(&id);
        assert!(b.blind.listen.is_empty());
    });
}

#[test]
fn ein_gesetzter_artikel_faellt_weg_und_die_plaetze_ruecken_auf() {
    let s = erfunden(12);
    let f = plan(&s).fassung(&s, &BTreeSet::new(), HEUTE, None);
    let mut a = Bereichsstand::default();
    mit(&s, |n| {
        a.beginne_blind(&f, &[gruppe("welt", None)], 5, "", n).unwrap();
        a.setze_blind(&f, 0, 1, HEUTE, n).unwrap();
        a.setze_blind(&f, 1, 4, HEUTE, n).unwrap();
    });
    // Ein kommender Artikel verschwindet: Der letzte freie Platz geht mit.
    let weg = a.blind.lauf.as_ref().unwrap().artikel[3].clone();
    let ohne = |weg: &str| {
        let mut s = s.clone();
        s.remove(weg);
        s
    };
    mit(&ohne(&weg), |n| a.frische_blind(&f, HEUTE, n));
    assert_eq!(a.blind.lauf.as_ref().unwrap().plaetze, [1, 3]);
    let weg = a.blind.lauf.as_ref().unwrap().artikel[0].clone();
    mit(&ohne(&weg), |n| a.frische_blind(&f, HEUTE, n));
    assert_eq!((a.blind.lauf.as_ref().unwrap().plaetze.clone(), a.blind.lauf.unwrap().artikel.len()), (vec![2], 3));
}

// ---------- Ranglisten ----------

fn lege(e: &mut Ergebnisliste, bereich: &str, art: &str, tag: &str, konto: &str, geloest: bool, zuege: u32) {
    e.lege_dazu(vec![crate::kaiserleliste::Zeile { bereich: bereich.into(), art: art.into(), tag: tag.into(), konto: konto.into(), geloest, zuege }]);
}

#[test]
fn ranglisten_nachgerechnet() {
    let mut e = Ergebnisliste { bis: HEUTE.into(), ..Default::default() };
    let mut l = |art, tag, konto, geloest, zuege| lege(&mut e, "welt", art, tag, konto, geloest, zuege);
    // Tinka: 5 + 3 im Januar, dazu 1 im Dezember. Ole: 4 + 4. Pia: ungelöst.
    l("charakter", "2027-01-02", "tinka", true, 1);
    l("ort", "2027-01-02", "tinka", true, 3);
    l("ort", "2026-12-30", "tinka", true, 5);
    l("charakter", "2027-01-02", "ole", true, 2);
    l("charakter", "2027-01-03", "ole", true, 2);
    l("ort", "2027-01-03", "pia", false, 5);
    // Der laufende Tag, ein gelöschtes Konto und ein anderer Bereich.
    l("ort", HEUTE, "ole", true, 1);
    l("ort", "2027-01-03", "weg", true, 1);
    l("hoeher", "2027-01-03", "ole", false, 12);
    l("hoeher", "2027-01-04", "ole", true, 19);
    l("raten-leicht", "2027-01-04", "pia", true, 1);
    l("raten-schwer", "2027-01-04", "pia", true, 3);
    l("zeitstrahl", "2026-12-20", "pia", true, 30);
    l("zeitstrahl", "2027-01-04", "pia", true, 11);
    l("zeitstrahl", "2027-01-05", "pia", true, 8);
    lege(&mut e, "andere", "ort", "2027-01-03", "ole", true, 1);
    let namen: BTreeMap<String, String> = [("tinka", "Tinka"), ("ole", "Ole"), ("pia", "Pia")].map(|(a, b)| (a.into(), b.into())).into();
    let r = rechne(&e, "welt", &namen, HEUTE).unwrap();
    assert_eq!((r.bis.as_str(), r.monat.as_str()), ("2027-01-14", "2027-01"));
    let kurz = |l, ich, gesamt: bool| {
        let t = tafel(&r, l, ich, HEUTE);
        (if gesamt { t.gesamt } else { t.monat }).into_iter().map(|p| (p.platz, p.wertung.name, p.wertung.punkte, p.wertung.geloest, p.wertung.versuche, p.ich)).collect::<Vec<_>>()
    };
    let z = |p, n: &str, q, g, v, i| (p, n.to_string(), q, g, v, i);
    assert_eq!(kurz(Liste::Kaiserle, "ole", false), [z(1, "Ole", 8, 2, Some(200), true), z(1, "Tinka", 8, 2, Some(200), false), z(3, "Pia", 0, 0, None, false)]);
    assert_eq!(kurz(Liste::Kaiserle, "", true), [z(1, "Tinka", 9, 3, Some(300), false), z(2, "Ole", 8, 2, Some(200), false), z(3, "Pia", 0, 0, None, false)]);
    assert_eq!(kurz(Liste::Hoeher, "", false), [z(1, "Ole", 31, 1, None, false)]);
    assert_eq!(kurz(Liste::Raten, "", false), [z(1, "Pia", 4, 2, None, false)]);
    assert_eq!((kurz(Liste::Zeitstrahl, "", false)[0].2, kurz(Liste::Zeitstrahl, "", true)[0].2), (11, 30));
    // Am Ersten beginnt der Monat leer, auch ohne neue Rechnung.
    let t = tafel(&r, Liste::Kaiserle, "", "2027-02-01");
    assert!(t.monat.is_empty() && t.gesamt.len() == 3);
    // Die Liste nennt keine einzelnen Tage außer dem letzten.
    let text = serde_json::to_string(&r).unwrap();
    assert!(!text.contains("2027-01-0") && !text.contains(HEUTE));
}

#[test]
fn zehn_plaetze_und_der_eigene() {
    let mut e = Ergebnisliste { bis: HEUTE.into(), ..Default::default() };
    let mut namen = BTreeMap::new();
    for i in 0..15u32 {
        let k = format!("k{i:02}");
        lege(&mut e, "welt", "hoeher", "2027-01-02", &k, false, 15 - i);
        namen.insert(k.clone(), k);
    }
    let r = rechne(&e, "welt", &namen, HEUTE).unwrap();
    let t = tafel(&r, Liste::Hoeher, "k13", HEUTE).monat;
    assert_eq!((t.len(), t[10].platz, t[10].ich), (11, 14, true));
    assert_eq!(tafel(&r, Liste::Hoeher, "k03", HEUTE).monat.len(), 10);
    assert!(rechne(&Ergebnisliste::default(), "welt", &namen, HEUTE).is_none());
}
