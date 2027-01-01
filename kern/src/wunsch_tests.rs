use std::time::{Duration, Instant};

use super::*;

/// Erfundene Regeln: drei Grundwerte, Kauf bis 17, durch Level bis 18.
fn regeln() -> Regelwerk {
    serde_json::from_str(
        r#"{ "formatversion": 1, "id": "probe", "eintraege": [
        {"id":"mut","liste":"grundwert","name":"Mut"}, {"id":"witz","liste":"grundwert","name":"Witz"}, {"id":"takt","liste":"grundwert","name":"Takt"},
        {"id":"grundwert_start","liste":"zahl","name":"Start","formel":[{"faktor":"8"}]},
        {"id":"grundwert_hoechstens","liste":"zahl","name":"Höchstens","formel":[{"faktor":"18"}]},
        {"id":"grundwert_kauf_hoechstens","liste":"zahl","name":"Kauf","formel":[{"faktor":"17"}]},
        {"id":"kaufpunkte","liste":"zahl","name":"Punkte","formel":[{"faktor":"20"}]},
        {"id":"kosten_grundwert","liste":"zahl","name":"Kosten","tabelle":[{"ab":"0","wert":"1"},{"ab":"13","wert":"3"}]},
        {"id":"hoechstens_eigenschaft_gut","liste":"zahl","name":"Gute","formel":[{"faktor":"2"}]},
        {"id":"hoechstens_eigenschaft_schlecht","liste":"zahl","name":"Schlechte","formel":[{"faktor":"2"}]},
        {"id":"unterschied_eigenschaft_gut_schlecht","liste":"zahl","name":"Gleich viele","formel":[{"faktor":"0"}]},
        {"id":"moos","liste":"volk","name":"Moosling","wirkungen":[{"ziel":"mut","art":"setzt","wert":"12"}]},
        {"id":"koch","liste":"klasse","name":"Koch","wirkungen":[{"ziel":"mut","art":"plus","wert":"1","ab_level":3}]},
        {"id":"berg","liste":"herkunft","name":"Berg","wirkungen":[{"ziel":"mut","art":"plus","wert":"1"}]},
        {"id":"tal","liste":"herkunft","name":"Tal","wirkungen":[{"ziel":"witz","art":"plus","wert":"1"}]},
        {"id":"keck","liste":"eigenschaft","gruppe":"Gut","name":"Keck","wirkungen":[{"ziel":"mut","art":"plus","wert":"1"}]},
        {"id":"schlau","liste":"eigenschaft","gruppe":"Gut","name":"Schlau","wirkungen":[{"ziel":"witz","art":"plus","wert":"1"}]},
        {"id":"grob","liste":"eigenschaft","gruppe":"Schlecht","name":"Grob","schliesst_aus":["keck"],"wirkungen":[{"ziel":"takt","art":"plus","wert":"-1"}]},
        {"id":"traege","liste":"eigenschaft","gruppe":"Schlecht","name":"Träge","wirkungen":[{"ziel":"witz","art":"plus","wert":"-1"}]},
        {"id":"stufe6","liste":"stufe","name":"Sechs","wirkungen":[{"ziel":"wahl:grundwert","art":"plus","wert":"1","ab_level":6}]}
    ]}"#,
    )
    .unwrap()
}

fn bogen() -> Bogen {
    serde_json::from_str(r#"{"formatversion":1,"id":"benbenben","name":"Probe","wahl":[{"id":"a","art":"volk","vorlage":"moos"},{"id":"b","art":"klasse","vorlage":"koch"}]}"#).unwrap()
}

fn wunsch(l: &[(&str, i64)]) -> BTreeMap<String, i64> {
    l.iter().map(|(a, n)| ((*a).to_string(), *n)).collect()
}

fn sucht(r: &Regelwerk, b: &Bogen, ziel: u32, l: &[(&str, i64)]) -> Ergebnis {
    suche(r, b, ziel, &wunsch(l), &|| false)
}

/// G1: Der Weg liefert die Werte im echten Rechner, und der Prüfknopf findet nichts.
fn haelt(r: &Regelwerk, b: &Bogen, e: &Ergebnis, l: &[(&str, i64)]) {
    for w in &e.wege {
        let fertig = mit(&auf_level(b, e.ziel), w);
        let rechnung = crate::rechner::rechne(r, &fertig);
        for (id, n) in l {
            assert!(rechnung.wert(id).unwrap().zahl >= *n, "{id} {w:?}");
        }
        assert_eq!(schlimmes(r, &fertig), BTreeSet::new(), "{w:?}");
    }
}

#[test]
fn einfache_wuensche_gehen_ohne_eigenschaften() {
    let (r, b) = (regeln(), bogen());
    let l = [("mut", 13), ("witz", 12)];
    let e = sucht(&r, &b, 0, &l);
    let w = &e.wege[0];
    assert!(w.eigenschaften.is_empty() && e.wege.len() <= 3);
    haelt(&r, &b, &e, &l);
    let da = uebernimm(&r, &b, w);
    assert_eq!(da.grundwerte.iter().map(|p| p.punkte).sum::<i64>(), w.werte.iter().map(|x| x.punkte).sum::<i64>());
}

/// G3: 17 vor und 18 durch Aufstiege.
#[test]
fn die_grenzen_werden_eingehalten() {
    let (r, b) = (regeln(), bogen());
    let e = sucht(&r, &b, 0, &[("mut", 18)]);
    assert!(e.wege.is_empty() && e.offen.is_empty(), "{e:?}");
    assert_eq!(e.gruende, ["„Mut“ kommt auf Level 0 höchstens auf 17, gewünscht ist 18."]);
    assert_eq!(e.naechster.unwrap().werte[0].wert, 17);
    let e = sucht(&r, &b, 6, &[("mut", 18)]);
    haelt(&r, &b, &e, &[("mut", 18)]);
    assert!(!e.wege.is_empty());
    let e = sucht(&r, &b, 6, &[("mut", 19)]);
    assert!(e.wege.is_empty() && e.offen.is_empty(), "{e:?}");
}

/// G1 und G2 gegen stures Durchprobieren: Die Suche findet genau dann etwas,
/// wenn es etwas gibt.
#[test]
fn die_suche_stimmt_mit_allem_durchprobierten_ueberein() {
    let (r, b) = (regeln(), bogen());
    let sets: [&[&str]; 8] = [&[], &["keck", "traege"], &["schlau", "grob"], &["schlau", "traege"], &["keck", "schlau", "grob", "traege"], &["keck", "grob"], &["keck"], &["grob"]];
    let wuensche: Vec<[(&str, i64); 3]> = vec![[("mut", 16), ("witz", 14), ("takt", 9)], [("mut", 17), ("witz", 13), ("takt", 8)], [("mut", 17), ("witz", 15), ("takt", 8)], [("mut", 14), ("witz", 15), ("takt", 10)], [("mut", 15), ("witz", 16), ("takt", 8)], [("mut", 13), ("witz", 13), ("takt", 13)], [("mut", 18), ("witz", 12), ("takt", 12)]];
    for ziel in [0, 6] {
        let mut erreicht = vec![false; wuensche.len()];
        for herkunft in ["", "berg", "tal"] {
            for set in &sets {
                for wahl in if ziel == 6 { vec!["mut", "witz", "takt"] } else { vec![""] } {
                    for m in 0..=5 {
                        for n in 0..=9 {
                            for t in 0..=9 {
                                let w = Weg {
                                    ziel,
                                    herkunft: herkunft.into(),
                                    eigenschaften: set.iter().map(|x| (*x).to_string()).collect(),
                                    wahlen: if wahl.is_empty() { vec![] } else { vec![Levelwahl { level: 6, id: wahl.into(), minus: false }] },
                                    werte: [("mut", m), ("witz", n), ("takt", t)].map(|(id, p)| Wegwert { id: id.into(), punkte: p, wert: 0 }).to_vec(),
                                    kosten: 0,
                                };
                                let fertig = mit(&auf_level(&b, ziel), &w);
                                let l = Lauf::neu(&r, &fertig);
                                if l.budgets().0.iter().any(|x| x.ausgegeben > x.hat) {
                                    continue;
                                }
                                let rechnung = crate::rechner::rechne(&r, &fertig);
                                let trifft: Vec<usize> = (0..wuensche.len()).filter(|i| !erreicht[*i] && wuensche[*i].iter().all(|(id, n)| rechnung.wert(id).unwrap().zahl >= *n)).collect();
                                if !trifft.is_empty() && schlimmes(&r, &fertig).is_empty() {
                                    trifft.into_iter().for_each(|i| erreicht[i] = true);
                                }
                            }
                        }
                    }
                }
            }
        }
        for (l, geht) in wuensche.iter().zip(erreicht) {
            let e = sucht(&r, &b, ziel, l);
            assert_eq!(!e.wege.is_empty(), geht, "Level {ziel}, {l:?}: {e:?}");
            assert!(geht || e.offen.is_empty() && !e.gruende.is_empty(), "{e:?}");
            haelt(&r, &b, &e, l);
        }
    }
}

#[test]
fn vorhandenes_bleibt_und_spaeteres_wird_nicht_uebernommen() {
    let r = regeln();
    let mut b = bogen();
    b.wahl.push(Wahl { id: "c".into(), art: "herkunft".into(), vorlage: "tal".into(), ..Default::default() });
    b.grundwerte.push(Punkte { id: "takt".into(), punkte: 4, ..Default::default() });
    let e = sucht(&r, &b, 6, &[("mut", 18)]);
    let w = e.wege.iter().find(|w| !w.wahlen.is_empty()).unwrap();
    assert!(w.herkunft.is_empty());
    let da = uebernimm(&r, &b, w);
    assert!(da.aufstiege.iter().all(|a| a.level == 0), "ein späteres Level kommt nicht dazu");
    assert!(da.wahl.iter().any(|x| x.vorlage == "tal"));
    assert!(Lauf::neu(&r, &da).budgets().0.iter().all(|x| x.ausgegeben <= x.hat));
    assert!(!schlimmes(&r, &da).iter().any(|_| true));
}

/// G4: Andere Zahlen in den Regeln der Kampagne zählen.
#[test]
fn eigene_regeln_der_kampagne_zaehlen() {
    let mut r = regeln();
    let b = bogen();
    assert!(!sucht(&r, &b, 0, &[("mut", 17)]).wege.is_empty());
    r.eintraege.iter_mut().find(|e| e.id == "grundwert_kauf_hoechstens").unwrap().formel[0].faktor = Bruch::ganz(15);
    assert!(sucht(&r, &b, 0, &[("mut", 16)]).wege.is_empty());
}

/// G2: Wer abbricht oder keine Klasse hat, liest kein „nicht möglich“.
#[test]
fn ohne_vollstaendige_suche_bleibt_etwas_offen() {
    let (r, b) = (regeln(), bogen());
    assert!(!suche(&r, &b, 0, &wunsch(&[("mut", 30)]), &|| true).offen.is_empty());
    let mut leer = bogen();
    leer.wahl.clear();
    assert!(!sucht(&r, &leer, 0, &[("mut", 12)]).offen.is_empty());
    assert!(!sucht(&r, &b, 0, &[]).offen.is_empty());
}

/// G5 an echten Regeln: `WUNSCH_REGELN` nennt die Datei. Ausgegeben werden nur Zahlen.
#[test]
#[ignore = "braucht eine Regeldatei"]
fn zeit_an_echten_regeln() {
    let r: Regelwerk = serde_json::from_str(&std::fs::read_to_string(std::env::var("WUNSCH_REGELN").unwrap()).unwrap()).unwrap();
    let ids: Vec<String> = r.liste("grundwert").map(|e| e.id.clone()).collect();
    for (i, v) in r.liste("volk").filter(|e| e.ist_waehlbar()).enumerate().step_by(4) {
        let klassen: Vec<&Eintrag> = r.liste("klasse").filter(|e| e.ist_waehlbar()).collect();
        let k = klassen[i % klassen.len()];
        let mut b = bogen();
        b.wahl = [("volk", v), ("klasse", k)].iter().map(|(a, e)| Wahl { id: (*a).into(), art: (*a).into(), vorlage: e.id.clone(), ..Default::default() }).collect();
        for (ziel, werte) in [(0, [12, 12, 12, 12, 12, 12]), (0, [17, 15, 14, 10, 10, 10]), (6, [16, 14, 14, 12, 12, 10]), (20, [18, 18, 14, 12, 12, 12]), (20, [16, 16, 14, 14, 12, 12])] {
            let l: BTreeMap<String, i64> = ids.iter().cloned().zip(werte).collect();
            let t = Instant::now();
            let e = suche(&r, &b, ziel, &l, &|| t.elapsed() > Duration::from_secs(30));
            println!("Volk {i} Level {ziel} {werte:?}: {} Wege, {} ms, offen {:?}, Gründe {:?}", e.wege.len(), t.elapsed().as_millis(), e.offen.len(), e.gruende.len());
        }
    }
}
