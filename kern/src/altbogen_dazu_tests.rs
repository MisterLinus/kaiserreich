//! Was seit 0.6.22 aus einem alten Bogen dazukommt, und das Auffrischen.
//! Alles erfunden.
use super::abgleich::{Abgleich, Auswahl, Lage, uebernimm, vergleiche};
use super::tests::{BLATT, mappe};
use super::*;
use crate::bogen::Abweichung;
use crate::regelwerk::tests::garten;

const MEHR: &[(&str, &str)] = &[
    ("E12", "Vorteil x2"),
    ("B20", "SKILLS"), ("B21", "Frühaufsteher: Gießt vor allen anderen"), ("B22", "Unkrautkenner: Erkennt jedes Kraut"),
    ("G20", "1. Artefakt"), ("H20", "Rostiger Schlüssel"), ("I20", "Öffnet jedes Gartentor"), ("G21", "2. Artfakt"), ("H21", "Glasauge"), ("I21", "Sieht im Nebel"),
    ("B30", "Rüstung/Kleidung/Waffen"), ("B31", "Lederschürze"), ("D31", "12% Rüstung"), ("B32", "Torschild vom Nachbarn"), ("D32", "8% Rüstung"), ("B33", "Gartenharke"), ("D33", "1W6* Kratzschaden"), ("B34", "Strohhut"),
    ("B36", "Ein loser Satz"),
    ("Q30", "WAFFEN"), ("Q31", "Name"), ("R31", "Dmg"), ("S31", "Reichweite"), ("T31", "ToHit"), ("Q32", "Gartenharke"), ("R32", "1W6 Kratzschaden"), ("S32", "5ft"), ("T32", "=9.2"),
    ("Q34", "Inventar"), ("Q35", "Bindfaden"), ("S35", "CONSUMABLES"), ("T35", "Menge"), ("U35", "Effekte"), ("Q36", "Laterne"), ("S36", "Dünger"), ("T36", "=5"), ("U36", "riecht"), ("Q37", "Eimerchen"), ("S37", "Dünger"), ("T37", "=5"), ("U37", "riecht nicht"),
    ("B40", "Rüstungswert"), ("C40", "=0.2"),
    ("B42", "Parade (PA)"), ("C42", "=8"),
    ("L42", "Parry & Dodge Counter:"), ("M42", "=2"),
    ("B50", "Dornenform"), ("C50", "Nur bei Regen"), ("B51", "Während man in der Form ist:"), ("D51", "+2 auf Kampfwerte"), ("D52", "Halber Manaverbrauch"), ("G52", "30 Nebelsaft / Tag"), ("D53", "+20ft Movement"), ("G53", "Kann klettern"),
    ("B54", "In der Form verfügbar:"), ("B55", "§1Dornenstoß:"), ("C55", "§11W8+3 Kratzschaden"), ("B56", "§2Nebelwand"), ("C56", "§25 NS / R"), ("D56", "§215ft Wand, 2W6+LVL Schaden, 1x/Runde"),
];

fn regeln() -> Regelwerk {
    let mut r = garten();
    let dazu: Vec<Eintrag> = serde_json::from_str(r#"[
      { "id": "pa", "liste": "wert", "gruppe": "kampfwert", "name": "Parade", "deckel": 12, "formel": [{ "von": "g2", "faktor": "8/9" }] },
      { "id": "ruestung", "liste": "wert", "gruppe": "sonstiges", "name": "Rüstungswert", "felder": { "Einheit": "%" } },
      { "id": "bewegung", "liste": "wert", "gruppe": "sonstiges", "name": "Bewegung", "formel": [{ "faktor": 30 }] },
      { "id": "nebel", "liste": "vorrat", "name": "Nebelsaft" },
      { "id": "t1", "liste": "schild", "name": "Torschild", "wirkungen": [{ "ziel": "ruestung", "art": "plus", "wert": 5 }, { "ziel": "pa", "art": "plus", "wert": 2 }] },
      { "id": "sk1", "liste": "skill", "name": "Frühaufsteher" }
    ]"#).unwrap();
    r.eintraege.extend(dazu);
    r
}

fn blatt() -> Vec<(&'static str, &'static str)> {
    [BLATT, MEHR].concat()
}

fn gelesen(r: &Regelwerk) -> Vorschau {
    lies(r, &mappe(&[("Werte", &blatt())]), "Tinka.xlsx").unwrap()
}

fn wert(r: &Regelwerk, b: &Bogen, id: &str) -> i64 {
    crate::rechner::rechne(r, b).wert(id).unwrap_or_else(|| panic!("{id} fehlt")).zahl
}

fn vorschlag(a: &Abgleich) -> Auswahl {
    a.bereiche.iter().flat_map(|b| &b.punkte).map(|p| (p.id.clone(), p.vorschlag.to_string())).collect()
}

#[test]
fn skills_und_vorteile_kommen_mit_und_nichts_zaehlt_doppelt() {
    let r = regeln();
    let v = gelesen(&r);
    let skills: Vec<_> = v.bogen.wahl.iter().filter(|w| w.art == "skill").map(|w| (w.vorlage.as_str(), w.name.as_str(), w.text.as_str())).collect();
    assert_eq!(skills, [("sk1", "", ""), ("", "Unkrautkenner", "Erkennt jedes Kraut")]);
    // Die Klasse gibt schon einen, der zweite kommt aus dem alten Bogen.
    assert_eq!(v.vorteile, [Altvorteil { probe: "p1".into(), wert: 2, feld: "E12".into() }]);
    let da: Vec<_> = v.bogen.abweichungen.iter().map(|a| (a.ziel.as_str(), a.art.as_str(), a.wert)).collect();
    assert_eq!(da, [("p1", "vorteil", Bruch::ganz(1))]);
    assert_eq!(crate::rechner::rechne(&r, &v.bogen).proben[0].vorteil, 2);
    for (t, n) in [("Vorteil", Some(1)), ("Vorteil x2", Some(2)), ("2x Nachteil", Some(-2)), ("nur bei Regen", None), ("", None)] {
        assert_eq!(super::dazu::vorteilswort(t), n, "{t}");
    }
}

#[test]
fn kleidung_waffen_und_artefakte_stehen_einmal_im_inventar() {
    let r = regeln();
    let v = gelesen(&r);
    let b = &v.bogen;
    let g = |n: &str| {
        let alle: Vec<_> = b.gegenstaende.iter().filter(|g| g.name == n).collect();
        assert_eq!(alle.len(), 1, "{n}");
        alle[0]
    };
    assert_eq!((g("Rostiger Schlüssel").ordner.as_str(), g("Rostiger Schlüssel").text.as_str(), g("Glasauge").angelegt), ("Artefakte", "Öffnet jedes Gartentor", true));
    // Die 20 % stehen als Zahl im Bogen. Schürze und Schild stecken darin.
    assert_eq!((g("Lederschürze").art.as_str(), g("Lederschürze").angelegt), ("ruestung", true));
    assert_eq!(wert(&r, b, "ruestung"), 20);
    let schild = g("Torschild vom Nachbarn");
    assert_eq!((schild.art.as_str(), schild.vorlage.as_str(), schild.wirkung[0].wert), ("schild", "t1", Bruch::ganz(3)));
    // Die alte Parade 8 stimmt ohne Schild, also kommt er obendrauf.
    assert_eq!((schild.regeln_obendrauf.as_slice(), wert(&r, b, "pa")), (["pa".to_string()].as_slice(), 10));
    // Die Harke steht in beiden Listen, der Stern heißt: Sie kann critten.
    let harke = g("Gartenharke");
    assert_eq!((harke.art.as_str(), harke.felder["Schaden"].as_str(), harke.text.as_str()), ("waffe", "1W6 Kratzschaden", "Kann critten"));
    // 9,2 liegt über der Obergrenze 8.
    assert_eq!(wert(&r, b, &format!("waffe:{}", harke.id)), 8);
    // Die Überschrift daneben steht eine Zeile tiefer, und zweimal Dünger sind zwei.
    let ordner = |o: &str| b.gegenstaende.iter().filter(|g| g.ordner == o).map(|g| (g.name.as_str(), g.text.as_str())).collect::<Vec<_>>();
    assert_eq!(ordner("Verbrauchsgüter"), [("Dünger", "riecht"), ("Dünger", "riecht nicht")]);
    assert!(["Bindfaden", "Laterne", "Eimerchen"].iter().all(|n| ordner("Inventar").iter().any(|x| x.0 == *n)));
    assert!(b.seiten.iter().any(|s| s.text.contains("Ein loser Satz")));
}

#[test]
fn eine_zweite_form_wird_eine_kachel() {
    let r = regeln();
    let v = gelesen(&r);
    let form = &v.bogen.seiten.iter().find(|s| s.art == "form").unwrap().stufen[0];
    assert_eq!((form.titel.as_str(), form.kosten_mal, form.nach_schlaf_voll.as_slice(), form.deckel_plus), ("Dornenform", Bruch::neu(1, 2), ["nebel".to_string()].as_slice(), 1));
    assert_eq!(form.text, "Nur bei Regen\nKann klettern");
    let werte: Vec<_> = form.wirkung.iter().map(|w| (w.ziel.as_str(), w.art.as_str(), w.wert, w.obendrauf)).collect();
    assert_eq!(werte, [("pa", "plus", Bruch::ganz(2), true), ("nebel", "setzt", Bruch::ganz(30), true), ("bewegung", "plus", Bruch::ganz(20), true)]);
    let f: Vec<_> = form.faehigkeiten.iter().map(|f| (f.name.as_str(), f.aktionsarten.join(","), f.felder.get("Schaden").map(String::as_str), f.felder.get("Reichweite").map(String::as_str))).collect();
    assert_eq!(f, [("Dornenstoß", "haupt".into(), Some("1W8+3"), None), ("Nebelwand", "neben".into(), Some("2W6+LVL"), Some("15 ft"))]);
    assert_eq!((form.faehigkeiten[1].kosten[0].vorrat.as_str(), form.faehigkeiten[1].kosten[0].menge, form.faehigkeiten[1].begrenzungen[0].je.as_str()), ("nebel", Bruch::ganz(5), "runde"));
    assert!(v.bogen.pruefliste.iter().any(|p| p.frage.contains("Obergrenze der Kampfwerte")));
    assert!(v.bogen.pruefliste.iter().any(|p| p.frage.contains("nicht auf 0")), "der Zähler für Paraden steht auf 2");
}

#[test]
fn auch_mit_dem_neuen_verschwindet_keine_zelle() {
    let r = regeln();
    let alles = format!("{}{}", serde_json::to_string(&gelesen(&r)).unwrap(), serde_json::to_string(&r).unwrap()).to_lowercase();
    for (o, i) in MEHR {
        let i = i.strip_prefix('§').map_or(*i, |r| &r[1..]).trim_start_matches('=').trim_end_matches(':');
        let bekannt = ["skills", "wählend", "artefakt", "artfakt", "während man", "in der form", "auf kampfwerte", "halber mana", "/ tag", "ft movement", "rüstung/", "0.2"].iter().any(|w| i.to_lowercase().contains(w));
        let da = i.split([' ', ',', '/', '(', ')']).map(|w| w.trim_matches(['*', ':', '.'])).filter(|w| !w.is_empty()).all(|w| alles.contains(&w.to_lowercase()));
        assert!(bekannt || da || super::listen::ist_beschriftung(i), "{o}: {i}");
    }
}

/// Ein Bogen, wie ihn eine ältere App eingelesen und jemand weitergeführt hat.
fn von_frueher(r: &Regelwerk) -> Bogen {
    let mut b = lies(r, &mappe(&[("Werte", BLATT)]), "Tinka.xlsx").unwrap().bogen;
    b.besitzer = "jemand".into();
    b.bild = "bild.webp".into();
    b.stil = "wald".into();
    b.kampagnen = vec!["garten/1".into()];
    b.uebernommen.iter_mut().find(|u| u.ziel == "g1").unwrap().zahl = Some(Bruch::ganz(8));
    b.gegenstaende.push(Gegenstand { id: "eigen1".into(), name: "Laternen".into(), text: "selbst gebaut".into(), anzahl: Bruch::ganz(1), ..Default::default() });
    b
}

#[test]
fn auffrischen_ergaenzt_und_ueberschreibt_nichts_still() {
    let r = regeln();
    let alt = von_frueher(&r);
    let v = gelesen(&r);
    let a = vergleiche(&r, &alt, &v);
    let punkt = |name: &str| a.bereiche.iter().flat_map(|b| &b.punkte).find(|p| p.name.contains(name)).unwrap_or_else(|| panic!("{name}: {:#?}", a.bereiche));
    // Von Hand geändert: beides steht da, und das Bisherige ist gewählt.
    let g = punkt("Geduld");
    assert_eq!((g.lage, g.bisher.as_str(), g.excel.as_str(), g.vorschlag), (Lage::Anders, "8", "7", "bisher"));
    assert_eq!((punkt("Laterne").lage, punkt("Laterne").vorschlag), (Lage::Aehnlich, "bisher"));
    assert_eq!((punkt("Rostiger Schlüssel").lage, punkt("Dornenform").lage), (Lage::Neu, Lage::Neu));
    assert_eq!((punkt("Unkraut jäten").bisher.as_str(), punkt("Unkraut jäten").excel.as_str()), ("Vorteil", "doppelter Vorteil"));

    // Nichts gewählt heißt nichts geändert.
    assert_eq!(uebernimm(&r, &alt, &v.bogen, &v.vorteile, &Auswahl::new()), alt);

    let neu = uebernimm(&r, &alt, &v.bogen, &v.vorteile, &vorschlag(&a));
    assert_eq!((&neu.id, &neu.name, &neu.besitzer, &neu.bild, &neu.stil, &neu.kampagnen), (&alt.id, &alt.name, &alt.besitzer, &alt.bild, &alt.stil, &alt.kampagnen));
    assert_eq!(wert(&r, &neu, "g1"), 8);
    assert!(alt.gegenstaende.iter().all(|g| neu.gegenstaende.contains(g)) && alt.faehigkeiten.iter().all(|f| neu.faehigkeiten.contains(f)) && alt.wahl.iter().all(|w| neu.wahl.contains(w)));
    assert!(!neu.gegenstaende.iter().any(|g| g.name == "Laterne"), "Ähnliches kommt nicht still doppelt");
    assert_eq!(crate::rechner::rechne(&r, &neu).proben[0].vorteil, 2);
    assert_eq!((wert(&r, &neu, "ruestung"), wert(&r, &neu, "pa")), (20, 10));
    // Jede Kennung gibt es nur einmal.
    let mut ids: Vec<_> = neu.gegenstaende.iter().map(|g| &g.id).chain(neu.faehigkeiten.iter().map(|f| &f.id)).chain(neu.pruefliste.iter().map(|p| &p.id)).collect();
    ids.sort();
    assert!(ids.windows(2).all(|w| w[0] != w[1]));

    // Beim zweiten Mal bleibt nur, worüber jemand anders entschieden hat.
    let nochmal = vergleiche(&r, &neu, &v);
    let offen: Vec<_> = nochmal.bereiche.iter().flat_map(|b| &b.punkte).map(|p| (p.name.as_str(), p.lage)).collect();
    assert_eq!(offen, [("Geduld", Lage::Anders), ("Laterne", Lage::Aehnlich)]);
}

#[test]
fn aus_excel_und_beide_tun_was_sie_sagen() {
    let r = regeln();
    let alt = von_frueher(&r);
    let v = gelesen(&r);
    let a = vergleiche(&r, &alt, &v);
    let mut wahl = vorschlag(&a);
    let id = |name: &str| a.bereiche.iter().flat_map(|b| &b.punkte).find(|p| p.name == name).unwrap().id.clone();
    wahl.insert(id("Geduld"), "excel".into());
    wahl.insert(id("Laterne"), "beide".into());
    let neu = uebernimm(&r, &alt, &v.bogen, &v.vorteile, &wahl);
    assert_eq!(wert(&r, &neu, "g1"), 7);
    assert!(["Laterne", "Laternen"].iter().all(|n| neu.gegenstaende.iter().any(|g| g.name == *n)));
    wahl.insert(id("Laterne"), "excel".into());
    let neu = uebernimm(&r, &alt, &v.bogen, &v.vorteile, &wahl);
    let l: Vec<_> = neu.gegenstaende.iter().filter(|g| g.name.starts_with("Latern")).map(|g| (g.id.as_str(), g.name.as_str())).collect();
    assert_eq!(l, [("eigen1", "Laterne")]);
}

/// Neue Boni wirken auch auf „bei Schlaf“ aus einem alten Bogen, ältere nicht:
/// Sonst stünde dort nach dem Update eine andere Zahl.
#[test]
fn boni_auf_den_schlaf_kommen_auf_die_alte_zahl() {
    let r = regeln();
    let mut alt = lies(&r, &mappe(&[("Werte", BLATT)]), "Tinka.xlsx").unwrap().bogen;
    let ab = |id: &str, obendrauf: bool, besonderheit: &str| Abweichung { id: id.into(), ziel: "regeneration_saft".into(), art: "plus".into(), wert: Bruch::ganz(10), obendrauf, besonderheit: besonderheit.into(), ..Default::default() };
    assert_eq!(wert(&r, &alt, "schlaf:saft"), 5);
    alt.abweichungen = vec![ab("a", false, "b")];
    assert_eq!(wert(&r, &alt, "schlaf:saft"), 5, "von früher");
    // 10 % von 31 sind 3,1.
    alt.abweichungen.push(ab("n", true, "neu"));
    assert_eq!(wert(&r, &alt, "schlaf:saft"), 8);
    alt.abweichungen.clear();
    alt.gegenstaende.push(Gegenstand { id: "decke".into(), name: "Decke".into(), angelegt: true, wirkung: vec![ab("d", true, "")], ..Default::default() });
    assert_eq!(wert(&r, &alt, "schlaf:saft"), 8);
    alt.gegenstaende.last_mut().unwrap().wirkung[0].obendrauf = false;
    assert_eq!(wert(&r, &alt, "schlaf:saft"), 5, "steckt schon drin");
}

#[test]
fn name_und_text_eines_zaubers_koennen_sich_widersprechen() {
    let mut r = regeln();
    r.eintraege.push(Eintrag { id: "e2".into(), liste: "element".into(), name: "Frost".into(), ..Default::default() });
    let blatt = [BLATT, &[("W1", "Zauber"), ("X1", "Mana"), ("Y1", "Wirkung"), ("W2", "§1Taukugel"), ("X2", "§1=8"), ("Y2", "§1Alles wird von Frost bedeckt"), ("W3", "§1Tauregen"), ("X3", "§1=8"), ("Y3", "§1Macht nass")]].concat();
    let b = lies(&r, &mappe(&[("Werte", &blatt)]), "Tinka.xlsx").unwrap().bogen;
    let frage = |n: &str| b.faehigkeiten.iter().find(|f| f.name == n).and_then(|f| b.pruefliste.iter().find(|p| p.zu == f.id)).map_or("", |p| p.frage.as_str());
    assert!(frage("Taukugel").contains("Der Name spricht für das Element „Tau“, der Text für „Frost“"), "{}", frage("Taukugel"));
    assert!(!frage("Tauregen").contains("Element"), "{}", frage("Tauregen"));
}

#[test]
fn farben_aus_dem_thema_zaehlen_wie_eigene() {
    let thema = super::listen::themenfarben(r#"<a:theme><a:clrScheme><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:accent6><a:srgbClr val="70AD47"/></a:accent6></a:clrScheme></a:theme>"#).unwrap();
    assert_eq!((thema[0].as_str(), thema[1].as_str(), thema[9].as_str()), ("FFFFFF", "000000", "70AD47"));
    let f = |farbe: &str| super::listen::formate(&format!(r#"<styleSheet><fills><fill><patternFill patternType="solid"><fgColor {farbe}/></patternFill></fill></fills><cellXfs><xf fillId="0"/></cellXfs></styleSheet>"#), &thema).unwrap()[0].slot;
    assert_eq!((f(r#"theme="9" tint="0.4""#), f(r#"theme="0""#), f(r#"theme="77""#)), (Some("neben"), None, None));
}
