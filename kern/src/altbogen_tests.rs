//! Alles erfunden: eine kleine Tabelle, wie sie jemand von Hand gebaut hat.
use std::io::Write;

use super::*;
use crate::bogen::{Abweichung, Begrenzung, Kosten};
use crate::regelwerk::tests::garten;

/// Zellen als `(Feld, Inhalt)`. `=` davor ist eine Zahl, `!` ein Fehler, `§3`
/// ganz vorn die Vorlage 3 aus [`FORMATE`], `A1:B1` als Feld verbindet.
pub(super) fn mappe(blaetter: &[(&str, &[(&str, &str)])]) -> Vec<u8> {
    let mut texte: Vec<String> = Vec::new();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let schreibe = |zip: &mut zip::ZipWriter<Cursor<Vec<u8>>>, name: &str, inhalt: &str| {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(inhalt.as_bytes()).unwrap();
    };
    let flucht = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;");
    let (mut liste, mut wege) = (String::new(), String::new());
    for (i, (name, zellen)) in blaetter.iter().enumerate() {
        liste += &format!(r#"<sheet name="{}" sheetId="{i}" r:id="rId{i}"/>"#, flucht(name));
        wege += &format!(r#"<Relationship Id="rId{i}" Target="worksheets/sheet{i}.xml"/>"#);
        let mut x = String::new();
        let mut verbunden = String::new();
        for (feld, inhalt) in *zellen {
            let (vorlage, inhalt) = inhalt.strip_prefix('§').map_or(("0", *inhalt), |r| r.split_at(1));
            let ganz = feld;
            let feld = feld.split(':').next().unwrap();
            if *ganz != feld {
                verbunden += &format!(r#"<mergeCell ref="{ganz}"/>"#);
            }
            x += &if let Some(z) = inhalt.strip_prefix('=') {
                format!(r#"<c r="{feld}" s="{vorlage}"><f>1+1</f><v>{z}</v></c>"#)
            } else if inhalt.starts_with('!') {
                format!(r##"<c r="{feld}" s="{vorlage}" t="e"><v>#VALUE!</v></c>"##)
            } else {
                texte.push(format!("<si><r><t>{}</t></r><rPh><t>laut</t></rPh></si>", flucht(inhalt)));
                format!(r#"<c r="{feld}" s="{vorlage}" t="s"><v>{}</v></c>"#, texte.len() - 1)
            };
        }
        schreibe(&mut zip, &format!("xl/worksheets/sheet{i}.xml"), &format!("<worksheet><sheetData><row>{x}</row></sheetData><mergeCells>{verbunden}</mergeCells></worksheet>"));
    }
    schreibe(&mut zip, "xl/workbook.xml", &format!(r#"<workbook xmlns:r="r"><sheets>{liste}</sheets></workbook>"#));
    schreibe(&mut zip, "xl/_rels/workbook.xml.rels", &format!("<Relationships>{wege}</Relationships>"));
    schreibe(&mut zip, "xl/styles.xml", FORMATE);
    schreibe(&mut zip, "xl/sharedStrings.xml", &format!("<sst>{}</sst>", texte.concat()));
    zip.finish().unwrap().into_inner()
}

/// 1 rot, 2 grün, 3 violett, 4 blau, 5 durchgestrichen, 6 ein Datum, 7 blass.
const FORMATE: &str = r#"<styleSheet><numFmts><numFmt numFmtId="164" formatCode="d/m"/><numFmt numFmtId="165" formatCode="[Red]0.0&quot;d m&quot;"/></numFmts>
<fonts><font><sz val="10"/></font><font><strike/></font><font><strike val="0"/></font></fonts>
<fills><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFE06666"/><bgColor rgb="FF93C47D"/></patternFill></fill>
<fill><patternFill patternType="solid"><fgColor rgb="FF93C47D"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FF8E7CC3"/></patternFill></fill>
<fill><patternFill patternType="solid"><fgColor rgb="FF6D9EEB"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFF4CCCC"/></patternFill></fill></fills>
<cellStyleXfs><xf fillId="1"/></cellStyleXfs>
<cellXfs><xf numFmtId="165" fontId="2" fillId="0"/><xf fillId="1"/><xf fillId="2"/><xf fillId="3"/><xf fillId="4"/><xf fontId="1"/><xf numFmtId="164"/><xf fillId="5"/></cellXfs></styleSheet>"#;

pub(super) const BLATT: &[(&str, &str)] = &[
    ("B3", "Name:"), ("C3", "Tinka & Söhne"), ("D3", "Max Saft"), ("E3", "=31"), ("G3", "Geduld (GD)"), ("H3", "=7.0"),
    ("B4", "Rasse:"), ("C4", "Wurzelvolk"), ("D4", "Aktuelles Saft"), ("E4", "=12"), ("G4", "Schwung"), ("H4", "=9"),
    ("B5", "Klasse:"), ("C5", "Gärtner – Rosengärtner"), ("D5", "Saft bei Schlaf"), ("E5", "=5"), ("G5", "Witz"), ("H5", "!"),
    ("B6", "Nebenklasse:"), ("C6", "Laubbläser"), ("I6", "Hieb"), ("J6", "=16.0"),
    ("B7", "Level:"), ("C7", "=3"), ("I7", "Angriff (ATW)"), ("J7", "14(16) mit Schwung"),
    ("B8", "Spürsinn"),
    ("B11", "Draußen"), ("C11", "Proben"), ("D11", "Punkte"), ("E11", "Notizen"),
    ("B12", "Unkraut jäten"), ("C12", "GD | GD | SW"), ("D12", "=6"),
    ("B13", "Laub harken"), ("C13", "GD | GD | SW"),
    ("G11", "Eigenschaften / Origin"), ("G12", "Origin: Vom Hof"), ("H12", "Zäh (positiv)"),
    ("Q3", "Geübte Waffen:"), ("R3", "Harke, Rechen (breit, alt)"),
    ("Q5", "Inventar"), ("Q6", "Eimer"), ("R6", "=2"),
    ("Q9", "Kampfkunst"), ("R9", "Typ"), ("S9", "Effekt"),
    ("Q10", "Rundumschlag"), ("R10", "Frei"), ("S10", "Trifft alle"),
];

#[test]
fn ein_alter_bogen_kommt_mit_genau_seinen_zahlen_an() {
    let r = garten();
    let v = lies(&r, &mappe(&[("Regeln", &[("A1", "Geduld")]), ("Werte", BLATT)]), "Tinka.xlsx").unwrap();
    assert_eq!((v.blatt.as_str(), v.andere_blaetter.as_slice()), ("Werte", ["Regeln".to_string()].as_slice()));
    let b = &v.bogen;
    assert_eq!(b.name, "Tinka & Söhne");
    let e = crate::rechner::rechne(&r, b);
    let wert = |id: &str| e.wert(id).map(|w| (w.zahl, w.uebernommen));
    assert_eq!(e.level, 3);
    assert_eq!(wert("g1"), Some((7, true)));
    assert_eq!(wert("g2"), Some((9, true)));
    // Über dem Deckel: Es gilt, was dastand.
    assert_eq!(wert("hieb"), Some((16, true)));
    assert_eq!(wert("saft"), Some((31, true)));
    assert_eq!(wert("schlaf:saft"), Some((5, true)));
    assert_eq!(wert("waffe:altwaffe"), Some((14, true)));
    assert_eq!(b.vorraete[0].aktuell, Some(Bruch::ganz(12)));
    assert_eq!(e.proben[0].punkte, 6);
    let wahl: Vec<_> = b.wahl.iter().map(|w| (w.art.as_str(), w.vorlage.as_str(), w.name.as_str())).collect();
    assert_eq!(wahl, [("volk", "v1", ""), ("unterklasse", "u1", ""), ("nebenunterklasse", "", "Laubbläser"), ("geuebt", "w1", ""), ("geuebt", "", "Rechen (breit, alt)"), ("herkunft", "h1", ""), ("eigenschaft", "", "Zäh (positiv)")]);
    assert_eq!((b.faehigkeiten[0].name.as_str(), b.faehigkeiten[0].text.as_str()), ("Rundumschlag", "Frei: Trifft alle"));
    // Was nicht klar ist, steht da, statt geraten zu werden.
    let unklar: Vec<_> = v.unklar.iter().map(|z| z.name.as_str()).collect();
    for n in ["Laubbläser", "Witz", "Spürsinn", "Laub harken", "Zäh (positiv)"] {
        assert!(unklar.contains(&n), "{n}: {unklar:?}");
    }
    assert!(b.pruefliste.iter().any(|p| p.zu == b.faehigkeiten[0].id && p.frage.contains("noch keine Aktionsart")));
    assert!(b.uebernommen.iter().all(|u| u.quelle.starts_with("Tinka.xlsx, Feld ")));
}

#[test]
fn eine_unterklasse_steht_hinter_jedem_strich() {
    for t in ["Gärtner – Rosengärtner", "Gärtner - Rosengärtner", "Rosengärtner"] {
        let zellen = [BLATT, &[("A20", "x")]].concat().into_iter().map(|(o, i)| (o, if o == "C5" { t } else { i })).collect::<Vec<_>>();
        let b = lies(&garten(), &mappe(&[("Werte", &zellen)]), "Tinka.xlsx").unwrap().bogen;
        assert!(b.wahl.iter().any(|w| w.art == "unterklasse" && w.vorlage == "u1"), "{t}");
    }
}

/// Neben den Zahlen: Zauber, Dinge, Schutz, Geld und eigene Seiten.
const DAZU: &[(&str, &str)] = &[
    ("B1", "Geduld"), ("B2", "Schwung"), ("B3", "Witz"),
    ("B4", "Klasse:"), ("C4", "Rosengärtner"), ("D4", "Resistenz 1"), ("E4", "Hagel/Frost"), ("D5", "Immunität 2"), ("D6", "Schwäche"), ("E6", "Zugluft"),
    ("H1", "Zauber"), ("I1", "Mana"), ("J1", "Wirkung"),
    ("H2", "§1Tautropfen:"), ("I2", "§1=8"), ("J2", "§1Macht nass"),
    ("H3", "§2Leises Rauschen"), ("I3", "§28 / 4 / 3"), ("J3", "§2Wie Morgentau"),
    ("H4", "§3Glitzern"), ("I4", "§6=46147"), ("J4", "§32W6+2 Tauschaden"),
    ("J5", "hält zwei Runden"),
    ("H6", "Ohne Farbe"), ("I6", "2 Saft"), ("J6", "Nichts Besonderes"),
    ("H7", "§5Verblüht"), ("I7", "X Mana"), ("J7", "Tau"),
    ("H9", "§1Harkenhieb"), ("I9", "§13W10+LVL"), ("J9", "§1Trifft hart"),
    ("H10", "§4Welken"), ("I10", "§45 Mana"), ("J10", "§4Lässt Tau trocknen"),
    ("M1", "Invenntar"), ("O1", "Menge"), ("P1", "Effekte"), ("Q1", "WAFFEN"),
    ("M2", "3x Eimer"), ("P2", "Rostig"), ("M3", "Samen"), ("O3", "=0"), ("P4", "aus dem Vorjahr"), ("N5", "2x Schnur"),
    ("Q2", "Name"), ("R2", "Dmg"), ("S2", "Reichweite"), ("T2", "ToHit"), ("Q3", "Spaten"), ("R3", "1W6"), ("S3", "5ft"), ("T3", "=14"),
    ("M7", "§7Kork"), ("N7", "Knopf"), ("M8", "=2"), ("N8", "=30"),
    ("V1:W1", "Alter Zettel"), ("X1", "daneben"), ("V2", "darunter"), ("V9", "§5weit weg"),
];

#[test]
fn zauber_inventar_und_notizen_kommen_vollstaendig_mit() {
    let mut r = garten();
    let dazu = |liste: &str, id: &str, name: &str| Eintrag { id: id.into(), liste: liste.into(), name: name.into(), ..Default::default() };
    r.eintraege.extend([dazu("vorrat", "mana", "Mana"), dazu("muenze", "kork", "Kork"), dazu("muenze", "knopf", "Knopf"), dazu("element", "rest", "Rest")]);
    r.eintraege.last_mut().unwrap().felder = [("Freitext".to_string(), "ja".to_string()), (listen::STICHWORTE.to_string(), "Rausch, Welk".to_string())].into();
    let blaetter: &[(&str, &[(&str, &str)])] = &[("Werte", DAZU), ("Mein Garten", &[("A1", "Beet eins"), ("B1", "Rüben"), ("A3", "Beet zwei")]), ("Kopie von Kampfregeln", &[("A1", "Lang")])];
    let v = lies(&r, &mappe(blaetter), "Tinka.xlsx").unwrap();
    let b = &v.bogen;
    let f = |n: &str| b.faehigkeiten.iter().find(|f| f.name == n).unwrap_or_else(|| panic!("{n} fehlt"));
    let frage = |n: &str| b.pruefliste.iter().find(|p| p.zu == f(n).id).map_or("", |p| p.frage.as_str());
    let kurz = |n: &str| (f(n).art.as_str(), f(n).aktionsarten.join(","), f(n).kosten.first().map(|k| (k.vorrat.as_str(), k.menge)), f(n).element.as_str());
    // Sicher ist, was Farbe, einen Preis und ein klares Element hat.
    assert_eq!(kurz("Tautropfen"), ("zauber", "haupt".into(), Some(("mana", Bruch::ganz(8))), "e1"));
    assert_eq!(frage("Tautropfen"), "");
    assert_eq!(kurz("Leises Rauschen"), ("zauber", "neben".into(), Some(("mana", Bruch::ganz(8))), "rest"));
    assert_eq!(f("Leises Rauschen").felder["Elementname"], "Rausch");
    assert!(frage("Leises Rauschen").contains("Mehrere Preise: 8 / 4 / 3"));
    // Aus „5/5“ hatte Excel den fünften Mai gemacht.
    assert_eq!(kurz("Glitzern"), ("zauber", "schnell".into(), None, "e1"));
    assert!(frage("Glitzern").contains("„5/5“ hat Excel als Datum gelesen"));
    assert!(f("Glitzern").text.contains("hält zwei Runden") && f("Glitzern").text.contains("Kosten im alten Bogen: 5/5"));
    assert_eq!(kurz("Ohne Farbe"), ("zauber", "haupt".into(), Some(("saft", Bruch::ganz(2))), ""));
    assert!(frage("Ohne Farbe").contains("nur geraten") && frage("Ohne Farbe").contains("Kein Element erkannt"));
    assert!(frage("Verblüht").contains("Durchgestrichen") && frage("Verblüht").contains("„X Mana“"));
    // Ein Schaden ist kein Preis.
    assert_eq!((kurz("Harkenhieb").0, f("Harkenhieb").felder["Schaden"].as_str()), ("eigen", "3W10+LVL"));
    assert_eq!(kurz("Welken"), ("zauber", "reaktiv".into(), Some(("mana", Bruch::ganz(5))), "rest"));

    let g: Vec<_> = b.gegenstaende.iter().map(|g| (g.ordner.as_str(), g.name.as_str(), g.anzahl, g.text.as_str())).collect();
    assert_eq!(
        g,
        [
            ("Inventar", "Eimer", Bruch::ganz(3), "Rostig"),
            ("Inventar", "Samen", Bruch::NULL, "Menge: 0\naus dem Vorjahr"),
            ("Inventar", "Schnur", Bruch::ganz(2), ""),
            ("Waffen", "Spaten", Bruch::ganz(1), ""),
        ]
    );
    assert_eq!((b.gegenstaende[3].felder["Schaden"].as_str(), b.gegenstaende[3].felder["Reichweite"].as_str(), b.gegenstaende[3].angelegt), ("1W6", "5ft", true));
    let s: Vec<_> = b.schutz.iter().map(|s| (s.art.as_str(), s.name.as_str())).collect();
    assert_eq!(s, [("resistenz", "Hagel"), ("resistenz", "Frost"), ("schwaeche", "Zugluft")]);
    let geld: Vec<_> = b.vorraete.iter().map(|v| (v.id.as_str(), v.aktuell)).collect();
    assert_eq!(geld, [("geld:knopf", Some(Bruch::ganz(30))), ("geld:kork", Some(Bruch::ganz(2)))]);

    assert_eq!(v.andere_blaetter, ["Kopie von Kampfregeln"]);
    let seiten: Vec<_> = b.seiten.iter().map(|s| (s.titel.as_str(), s.text.as_str(), s.mappe == b.mappen[0].id)).collect();
    assert_eq!(seiten[1], ("Mein Garten", "Beet eins | Rüben\n\nBeet zwei", true));
    assert_eq!((seiten[0].0, seiten.len()), ("Nicht zugeordnet", 2));
    assert!(seiten[0].1.contains("Alter Zettel | daneben\ndarunter\n\nweit weg (durchgestrichen)"), "{}", seiten[0].1);
}

/// Kennt die Sammlung den Zauber, hilft sie aus. Was im Bogen steht, gilt weiter.
#[test]
fn die_sammlung_hilft_beim_einlesen_und_ueberschreibt_nichts() {
    let mut r = garten();
    r.eintraege.push(Eintrag { id: "mana".into(), liste: "vorrat".into(), name: "Mana".into(), ..Default::default() });
    let mut z = |id: &str, name: &str, slot: &str, menge| {
        r.eintraege.push(Eintrag { id: id.into(), liste: "zauber".into(), name: name.into(), element: "rest".into(), aktionsarten: vec![slot.into()], kosten: vec![Kosten { vorrat: "mana".into(), menge: Bruch::ganz(menge), ..Default::default() }], begrenzungen: vec![Begrenzung { je: "tag".into(), anzahl: 1, ..Default::default() }], felder: [("Elementname".to_string(), "Tau".to_string())].into(), ..Default::default() });
    };
    z("z1", "Tautropfen", "neben", 5);
    z("z2", "Leises Rauschen", "neben", 8);
    z("z3", "Glitzern", "schnell", 7);
    let b = lies(&r, &mappe(&[("Werte", DAZU)]), "Tinka.xlsx").unwrap().bogen;
    let f = |n: &str| b.faehigkeiten.iter().find(|f| f.name == n).unwrap();
    let frage = |n: &str| b.pruefliste.iter().find(|p| p.zu == f(n).id).map_or("", |p| p.frage.as_str());
    assert_eq!((f("Tautropfen").aktionsarten.join(","), f("Tautropfen").kosten[0].menge), ("haupt".into(), Bruch::ganz(8)));
    assert_eq!(frage("Tautropfen"), "In den Regeln steht Nebenaktion. In den Regeln kostet er 5.");
    // Der höchste der drei Preise ist der aus der Sammlung, mehr ist nicht zu fragen.
    assert_eq!(frage("Leises Rauschen"), "");
    assert_eq!((f("Leises Rauschen").element.as_str(), f("Leises Rauschen").felder["Elementname"].as_str(), f("Leises Rauschen").begrenzungen.len()), ("rest", "Tau", 1));
    assert_eq!(f("Glitzern").kosten[0].menge, Bruch::ganz(7));
    assert!(frage("Glitzern").contains("Preis aus den Regeln"));
}

/// Jede Zelle der Datei taucht irgendwo wieder auf.
#[test]
fn keine_zelle_verschwindet() {
    let r = garten();
    for blatt in [BLATT, DAZU] {
        let v = lies(&r, &mappe(&[("Werte", blatt)]), "Tinka.xlsx").unwrap();
        // Beschriftungen aus den Regeln stehen im Bogen als deren Kennung.
        let alles = format!("{}{} gd sw atw origin", serde_json::to_string(&v).unwrap(), serde_json::to_string(&r).unwrap()).to_lowercase();
        for (o, i) in blatt {
            let i = i.strip_prefix('§').map_or(*i, |r| &r[1..]).trim_start_matches('=').trim_start_matches("3x ").trim_start_matches("2x ").trim_end_matches(':');
            // Überschriften, Zahlenteile und das Datum stehen anders da.
            let da = i.split(['/', '|', ',', ' ', '(', ')', '–']).map(|w| w.trim().trim_end_matches(".0").trim_end_matches(':')).filter(|w| !w.is_empty()).all(|w| alles.contains(&w.to_lowercase().replace('"', "\\\"")));
            assert!(da || i == "46147" || i.starts_with('!') || super::listen::ist_beschriftung(i), "{o}: {i}");
        }
    }
}

#[test]
fn falsche_dateien_werden_abgelehnt() {
    let r = garten();
    let satz = |b: &[u8]| lies(&r, b, "x.xlsx").unwrap_err().to_string();
    assert!(satz(b"kein Zip").contains("keine Excel-Datei"));
    assert!(satz(&mappe(&[("Leer", &[("A1", "Hallo")])])).contains("keinem Blatt"));
    assert_eq!(stelle("AB12").map(feld).as_deref(), Some("AB12"));
    assert_eq!(stelle("12"), Some((12, 0)));
}

#[test]
fn ein_aufstieg_zieht_uebernommene_werte_um_den_unterschied_mit() {
    let r = garten();
    let alt = lies(&r, &mappe(&[("Werte", BLATT)]), "Tinka.xlsx").unwrap().bogen;
    let mut neu = alt.clone();
    neu.aufstiege.push(Aufstieg { id: "stufe-4".into(), level: 4, ..Default::default() });
    let neu = fuehre_mit(&r, &alt, &neu);
    let e = crate::rechner::rechne(&r, &neu);
    // Auf Level 4 bekommt das Volk zwei Geduld, das ist ein Hieb mehr.
    assert_eq!((e.wert("g1").unwrap().zahl, e.wert("g2").unwrap().zahl), (9, 9));
    // Gerechnet wären es 8 und wieder 8: Der Deckel lässt nicht mehr zu.
    assert_eq!(e.wert("hieb").unwrap().zahl, 16);
    // Und beim Zurücknehmen kommt genau das Alte heraus.
    let zurueck = fuehre_mit(&r, &neu, &Bogen { aufstiege: alt.aufstiege.clone(), ..neu.clone() });
    assert_eq!(zurueck.uebernommen, alt.uebernommen);
    // Ohne Aufstieg bewegt sich nichts.
    assert_eq!(fuehre_mit(&r, &alt, &alt), alt);
}

#[test]
fn besonderheiten_gelten_auch_auf_uebernommene_zahlen() {
    let r = garten();
    let alt = lies(&r, &mappe(&[("Werte", BLATT)]), "Tinka.xlsx").unwrap().bogen;
    let ab = |ziel: &str, art: &str, wert: i32, besonderheit: &str| Abweichung { id: format!("{ziel}{art}{besonderheit}"), ziel: ziel.into(), art: art.into(), wert: Bruch::ganz(wert), grund: "Krummer Rücken".into(), besonderheit: besonderheit.into(), ..Default::default() };
    let mit = |abweichungen: Vec<Abweichung>| Bogen { abweichungen, ..alt.clone() };
    let zahl = |b: &Bogen, id: &str| crate::rechner::rechne(&r, b).wert(id).unwrap().zahl;
    let alle = mit(vec![ab("g1", "plus", 2, "b"), ab("hieb", "plus", -5, "b"), ab("saft", "setzt", 20, "b"), ab("waffe:altwaffe", "plus", 1, "b")]);
    assert_eq!((zahl(&alle, "g1"), zahl(&alle, "hieb"), zahl(&alle, "saft"), zahl(&alle, "waffe:altwaffe")), (9, 11, 20, 15));
    let punkte = |b: &Bogen| crate::rechner::rechne(&r, b).proben[0].punkte;
    let probe = crate::rechner::rechne(&r, &alt).proben[0].id.clone();
    assert_eq!(punkte(&mit(vec![ab(&probe, "plus", 1, "b")])), 7);
    // Ohne Besonderheit bleibt es bei der Zahl aus dem alten Bogen, ausgeschaltet auch.
    assert_eq!(zahl(&mit(vec![ab("g1", "plus", 2, "")]), "g1"), 7);
    assert_eq!(zahl(&mit(vec![Abweichung { ruht: true, ..ab("g1", "plus", 2, "b") }]), "g1"), 7);
    // Ein Aufstieg zieht mit, als gäbe es sie nicht. Danach zählen sie wieder.
    let hoch = |b: &Bogen| {
        let mut neu = b.clone();
        neu.aufstiege.push(Aufstieg { id: "stufe-4".into(), level: 4, ..Default::default() });
        fuehre_mit(&r, b, &neu)
    };
    let fest = mit(vec![ab("g1", "setzt", 3, "b")]);
    assert_eq!(hoch(&fest).uebernommen, hoch(&alt).uebernommen);
    assert_eq!(zahl(&hoch(&fest), "g1"), 3);
}

/// Nur auf Linus' PC: liest eigene Dateien und legt daneben, was ankam.
#[test]
#[ignore = "braucht eigene Dateien"]
fn eigene_dateien() {
    let ordner = std::path::PathBuf::from(std::env::var("KAISERREICH_ALTBOGEN").unwrap());
    let r: Regelwerk = serde_json::from_slice(&std::fs::read(ordner.join("regeln.json")).unwrap()).unwrap();
    for f in std::fs::read_dir(&ordner).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "xlsx")) {
        let v = lies(&r, &std::fs::read(f.path()).unwrap(), &f.file_name().to_string_lossy()).unwrap();
        println!("{:?}: {} erkannt, {} unklar, Prüfliste {}", f.file_name(), v.erkannt.len(), v.unklar.len(), v.bogen.pruefliste.len());
        let form = |an: bool| {
            let mut b = v.bogen.clone();
            b.seiten.iter_mut().filter(|s| s.art == "form").flat_map(|s| &mut s.stufen).for_each(|x| x.geschafft = an);
            {
                let e = crate::rechner::rechne(&r, &b);
                let k = crate::kampf::kampf(&r, &b, &e);
                (e, k)
            }
        };
        let mut aus = serde_json::json!({ "vorschau": v, "rechnung": crate::rechner::rechne(&r, &v.bogen), "in_form": form(true), "ohne_form": form(false) });
        // Liegt der Bogen aus der App daneben, wird er aufgefrischt.
        if let Ok(alt) = std::fs::read(f.path().with_extension("bogen")) {
            let alt: Bogen = serde_json::from_slice(&alt).unwrap();
            let a = abgleich::vergleiche(&r, &alt, &v);
            let wahl = a.bereiche.iter().flat_map(|b| &b.punkte).map(|p| (p.id.clone(), p.vorschlag.to_string())).collect();
            let neu = abgleich::uebernimm(&r, &alt, &a.gelesen, &a.vorteile, &wahl);
            aus["abgleich"] = serde_json::json!({ "bereiche": a.bereiche, "gleich": a.gleich, "hinweise": a.hinweise, "neu": neu, "rechnung": crate::rechner::rechne(&r, &neu) });
        }
        std::fs::write(f.path().with_extension("json"), serde_json::to_vec_pretty(&aus).unwrap()).unwrap();
    }
}

/// 0.6.12, aus Linus' Test: Ein eingelesener Bogen trägt Zahlen, keine
/// verteilten Punkte. Beim nächsten Aufstieg gilt trotzdem nicht alles als
/// offen: Verteilt ist, was im alten Bogen steht, und ein alter Bogen mit mehr
/// Punkten, als die Regeln geben, steht nicht im Minus.
#[test]
fn ein_eingelesener_bogen_hat_seine_punkte_schon_verteilt() {
    use crate::bogen::Punkte;
    let r = garten();
    let alt = lies(&r, &mappe(&[("Werte", BLATT)]), "Tinka.xlsx").unwrap().bogen;
    assert!(alt.proben.is_empty() && startstand(&alt).is_some());
    let offen = |b: &Bogen| crate::rechner::rechne(&r, b).budgets.iter().map(|x| (x.id.clone(), x.hat, x.ausgegeben)).collect::<Vec<_>>();
    let vorher = offen(&alt);
    assert!(vorher.iter().all(|(_, hat, aus)| aus <= hat), "nichts im Minus: {vorher:?}");
    let eine = r.liste("probe").find(|p| alt.uebernommen.iter().any(|u| u.ziel == p.id && u.zahl.is_some_and(|z| z.gerundet() > 0))).expect("der Bogen trägt Punkte auf einer Probe");
    let gruppe = |l: &[(String, i64, i64)]| l.iter().find(|(id, ..)| *id == eine.gruppe).map(|(_, hat, aus)| (*hat, *aus)).unwrap();
    assert!(gruppe(&vorher).1 > 0, "die Punkte aus der Datei zählen als verteilt: {vorher:?}");
    // Aufstieg und zwei neue Punkte, so wie die App speichert.
    let mut neu = alt.clone();
    neu.aufstiege.push(Aufstieg { id: "stufe-4".into(), level: 4, ..Default::default() });
    neu.proben = vec![Punkte { id: eine.id.clone(), punkte: 2, ..Default::default() }];
    let neu = fuehre_mit(&r, &alt, &neu);
    let danach = offen(&neu);
    let (hat0, aus0) = gruppe(&vorher);
    let (hat1, aus1) = gruppe(&danach);
    assert_eq!(aus1 - aus0, crate::rechner::rechne(&r, &Bogen { proben: neu.proben.clone(), ..Bogen::neu("x") }).budgets.iter().find(|x| x.id == eine.gruppe).unwrap().ausgegeben, "nur die neuen Punkte kommen dazu, nichts zählt doppelt: {vorher:?} -> {danach:?}");
    assert!(hat1 >= hat0);
}

/// 0.6.12: Punkte, die ein alter Bogen geschenkt bekam, trägt man als
/// Besonderheit an der Probe ein und nimmt sie aus der festen Zahl heraus.
/// Der Wert der Probe bleibt, und die Gruppe hat entsprechend mehr offen.
#[test]
fn geschenkte_punkte_eines_alten_bogens_zaehlen_nicht_als_verteilt() {
    let r = garten();
    let alt = lies(&r, &mappe(&[("Werte", BLATT)]), "Tinka.xlsx").unwrap().bogen;
    let eine = r.liste("probe").find(|p| alt.uebernommen.iter().any(|u| u.ziel == p.id && u.zahl.is_some_and(|z| z.gerundet() >= 2))).expect("eine Probe mit Punkten");
    let lage = |b: &Bogen| {
        let e = crate::rechner::rechne(&r, b);
        let g = e.budgets.iter().find(|x| x.id == eine.gruppe).unwrap();
        (e.proben.iter().find(|p| p.id == eine.id).unwrap().punkte, g.hat - g.ausgegeben)
    };
    let (punkte, offen) = lage(&alt);
    let mut mit = alt.clone();
    for u in mit.uebernommen.iter_mut().filter(|u| u.ziel == eine.id) {
        u.zahl = u.zahl.map(|z| z - Bruch::ganz(2));
    }
    mit.abweichungen.push(Abweichung { id: "geschenk".into(), ziel: eine.id.clone(), art: "plus".into(), wert: Bruch::ganz(2), grund: "Geschenkt".into(), besonderheit: "g".into(), ..Default::default() });
    let (danach, mehr) = lage(&mit);
    assert_eq!(danach, punkte, "der Wert der Probe bleibt");
    assert!(mehr >= offen && mehr >= 0, "offen vorher {offen}, danach {mehr}");
}
