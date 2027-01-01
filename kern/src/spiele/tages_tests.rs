//! Tagesspiele (0.6.25). Alle Namen, Jahre und Rätsel sind erfunden.

use std::fs;

use super::super::stand::{Bereichsstand, Lage, Nachschlag, Spielart, fach};
use super::super::zuege::{self, Pruefung, Schritt, schaetzpunkte};
use super::super::{Spielefassung, stoff};
use super::*;
use crate::raetsel::Raetselplan;
use crate::sicht::Betrachter;
use crate::wiki::tests::{artikel, bereich_mit_welt};

const HEUTE: &str = "2027-01-01";
const LANG: &str = "Wind und Regen ziehen hier seit langer Zeit über die Hügel und Felder und niemand weiß genau warum das so ist denn alle fragen nur nach dem Wetter und nach dem nächsten Markt im Tal.";

/// Eine Kette von Orten: Jeder nennt nur den nächsten. Dazu Verräter: eine
/// geheime Abkürzung als Absatz, ein geheimer Ort und ein Beitrag.
struct Probe {
    _ort: tempfile::TempDir,
    b: Arbeitsbereich,
    v: Verzeichnis,
}

fn kennung(i: usize) -> String {
    format!("kette{i:04}")
}

fn kettenglied(i: usize, mehr: &str) -> String {
    let weiter = if i < 15 { format!("Der Pfad führt nach [Glied {}](artikel:{}).", i + 1, kennung(i + 1)) } else { "Hier endet der Pfad.".into() };
    let kopf = "absaetze:\n  kt0002:\n    sicht: spielleiter\n  kt0004:\n    beitrag: true\n";
    let text = format!(
        "<!--^kt0001-->\n{LANG} {weiter}\n\n<!--^kt0002-->\nGeheime Abkürzung nach [Glied 15](artikel:{}) über die [Nachtburg](artikel:nachtburg1).\n\n<!--^kt0003-->\nGlied {i} wurde {} gegründet. {mehr}\n\n<!--^kt0004-->\n## Ein Beitrag\n\n<!--^kt0005-->\nHier steht [Glied 14](artikel:{}).",
        kennung(15),
        1000 + i,
        kennung(14)
    );
    artikel(&kennung(i), &format!("Glied {i}"), "welt", "Orte", &format!("{kopf}namen: [Wegstück, Kettenteil]\n"), &text)
}

impl Probe {
    fn neu() -> Self {
        let (ort, b, v) = bereich_mit_welt();
        let mut p = Self { _ort: ort, b, v };
        for i in 0..16 {
            p.schreibe(&format!("Glied {i}"), &kettenglied(i, ""));
        }
        p.schreibe("Nachtburg", &artikel("nachtburg1", "Nachtburg", "welt", "Orte", "", "Streng geheim.").replace("sicht: alle", "sicht: spielleiter"));
        p.v.aktualisiere().unwrap();
        p
    }

    fn schreibe(&mut self, name: &str, inhalt: &str) {
        let o = self.b.artikel_ordner().join("Welt/Orte");
        fs::create_dir_all(&o).unwrap();
        fs::write(o.join(format!("{name}.md")), inhalt).unwrap();
        self.v = Verzeichnis::neu(self.b.artikel_ordner());
        self.v.aktualisiere().unwrap();
    }

    fn mit<T>(&self, tu: impl FnOnce(&Welt, &Stoff, &Wiki) -> T) -> T {
        let (aufbau, medien, offen) = (self.b.aufbau().unwrap(), self.b.medien_ordner(), self.v.fuer(&Betrachter::Zuschauer));
        let einst = Wikieinstellungen::default();
        let wiki = Wiki::neu(&self.v, &aufbau, &medien).mit_einstellungen(&einst);
        tu(&Welt::neu(&self.v, &offen, &aufbau, &medien, &einst), &stoff(&wiki, &offen, &aufbau), &wiki)
    }

    fn pflege(&self, p: &mut Tagesplan, heute: &str) {
        self.mit(|w, s, _| p.pflege(w, s, &BTreeSet::new(), heute));
    }

    fn fassung(&self, p: &Tagesplan) -> Spielefassung {
        self.mit(|w, _, _| Spielefassung { mehr: p.fassung(&w.netz, HEUTE), ..Default::default() })
    }

    fn lies(&self, p: &mut Tagesplan, datei: &serde_json::Value) -> Raetselbericht {
        let d = Raetseldatei::lies(datei.to_string().as_bytes()).unwrap();
        self.mit(|w, _, _| p.lies_ein(vec![d], w, HEUTE))
    }
}

fn nach<T>(tu: impl FnOnce(&Nachschlag) -> T) -> T {
    let titel = |k: &str| Some(format!("Titel {k}"));
    let jahr = |j: i32| if j < 0 { format!("{} v.d.g.K.", -j) } else { format!("{j} n.d.g.K.") };
    tu(&Nachschlag { titel: &titel, jahr: &jahr })
}

// ---------- Wiki-Wettlauf ----------

#[test]
fn das_netz_kennt_nur_offene_verweise_im_haupttext() {
    let p = Probe::neu();
    p.mit(|w, _, wiki| {
        let n = &w.netz;
        assert!(n.fuehrt(&kennung(3), &kennung(4)));
        assert!(!n.fuehrt(&kennung(3), &kennung(15)), "ein geheimer Absatz ist kein Weg");
        assert!(!n.fuehrt(&kennung(3), &kennung(14)), "ein Beitrag auch nicht");
        assert!(!n.kennt("nachtburg1"));
        assert_eq!(n.kuerzester(&kennung(2), &kennung(8)).unwrap().len(), 7);
        assert!(n.kuerzester(&kennung(8), &kennung(2)).is_none());
        // Auch die Spielleitung sieht im Spiel nur, was alle sehen.
        let text = n.text(wiki, &kennung(3)).join("\n");
        assert!(text.contains(&kennung(4)) && text.contains("Wind und Regen") && text.contains("1003"), "{text}");
        for geheim in ["Abkürzung", "Nachtburg", "nachtburg1", "Beitrag", &kennung(14), &kennung(15)] {
            assert!(!text.contains(geheim), "{geheim}: {text}");
        }
        let anfang = n.anfang(wiki, &kennung(3), 60);
        assert!(anfang.starts_with("Wind und Regen") && anfang.chars().count() <= 62 && !anfang.contains('['), "{anfang}");
    });
    // Beim Spieler fehlt Geheimes ganz: dasselbe Bild.
    let offen = p.v.fuer(&Betrachter::Zuschauer);
    let (aufbau, medien) = (p.b.aufbau().unwrap(), p.b.medien_ordner());
    let (hier, dort) = (Wiki::neu(&p.v, &aufbau, &medien), Wiki::neu(&offen, &aufbau, &medien));
    let n = Netz::aus(&p.v, &offen);
    for i in 0..16 {
        assert_eq!(n.text(&hier, &kennung(i)), n.text(&dort, &kennung(i)));
    }
}

#[test]
fn jeder_spieltag_hat_mindestens_fuenf_stufen_und_kein_ziel_wiederholt_sich() {
    let p = Probe::neu();
    let mut plan = Tagesplan::default();
    p.pflege(&mut plan, HEUTE);
    assert!(plan.wettlauf.len() as i64 > VORRAT);
    p.mit(|w, _, _| {
        for (t, s) in &plan.wettlauf {
            assert!(w.netz.kuerzester(&s.start, &s.ziel).unwrap().len() as u32 > WEGLAENGE, "{t}");
        }
    });
    // Ziele gibt es ab Glied 5: elf Stück, dann beginnt es von vorn.
    let ziele: Vec<&String> = plan.wettlauf.values().map(|s| &s.ziel).collect();
    for runde in ziele.chunks(11) {
        assert_eq!(runde.iter().collect::<HashSet<_>>().len(), runde.len(), "{ziele:?}");
    }
    let vorher = plan.clone();
    p.pflege(&mut plan, HEUTE);
    assert_eq!(plan, vorher, "ein zweites Pflegen ändert nichts");
}

#[test]
fn wird_ein_weg_kuerzer_oder_unmoeglich_kommt_ein_anderer() {
    let mut p = Probe::neu();
    let mut plan = Tagesplan::default();
    p.pflege(&mut plan, HEUTE);
    let heute = plan.wettlauf[HEUTE].clone();
    // Glied 9 führt jetzt auch ans Ende, und Glied 2 führt nirgends mehr hin.
    p.schreibe("Glied 9", &kettenglied(9, &format!("Nah bei [Glied 15](artikel:{}).", kennung(15))));
    p.schreibe("Glied 2", &artikel(&kennung(2), "Glied 2", "welt", "Orte", "", LANG));
    p.pflege(&mut plan, HEUTE);
    p.mit(|w, _, _| {
        for (t, s) in plan.wettlauf.range(HEUTE.to_string()..) {
            let weg = w.netz.kuerzester(&s.start, &s.ziel).unwrap_or_else(|| panic!("{t}: kein Weg"));
            assert!(t == HEUTE || weg.len() as u32 > WEGLAENGE, "{t}");
        }
        // Heute bleibt, was sich noch spielen lässt.
        if w.netz.kuerzester(&heute.start, &heute.ziel).is_some() {
            assert_eq!(plan.wettlauf[HEUTE], heute);
        }
    });
}

fn strecke(p: &Probe, von: usize, bis: usize) -> Spielefassung {
    let mut plan = Tagesplan::default();
    plan.wettlauf.insert(HEUTE.into(), Strecke { start: kennung(von), ziel: kennung(bis) });
    p.fassung(&plan)
}

#[test]
fn jeder_klick_und_jedes_zurueck_ist_genau_eine_stufe() {
    let p = Probe::neu();
    let f = strecke(&p, 0, 5);
    let mut s = Bereichsstand::default();
    let zu = |i: usize| Schritt::Zu(kennung(i));
    let sicht = |s: &Bereichsstand| nach(|n| zuege::wettlauf(&f, s, HEUTE, n));
    assert_eq!((sicht(&s).lage, sicht(&s).zurueck), (Lage::Offen, false));
    assert!(s.laufe(&f, HEUTE, 0, &Schritt::Zurueck).is_err(), "am Start gibt es kein Zurück");
    assert!(s.laufe(&f, HEUTE, 0, &zu(5)).is_err(), "nur über Verweise");
    assert!(s.laufe(&f, HEUTE, 0, &zu(15)).is_err(), "auch nicht über geheime");
    s.laufe(&f, HEUTE, 0, &zu(1)).unwrap();
    s.laufe(&f, HEUTE, 0, &zu(1)).unwrap();
    assert_eq!(sicht(&s).stufen, 1, "ein doppelter Klick zählt einmal");
    s.laufe(&f, HEUTE, 1, &Schritt::Zurueck).unwrap();
    s.laufe(&f, HEUTE, 1, &Schritt::Zurueck).unwrap();
    let a = sicht(&s);
    assert_eq!((a.stufen, a.lage, a.hier.unwrap().kennung), (2, Lage::Angefangen, kennung(0)));
    assert!(a.kuerzester.is_empty());
    // Nach einem Neustart steht man an derselben Stelle, und nichts verrät die Länge.
    let mut s: Bereichsstand = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    for i in 1..=5 {
        let a = serde_json::to_value(sicht(&s)).unwrap();
        assert_eq!(a["kuerzester"], serde_json::json!([]));
        assert!(!a.to_string().contains(&kennung(i + 1)) || i >= 4);
        s.laufe(&f, HEUTE, i + 1, &zu(i)).unwrap();
    }
    let a = sicht(&s);
    // Sieben statt fünf Stufen.
    assert_eq!((a.lage, a.stufen, a.punkte, a.geloest, a.kuerzester.len()), (Lage::Fertig, 7, 8, true, 6));
    assert!(s.laufe(&f, HEUTE, 7, &zu(6)).is_err());
}

#[test]
fn aufgeben_und_hundert_stufen_beenden_ohne_punkte() {
    let p = Probe::neu();
    let f = strecke(&p, 0, 5);
    let sicht = |s: &Bereichsstand| nach(|n| zuege::wettlauf(&f, s, HEUTE, n));
    let mut s = Bereichsstand::default();
    s.laufe(&f, HEUTE, 0, &Schritt::Aufgeben).unwrap();
    let a = sicht(&s);
    assert_eq!((a.lage, a.stufen, a.punkte, a.geloest, a.aufgegeben, a.kuerzester.len()), (Lage::Fertig, 0, 0, false, true, 6));
    assert!(s.neue[HEUTE][&Spielart::Wettlauf].spiel.ganz, "zählt als gespielt");
    let mut s = Bereichsstand::default();
    for n in 0..zuege::STUFEN_HOECHSTENS {
        s.laufe(&f, HEUTE, n, &if n % 2 == 0 { Schritt::Zu(kennung(1)) } else { Schritt::Zurueck }).unwrap();
    }
    let a = sicht(&s);
    assert_eq!((a.lage, a.stufen, a.punkte, a.aufgegeben), (Lage::Fertig, 100, 0, false));
    // Mit 99 Stufen gibt das Ziel noch einen Punkt.
    let mut s = Bereichsstand::default();
    for n in 0..94 {
        s.laufe(&f, HEUTE, n, &if n % 2 == 0 { Schritt::Zu(kennung(1)) } else { Schritt::Zurueck }).unwrap();
    }
    for i in 1..=5 {
        s.laufe(&f, HEUTE, 93 + i, &Schritt::Zu(kennung(i))).unwrap();
    }
    assert_eq!((sicht(&s).punkte, sicht(&s).geloest), (1, true));
}

// ---------- Jahr schätzen ----------

fn karte(i: usize, art: &str) -> serde_json::Value {
    serde_json::json!({ "id": format!("k{i}"), "text": format!("Ort Nummer {i} entsteht."), "jahr": 1000 + i, "artikel": kennung(i), "art": art, "zitat": format!("Glied {i} wurde {} gegründet.", 1000 + i), "quelle": "egal" })
}

fn jahrdatei(tage: &[[usize; 5]], ersatz: &[usize]) -> serde_json::Value {
    let arten = ["gruendung", "krieg", "amt", "tod", "anderes"];
    let tage: Vec<_> = tage.iter().enumerate().map(|(n, t)| serde_json::json!({ "tag": n + 1, "karten": t.iter().enumerate().map(|(i, k)| karte(*k, arten[i])).collect::<Vec<_>>() })).collect();
    serde_json::json!({ "formatversion": 1, "spiel": "jahr_schaetzen", "tage": tage, "ersatz": ersatz.iter().map(|k| karte(*k, "gruendung")).collect::<Vec<_>>() })
}

#[test]
fn die_punkte_fuers_schaetzen_stimmen_auch_ueber_die_gruendung() {
    for (richtig, geschaetzt, punkte) in [
        (1224, 1224, 100),
        (1224, 1223, 96),
        (1224, 1234, 60),
        (1224, 1249, 0),
        (1100, 1099, 96),
        (1099, 1100, 99),
        (1099, 999, 0),
        (1, -1, 99),
        (-1, 1, 99),
        (-1, 2, 99),
        (-1, 3, 98),
        (-200, -100, 50),
        (-200, -199, 99),
        (-200, 1, 0),
        (-50, 50, 50),
        (1224, -99_999, 0),
    ] {
        assert_eq!(schaetzpunkte(richtig, geschaetzt), punkte, "{richtig} gegen {geschaetzt}");
    }
}

#[test]
fn fuenf_karten_je_ein_versuch_und_vorher_kein_jahr() {
    let p = Probe::neu();
    let mut plan = Tagesplan::default();
    let b = p.lies(&mut plan, &jahrdatei(&[[1, 2, 3, 4, 5]], &[6]));
    assert_eq!(b, Raetselbericht { jahr: Some(Einlesezahl { uebernommen: 6, zurueckgehalten: 0, schon_da: 0, tage: 1 }), vierer: None });
    let f = p.fassung(&plan);
    assert!(!serde_json::to_string(&f).unwrap().contains("zitat"), "Belege bleiben bei der Spielleitung");
    let mut s = Bereichsstand::default();
    let sicht = |s: &Bereichsstand| nach(|n| zuege::jahr(&f, s, HEUTE, n));
    for (jahr, davor) in [(None, Some(false)), (Some(0), Some(false)), (Some(1001), None)] {
        assert!(s.schaetze(&f, HEUTE, 0, jahr, davor).is_err());
    }
    assert!(s.neue.is_empty(), "eine unvollständige Antwort zählt nicht");
    for i in 0..5 {
        let klar = serde_json::to_string(&sicht(&s)).unwrap();
        assert!(!klar.contains(&(1001 + i).to_string()) && !klar.contains(&kennung(i + 1)), "{klar}");
        s.schaetze(&f, HEUTE, i, Some(1001), Some(false)).unwrap();
        s.schaetze(&f, HEUTE, i, Some(5), Some(true)).unwrap_or_default();
        assert_eq!(sicht(&s).beantwortet.len(), i + 1, "je Karte ein Versuch");
        // Ein anderes Gerät macht an derselben Stelle weiter.
        s = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    }
    let a = sicht(&s);
    assert_eq!((a.lage, a.punkte, a.frage), (Lage::Fertig, 100 + 99 + 98 + 97 + 96, None));
    assert!(a.beantwortet.iter().all(|k| k.text.is_some() && k.jahr.is_some() && k.artikel.is_some() && k.geschaetzt == "1001 n.d.g.K."));
}

#[test]
fn eine_karte_ohne_gueltigen_beleg_wird_ersetzt() {
    let mut p = Probe::neu();
    let mut plan = Tagesplan::default();
    p.lies(&mut plan, &jahrdatei(&[[1, 2, 3, 4, 5], [6, 7, 8, 9, 10]], &[11, 12]));
    // Der Satz zu Glied 2 heißt jetzt anders, Glied 7 ist nicht mehr für alle da.
    p.schreibe("Glied 2", &kettenglied(2, "").replace("wurde 1002 gegründet", "ist sehr alt"));
    p.schreibe("Glied 7", &kettenglied(7, "").replacen("sicht: alle", "sicht: spielleiter", 1));
    p.pflege(&mut plan, HEUTE);
    let orte = |t: &str| plan.jahr.tage[t].iter().map(|k| k.artikel.clone()).collect::<Vec<_>>();
    let (heute, morgen) = (orte(HEUTE), orte("2027-01-02"));
    assert!(!heute.contains(&kennung(2)) && !morgen.contains(&kennung(7)));
    assert_eq!((heute.len(), morgen.len()), (5, 5));
    for i in [1, 3, 4, 5] {
        assert!(heute.contains(&kennung(i)), "der Rest bleibt");
    }
}

#[test]
fn einlesen_verdoppelt_nichts_und_haelt_zurueck_was_nicht_stimmt() {
    let p = Probe::neu();
    let mut plan = Tagesplan::default();
    let eins = jahrdatei(&[[1, 2, 3, 4, 5]], &[6]);
    p.lies(&mut plan, &eins);
    let vorher = plan.clone();
    let b = p.lies(&mut plan, &eins).jahr.unwrap();
    assert_eq!((b.uebernommen, b.schon_da, b.tage), (0, 6, 0));
    assert_eq!(plan, vorher);
    // Eine Folgedatei hängt ihre Tage an.
    let b = p.lies(&mut plan, &jahrdatei(&[[7, 8, 9, 10, 11]], &[])).jahr.unwrap();
    assert_eq!((b.uebernommen, b.tage), (5, 1));
    assert_eq!(plan.jahr.tage.keys().collect::<Vec<_>>(), [HEUTE, "2027-01-02"]);
    let v = plan.vorrat(HEUTE);
    assert_eq!((v.jahr.tage, v.jahr.ersatz, v.jahr.bis.as_deref(), v.jahr.warnen), (2, 1, Some("2027-01-02"), true));
    assert!(!v.vierer.warnen && v.vierer.bis.is_none());

    let mut falsch = jahrdatei(&[], &[12, 13, 14, 15]);
    falsch["ersatz"][0]["text"] = "Im Jahr 1012 entsteht ein Ort.".into();
    falsch["ersatz"][1]["zitat"] = "Glied 13 wurde 1013 zerstört.".into();
    falsch["ersatz"][2]["text"] = "Die Nachtburg fällt.".into();
    falsch["ersatz"][3]["artikel"] = "nachtburg1".into();
    let b = p.lies(&mut plan, &falsch).jahr.unwrap();
    assert_eq!((b.uebernommen, b.zurueckgehalten), (0, 4));
    // Ein geheimer Absatz ist kein Beleg.
    let mut geheim = jahrdatei(&[], &[12]);
    geheim["ersatz"][0]["zitat"] = "Geheime Abkürzung nach Glied 15".into();
    assert_eq!(p.lies(&mut plan, &geheim).jahr.unwrap().zurueckgehalten, 1);
    for schlecht in ["{}", "kein json", r#"{"formatversion":2,"spiel":"jahr_schaetzen","tage":[]}"#, r#"{"formatversion":1,"spiel":"schach","tage":[]}"#] {
        assert!(Raetseldatei::lies(schlecht.as_bytes()).is_err());
    }
}

// ---------- Vierergruppen ----------

fn raetsel(tag: usize, von: usize) -> serde_json::Value {
    let gruppen: Vec<_> = (0..4)
        .map(|g| {
            let m: Vec<_> = (0..4)
                .map(|m| {
                    let i = (von + g * 4 + m) % 16;
                    // Eine Steckbriefzeile und ein Satz mit Hervorhebung.
                    let zitat = if m == 0 { "- Weitere Namen: Wegstück, Kettenteil".to_string() } else { format!("**Glied {i}** wurde {}", 1000 + i) };
                    serde_json::json!({ "artikel": kennung(i), "titel": format!("Glied {i}"), "zitat": zitat })
                })
                .collect();
            serde_json::json!({ "stufe": g + 1, "name": format!("Gruppe Nummer {g}"), "mitglieder": m })
        })
        .collect();
    serde_json::json!({ "tag": tag, "gruppen": gruppen })
}

fn vierdatei(tage: &[serde_json::Value], ersatz: &[serde_json::Value]) -> serde_json::Value {
    serde_json::json!({ "formatversion": 1, "spiel": "vierergruppen", "tage": tage, "ersatz": ersatz })
}

/// Die vier Felder einer Gruppe.
fn felder(f: &Spielefassung, g: usize) -> Vec<u8> {
    let r = f.mehr(HEUTE).unwrap().vierer.as_ref().unwrap();
    (0..16).filter(|n| r.mitglied(usize::from(*n)).unwrap().0 == g).collect()
}

fn vierfassung() -> (Probe, Tagesplan, Spielefassung) {
    let p = Probe::neu();
    let mut plan = Tagesplan::default();
    let b = p.lies(&mut plan, &vierdatei(&[raetsel(1, 0)], &[])).vierer.unwrap();
    assert_eq!((b.uebernommen, b.zurueckgehalten, b.tage), (1, 0, 1), "auch Steckbriefzeilen und Fettschrift belegen");
    let f = p.fassung(&plan);
    (p, plan, f)
}

#[test]
fn vier_gruppen_mit_fast_und_ohne_doppelte_fehler() {
    let (_p, _, f) = vierfassung();
    let mut s = Bereichsstand::default();
    let g: Vec<Vec<u8>> = (0..4).map(|i| felder(&f, i)).collect();
    let a = zuege::vierer(&f, &s, HEUTE);
    assert_eq!(a.felder.iter().map(|x| &x.titel).collect::<HashSet<_>>().len(), 16);
    assert!(!serde_json::to_string(&a).unwrap().contains("Gruppe Nummer") && !serde_json::to_string(&a).unwrap().contains("kette"), "nichts verrät die Gruppen");
    for falsch in [&g[0][..3], &[g[0][0], g[0][0], g[0][1], g[0][2]], &[0, 1, 2, 16]] {
        assert!(s.pruefe_vier(&f, HEUTE, falsch).is_err());
    }
    let fast = [g[0][0], g[0][1], g[0][2], g[1][0]];
    assert_eq!(s.pruefe_vier(&f, HEUTE, &fast).unwrap(), Pruefung::Fast);
    let gedreht = [g[1][0], g[0][2], g[0][1], g[0][0]];
    assert_eq!(s.pruefe_vier(&f, HEUTE, &gedreht).unwrap(), Pruefung::Schon);
    assert_eq!(zuege::vierer(&f, &s, HEUTE).fehler, 1);
    assert_eq!(s.pruefe_vier(&f, HEUTE, &[g[0][0], g[0][1], g[1][2], g[1][0]]).unwrap(), Pruefung::Falsch, "zwei und zwei ist nicht fast");
    for x in &g {
        assert_eq!(s.pruefe_vier(&f, HEUTE, x).unwrap(), Pruefung::Richtig);
    }
    let a = zuege::vierer(&f, &s, HEUTE);
    assert_eq!((a.lage, a.geloest, a.punkte, a.felder.len()), (Lage::Fertig, true, 6, 0));
}

#[test]
fn der_vierte_fehler_beendet_und_zeigt_die_loesung() {
    let (_p, _, f) = vierfassung();
    let mut s = Bereichsstand::default();
    let g: Vec<Vec<u8>> = (0..4).map(|i| felder(&f, i)).collect();
    s.pruefe_vier(&f, HEUTE, &g[2]).unwrap();
    for i in 0..4 {
        assert_eq!(zuege::vierer(&f, &s, HEUTE).gruppen.len(), 1);
        s.pruefe_vier(&f, HEUTE, &[g[0][i], g[1][0], g[1][1], g[3][0]]).unwrap();
    }
    let a = zuege::vierer(&f, &s, HEUTE);
    assert_eq!((a.lage, a.geloest, a.punkte, a.gruppen.len()), (Lage::Fertig, false, 1, 4));
    assert_eq!(a.gruppen.iter().filter(|g| g.gefunden).count(), 1);
    assert!(s.pruefe_vier(&f, HEUTE, &g[0]).is_err());
}

#[test]
fn ein_veraendertes_raetsel_wird_ganz_ersetzt() {
    let mut p = Probe::neu();
    let mut plan = Tagesplan::default();
    // Das zweite hat dieselben Artikel und gilt als bekannt.
    let b = p.lies(&mut plan, &vierdatei(&[raetsel(1, 0), raetsel(2, 1)], &[])).vierer.unwrap();
    assert_eq!((b.uebernommen, b.schon_da), (1, 1));
    let id = plan.vierer.tage[HEUTE].id.clone();
    p.pflege(&mut plan, HEUTE);
    assert_eq!(plan.vierer.tage[HEUTE].id, id);
    // Ohne Ersatz entfällt es, statt halb zu stimmen.
    p.schreibe("Glied 3", &kettenglied(3, "").replace("titel: Glied 3", "titel: Glied Drei"));
    p.pflege(&mut plan, HEUTE);
    assert!(plan.vierer.tage.is_empty());
    // Mit Ersatz kommt ein ganzes anderes, auch wenn schon jemand angefangen hat.
    let mut plan = Tagesplan::default();
    let gut = {
        let (q, mut x, _) = vierfassung();
        q.pflege(&mut x, HEUTE);
        x.vierer.tage[HEUTE].clone()
    };
    plan.vierer.tage.insert(HEUTE.into(), Viererraetsel { id: "alt".into(), ..gut.clone() });
    plan.vierer.tage.get_mut(HEUTE).unwrap().gruppen[0].mitglieder[1].zitat = "Gibt es nicht".into();
    plan.vierer.ersatz.push(gut.clone());
    Probe::neu().pflege(&mut plan, HEUTE);
    assert_eq!(plan.vierer.tage[HEUTE], gut);
}

// ---------- Ablage und Verträglichkeit ----------

#[test]
fn der_plan_liegt_daneben_und_zwei_geraete_verlieren_nichts() {
    let p = Probe::neu();
    let lies = |d: serde_json::Value| vec![Raetseldatei::lies(d.to_string().as_bytes()).unwrap()];
    p.mit(|w, s, _| {
        p.b.lies_raetsel_ein(lies(jahrdatei(&[[1, 2, 3, 4, 5]], &[])), w, HEUTE).unwrap();
        p.b.pflege_tagesspiele(w, s, &BTreeSet::new(), HEUTE).unwrap();
    });
    let pfad = p.b.ordner.join(PLANDATEI);
    let roh = fs::read(&pfad).unwrap();
    assert!(!String::from_utf8_lossy(&roh).contains("kette"), "verschlossen");
    let hier = p.b.tagesplan().unwrap();
    let mut dort = Tagesplan::default();
    p.lies(&mut dort, &jahrdatei(&[[6, 7, 8, 9, 10]], &[11]));
    assert!(vereine_plandatei(&pfad, &verschliesse(&dort, PLANDATEI), true).unwrap());
    let neu = p.b.tagesplan().unwrap();
    assert_eq!(neu.jahr.tage[HEUTE], hier.jahr.tage[HEUTE]);
    assert_eq!((neu.jahr.tage.len(), neu.jahr.ersatz.len(), neu.wettlauf), (2, 1, hier.wettlauf));
    assert!(!vereine_plandatei(&pfad, b"kaputt", true).unwrap());
    fs::write(&pfad, b"kaputt").unwrap();
    assert!(p.b.tagesplan().is_err());
    p.mit(|w, s, _| assert!(p.b.pflege_tagesspiele(w, s, &BTreeSet::new(), HEUTE).is_err()));
    assert_eq!(fs::read(&pfad).unwrap(), b"kaputt", "eine beschädigte Datei wird nie überschrieben");
}

/// Was eine App mit 0.6.24 liest: Zusätze überliest sie, unbekannte Spielarten
/// und Listen würden sie dagegen scheitern lassen.
#[test]
fn eine_app_mit_0_6_24_liest_alles_weiter() {
    #[derive(Deserialize, PartialEq, Eq, PartialOrd, Ord)]
    #[serde(rename_all = "lowercase")]
    enum AlteArt {
        Hoeher,
        Leicht,
        Mittel,
        Schwer,
        Zeitstrahl,
    }
    #[derive(Deserialize, PartialEq, Eq, PartialOrd, Ord)]
    #[serde(rename_all = "lowercase")]
    enum AlteListe {
        Kaiserle,
        Hoeher,
        Raten,
        Zeitstrahl,
    }
    #[derive(Deserialize)]
    struct AlterStand {
        #[serde(rename = "tage")]
        _tage: BTreeMap<String, BTreeMap<AlteArt, serde_json::Value>>,
    }
    #[derive(Deserialize)]
    struct AlteRanglisten {
        listen: BTreeMap<AlteListe, serde_json::Value>,
    }
    let (_p, _, f) = vierfassung();
    let mut s = Bereichsstand::default();
    s.pruefe_vier(&f, HEUTE, &felder(&f, 0)).unwrap();
    assert!(s.tage.is_empty());
    serde_json::from_slice::<AlterStand>(&serde_json::to_vec(&s).unwrap()).unwrap();

    use super::super::rangliste::{Liste, rechne, tafel};
    use crate::kaiserleliste::Ergebnisliste;
    let zeilen = ["vierer", "jahr", "wettlauf", "hoeher"].map(|art| serde_json::json!({ "bereich": "w", "art": art, "tag": "2026-12-31", "konto": "a", "zuege": 7, "geloest": true }));
    let e: Ergebnisliste = serde_json::from_value(serde_json::json!({ "formatversion": 1, "bis": HEUTE, "zeilen": zeilen })).unwrap();
    let r = rechne(&e, "w", &[("a".to_string(), "Anna".to_string())].into(), HEUTE).unwrap();
    for l in [Liste::Vierer, Liste::Jahr, Liste::Wettlauf, Liste::Hoeher] {
        assert_eq!(tafel(&r, l, "a", HEUTE).gesamt[0].wertung.punkte, 7);
    }
    let alt: AlteRanglisten = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
    assert_eq!(alt.listen.len(), 4);
    assert_eq!(fach("w", Spielart::Vierer), "w-vierer");
}

/// Ohne lesbaren Plan fehlen nur diese drei Spiele.
#[test]
fn ein_fehler_hier_nimmt_den_anderen_spielen_nichts() {
    let p = Probe::neu();
    fs::write(p.b.ordner.join(PLANDATEI), b"kaputt").unwrap();
    let daten = Datenordner::neu(p._ort.path().join("Daten"));
    p.mit(|w, s, _| {
        let f = daten.bereite_spiele_fuer(&p.b, s, Some(w), HEUTE).unwrap();
        assert!(f.mehr.ist_leer() && !f.tage.is_empty());
        fs::remove_file(p.b.ordner.join(PLANDATEI)).unwrap();
        let f = daten.bereite_spiele_fuer(&p.b, s, Some(w), HEUTE).unwrap();
        assert!(f.mehr(HEUTE).unwrap().wettlauf.is_some());
        let text = serde_json::to_string(&f).unwrap();
        assert!(!text.contains("nachtburg") && !text.contains("Nachtburg"));
    });
    let _ = Raetselplan::default();
}

/// Eine Probe an einer Kopie echter Artikel in einem neuen Arbeitsbereich, mit echten Rätseldateien. Sie
/// nennt nur Anzahlen, Größen und Zeiten.
#[test]
#[ignore = "braucht die Kopie einer Welt"]
fn probe_an_einer_kopie() {
    let wo = std::env::var("KAISERREICH_RAETSELPROBE").unwrap();
    let ort = tempfile::tempdir().unwrap();
    let b = Datenordner::neu(ort.path().join("Daten")).lege_arbeitsbereich_an("Probe", crate::datenordner::Art::Welt).unwrap();
    b.speichere_aufbau(&Aufbau::aus_toml(include_str!("../ki/messwelt/aufbau.toml")).unwrap()).unwrap();
    let ordner = b.artikel_ordner().join("Probe");
    fs::create_dir_all(&ordner).unwrap();
    for e in fs::read_dir(&wo).unwrap() {
        let e = e.unwrap();
        fs::copy(e.path(), ordner.join(e.file_name())).unwrap();
    }
    let mut v = Verzeichnis::neu(&b.artikel_ordner());
    v.aktualisiere().unwrap();
    let (aufbau, medien, offen) = (b.aufbau().unwrap(), b.medien_ordner(), v.fuer(&Betrachter::Zuschauer));
    let einst = Wikieinstellungen::default();
    let uhr = std::time::Instant::now();
    let _ = Netz::aus(&v, &offen);
    println!("Netz allein: {} ms", uhr.elapsed().as_millis());
    let uhr = std::time::Instant::now();
    let w = Welt::neu(&v, &offen, &aufbau, &medien, &einst);
    println!("Welt und Netz: {} ms, {} offene Artikel", uhr.elapsed().as_millis(), offen.eintraege().count());
    let mut plan = Tagesplan::default();
    for datei in std::env::var("KAISERREICH_RAETSELDATEIEN").unwrap_or_default().split(';').filter(|x| !x.is_empty()) {
        let d = Raetseldatei::lies(&fs::read(datei).unwrap()).unwrap();
        // Woran es liegt, nur mit Nummern.
        if let Inhalt::Vierer(v) = &d.0 {
            for (i, t) in v.tage.iter().chain(&v.ersatz).enumerate() {
                let alle: Vec<&Mitglied> = t.gruppen.iter().flat_map(|g| &g.mitglieder).collect();
                let titel = alle.iter().filter(|m| w.titel(&m.artikel) != Some(m.titel.as_str())).count();
                let beleg = alle.iter().filter(|m| !w.belegt(if m.beleg_artikel.is_empty() { &m.artikel } else { &m.beleg_artikel }, &m.zitat)).count();
                let geheim = t.gruppen.iter().filter(|g| w.nennt_geheimes(&g.name)).count();
                if titel + beleg + geheim > 0 {
                    println!("Rätsel {}: {titel} Titel, {beleg} Belege, {geheim} Gruppennamen", i + 1);
                }
            }
        }
        if let Inhalt::Jahr(j) = &d.0 {
            for (i, k) in j.tage.iter().flat_map(|t| &t.karten).chain(&j.ersatz).enumerate().filter(|(_, k)| !k.gilt(&w)) {
                println!("Karte {}: belegt {}, nennt Geheimes {}, {} Zeichen", i + 1, w.belegt(&k.artikel, &k.zitat), w.nennt_geheimes(&k.text), k.text.chars().count());
            }
        }
        println!("{:?}", plan.lies_ein(vec![d], &w, HEUTE));
    }
    println!("{:?}", plan.vorrat(HEUTE));
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let uhr = std::time::Instant::now();
    let s = stoff(&wiki, &offen, &aufbau);
    println!("Stoff wie in 0.6.24: {} ms, {} mit Gruppe", uhr.elapsed().as_millis(), s.values().filter(|x| x.gruppe.is_some()).count());
    let uhr = std::time::Instant::now();
    plan.pflege(&w, &s, &BTreeSet::new(), HEUTE);
    println!("Pflegen: {} ms, {} Wettläufe", uhr.elapsed().as_millis(), plan.wettlauf.len());
    let laengen: BTreeMap<usize, usize> = plan.wettlauf.values().map(|x| w.netz.kuerzester(&x.start, &x.ziel).unwrap().len() - 1).fold(BTreeMap::new(), |mut m, l| {
        *m.entry(l).or_default() += 1;
        m
    });
    println!("Weglängen: {laengen:?}");
    let m = plan.fassung(&w.netz, HEUTE);
    let roh = serde_json::to_vec(&m).unwrap();
    println!("Zusatz im Paket: {} KB, verschlossen {} KB", roh.len() / 1024, verschliesse(&m, "probe").len() / 1024);
}
