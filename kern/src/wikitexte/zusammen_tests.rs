use std::path::Path;
use std::process::Command;

use super::*;
use crate::kennung::Kennung;
use crate::wiki::tests::{artikel as artikeldatei, bereich_mit_welt};

/// Eine erfundene Welt, geschrieben wie „Wiki-Texte“.
fn welt() -> (tempfile::TempDir, BTreeMap<String, String>) {
    let (ort, b, mut v) = bereich_mit_welt();
    let o = b.artikel_ordner();
    let schreibe = |k: &str, titel: &str, kopf: &str, text: &str| std::fs::write(o.join(format!("{titel}.md")), artikeldatei(k, titel, "lebewesen", "Held", kopf, text)).unwrap();
    schreibe("burg000001", "Burg Falkenau", "", "<!--^ab0001-->\nDie Burg steht am See. Sie gehört dem [Hafenbund](artikel:bund000001).");
    schreibe("bund000001", "Hafenbund", "", "<!--^ab0001-->\nEin Bund der Häfen.");
    schreibe("erste00001", "Anselm", "", "<!--^ab0001-->\nEr kam spät. Er sah Burg Falkenaus Türme brennen. Danach ging er.\nIn der Burg Falkenau-Süd war er nie.\n\n<!--^ab0002-->\n## Die Burg Falkenau\n\n<!--^ab0003-->\nAlles darunter gehört dazu.\n\n<!--^ab0004-->\nAuch das.\n\n<!--^ab0005-->\nDas nicht mehr.");
    let geheim = "absaetze:\n  ab0002:\n    sicht: spielleiter\n";
    schreibe("zweite0001", "Bertram", geheim, "<!--^ab0001-->\nEin Koch.\n\n<!--^ab0002-->\nEr schweigt. Er verriet [die Feste](artikel:burg000001) an den Feind.\nNiemand weiß es.");
    schreibe("dritte0001", "Clara", "", "<!--^ab0001-->\nSie kennt weder See noch Turm.");
    // Oft genug verlinkt, wird „Alte Feste“ zum zweiten Namen der Burg.
    let oft = (0..10).map(|i| format!("<!--^ab00{i:02}-->\nTag {i} an der [Alten Feste](artikel:burg000001), *langsam*.")).collect::<Vec<_>>().join("\n\n");
    schreibe("chronik001", "Chronik", "", &oft);
    schreibe("fuenfte001", "Dorn", "", "<!--^ab0001-->\nEr diente auf der Alten Feste! „Nie wieder“, sagte er.");
    v.aktualisiere().unwrap();
    assert!(v.lies(&Kennung::parse("burg000001").unwrap()).is_ok());
    let t = super::super::texte(&b, &v).unwrap();
    (ort, t)
}

fn kern() -> Vec<String> {
    vec!["burg000001".into()]
}

#[test]
fn eine_datei_mit_kern_fundstellen_und_marken() {
    let (_ort, t) = welt();
    let b = Bestand::neu(&t);
    let (text, u) = b.zusammenstellung(&kern(), "Was weiß Clara?", GRENZE).unwrap();
    assert_eq!((u.kern.as_slice(), u.fundstellen, u.geheim, u.zeichen), (["Burg Falkenau".to_string()].as_slice(), 4, true, text.chars().count()), "{text}");
    assert!(text.contains("## Auftrag\n\nWas weiß Clara?") && text.contains("Sie gehört dem Hafenbund."), "{text}");
    assert!(text.contains("Er sah Burg Falkenaus Türme brennen.") && !text.contains("Danach ging er.") && !text.contains("Falkenau-Süd"), "{text}");
    assert!(text.contains("Alles darunter gehört dazu.\nAuch das.") && !text.contains("Das nicht mehr."), "{text}");
    assert!(text.contains("Bertram – ") && text.contains(" (teils geheim)\n[GEHEIM] Er verriet die Feste an den Feind."), "{text}");
    assert!(text.contains("Er diente auf der Alten Feste!"), "der zweite Name ist gelernt: {text}");
    let ohne = text.split_once("ohne Fundstelle\n\n").unwrap().1;
    assert!(ohne.contains("Hafenbund") && ohne.contains("Clara"), "{ohne}");
    assert!(b.zusammenstellung(&["gibtsnicht".into()], "", GRENZE).is_none());
}

#[test]
fn die_grenze_gilt_und_nichts_fehlt_still() {
    let (_ort, t) = welt();
    let b = Bestand::neu(&t);
    let ganz = b.zusammenstellung(&kern(), "", GRENZE).unwrap().1;
    let mut kleiner = false;
    for grenze in (1_900..ganz.zeichen + 800).step_by(50) {
        let (text, u) = b.zusammenstellung(&kern(), "", grenze).unwrap();
        assert!(u.zeichen <= grenze, "{} über {grenze}", u.zeichen);
        for name in ["Burg Falkenau", "Anselm", "Bertram", "Chronik", "Dorn", "Hafenbund"] {
            assert!(text.contains(name), "{name} fehlt still bei {grenze}");
        }
        assert_eq!(u.kern.len() + u.fundstellen + u.ausgelassen.len(), 5);
        kleiner |= !u.ausgelassen.is_empty();
    }
    assert!(kleiner);
}

/// Python gibt es nicht überall. Wo es fehlt, entfällt der Vergleich.
fn python() -> Option<&'static str> {
    ["python3", "python"].into_iter().find(|p| Command::new(p).args(["-I", "-c", "print('da')"]).output().is_ok_and(|a| a.status.success() && a.stdout.starts_with(b"da")))
}

fn suche(python: &str, ordner: &Path, worte: &[&str]) -> (bool, String) {
    let a = Command::new(python).arg("-I").arg(ordner.join("suche.py")).args(worte).output().unwrap();
    (a.status.success(), String::from_utf8_lossy(&a.stdout).replace("\r\n", "\n") + &String::from_utf8_lossy(&a.stderr))
}

/// Alles aus einem Ordner, Name und Inhalt.
fn inhalt(ordner: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut aus = BTreeMap::new();
    for e in std::fs::read_dir(ordner).unwrap().flatten() {
        let (p, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if p.is_dir() {
            aus.extend(inhalt(&p).into_iter().map(|(k, v)| (format!("{name}/{k}"), v)));
        } else {
            aus.insert(name, std::fs::read(p).unwrap());
        }
    }
    aus
}

#[test]
fn das_suchprogramm_findet_dasselbe_und_aendert_nichts() {
    let Some(py) = python() else {
        eprintln!("Kein Python auf diesem Gerät: Der Vergleich mit suche.py entfällt.");
        return;
    };
    let (ort, t) = welt();
    let (texte, nach) = (ort.path().join("Texte"), ort.path().join("Fund"));
    super::super::Schreiber::neu(&texte, ort.path()).gleiche_ab(&t, &Default::default()).unwrap();
    let vorher = inhalt(&texte);
    let auftrag = ort.path().join("auftrag.txt");
    std::fs::write(&auftrag, "Was weiß Clara?").unwrap();
    let (gut, aus) = suche(py, &texte, &["finde", "--kern", "Burg Falkenau", "--auftrag", auftrag.to_str().unwrap(), "--nach", nach.to_str().unwrap()]);
    assert!(gut, "{aus}");

    let b = Bestand::neu(&t);
    let menge = BTreeSet::from(["burg000001".to_string()]);
    let neben = b.im_text("Was weiß Clara?");
    let fund = b.finde(&menge, &neben);
    let hier: String = fund.rang.iter().enumerate().filter(|(_, k)| fund.stellen.contains_key(*k)).map(|(i, k)| b.block(i + 1, k, &fund)).collect();
    assert_eq!(std::fs::read_to_string(nach.join("fundstellen-1.txt")).unwrap(), hier, "beide Fassungen laufen auseinander");
    let rang: Vec<String> = aus.split_once("RANGLISTE").unwrap().1.lines().skip(1).map(|z| z.trim().split_once(' ').unwrap().1.split(" | ").next().unwrap().to_string()).collect();
    let soll: Vec<String> = fund.rang.iter().map(|k| format!("{}{}", b.artikel[k].name, b.artikel[k].marke())).collect();
    assert_eq!(rang, soll);
    assert!(rang.len() >= 6, "{rang:?}");

    // Die beiden anderen Befehle finden das Format auch.
    let (_, lies) = suche(py, &texte, &["lies", "Bertram"]);
    assert!(lies.contains("Bertram (teils geheim)") && lies.contains("[GEHEIM] Er schweigt."), "{lies}");
    let (_, wort) = suche(py, &texte, &["wort", "schweigt"]);
    assert!(wort.contains("Bertram (teils geheim): [GEHEIM] Er schweigt.") && wort.contains("1 Treffer"), "{wort}");
    // Nie in den Ordner hinein, und nichts darin geändert.
    assert!(!suche(py, &texte, &["finde", "--kern", "Burg Falkenau", "--nach", texte.join("Fund").to_str().unwrap()]).0);
    assert!(!suche(py, &texte, &["finde", "--kern", "Burg Falkenau"]).0);
    assert_eq!(inhalt(&texte), vorher);
}

/// Von Hand, an einem großen Ordner: `WIKI_TEXTE` und `FUND` (von `suche.py
/// finde --kern "$KERN"`) nennen. Zeigt nur Zahlen, keine Inhalte.
#[test]
#[ignore = "braucht einen echten Ordner"]
fn vergleich_an_einem_grossen_ordner() {
    let wurzel = std::path::PathBuf::from(std::env::var("WIKI_TEXTE").unwrap());
    let t: BTreeMap<String, String> = inhalt(&wurzel).into_iter().filter(|(k, _)| k.ends_with(".md") && k != "LIESMICH.md").map(|(k, v)| (k, String::from_utf8(v).unwrap())).collect();
    let b = Bestand::neu(&t);
    let menge: BTreeSet<String> = std::env::var("KERN").unwrap().split(';').filter_map(|n| b.namen.get(n.trim()).cloned()).collect();
    let anfang = std::time::Instant::now();
    let fund = b.finde(&menge, &BTreeSet::new());
    let hier: String = fund.rang.iter().enumerate().filter(|(_, k)| fund.stellen.contains_key(*k)).map(|(i, k)| b.block(i + 1, k, &fund)).collect();
    let mut dort = String::new();
    for i in 1.. {
        let Ok(x) = std::fs::read_to_string(Path::new(&std::env::var("FUND").unwrap()).join(format!("fundstellen-{i}.txt"))) else { break };
        dort.push_str(&x);
    }
    let anders = hier.lines().zip(dort.lines()).filter(|(a, b)| a != b).count();
    let kern: Vec<String> = menge.into_iter().collect();
    let u = b.zusammenstellung(&kern, "", GRENZE).unwrap().1;
    eprintln!("{} Artikel, {} Fundstellen, {} Zeichen, {anders} Zeilen anders, {:?}; Datei: {} Zeichen, {} drin, {} ausgelassen", t.len(), fund.stellen.len(), zeichen(&hier), anfang.elapsed(), u.zeichen, u.fundstellen, u.ausgelassen.len());
    assert!(hier == dort);
}
