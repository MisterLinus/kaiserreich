use std::fs;

use super::*;
use crate::kennung::Kennung;
use crate::wiki::tests::{artikel, bereich_mit_welt};

const GEHEIMER_ABSATZ: &str = "absaetze:\n  ab0002:\n    sicht: spielleiter\n  ab0003:\n    sicht:\n      spieler: [konto0001]\n";
const TEXT: &str = "<!--^ab0001-->\nOffener Anfang mit [Berta](artikel:berta0001).\n\n<!--^ab0002-->\nSie plant den Umsturz.\n[GEHEIM: Ende]\nImmer noch geheim.\n\n<!--^ab0003-->\nNur Anna weiß vom Dolch.\n\n<!--^ab0004-->\nOffener Schluss.";

fn dateien(ordner: &Path) -> BTreeMap<String, String> {
    fn sammle(wurzel: &Path, ordner: &Path, aus: &mut BTreeMap<String, String>) {
        for e in fs::read_dir(ordner).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { sammle(wurzel, &p, aus) } else { aus.insert(p.strip_prefix(wurzel).unwrap().to_string_lossy().replace('\\', "/"), fs::read_to_string(&p).unwrap()); }
        }
    }
    let mut aus = BTreeMap::new();
    if ordner.is_dir() {
        sammle(ordner, ordner, &mut aus);
    }
    aus
}

#[test]
fn geheimes_ist_an_jeder_stelle_markiert_und_kennungen_bleiben() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let o = b.artikel_ordner();
    fs::write(o.join("Vera.md"), artikel("vera00001", "'Vera: \"die Alte\"'", "lebewesen", "Held", GEHEIMER_ABSATZ, TEXT)).unwrap();
    let ganz_geheim = artikel("geheimbund1", "Schattenbund", "organisationen", "Kulte", "", "Ein Bund.").replace("sicht: alle\nstand", "sicht: spielleiter\nstand");
    fs::write(o.join("Bund.md"), ganz_geheim).unwrap();
    v.aktualisiere().unwrap();
    let t = texte(&b, &v).unwrap();
    assert_eq!(t.len(), v.anzahl(), "jeder Artikel genau einmal");
    for e in v.eintraege() {
        let zeile = format!("---\nkennung: \"{}\"\n", e.kennung);
        assert_eq!(t.values().filter(|x| x.starts_with(&zeile)).count(), 1, "{zeile}");
    }

    let vera = &t[&format!("{}/Vera.md", b.ordnername())];
    assert!(vera.contains("titel: \"Vera: \\\"die Alte\\\"\"\n") && vera.contains("\ngeheim: teilweise\n"), "{vera}");
    // Jeder geheime Absatz für sich, die Marke des Absatzes davor; offene Absätze unverändert.
    let soll = format!("<!--^ab0001-->\nOffener Anfang mit [Berta](artikel:berta0001).\n\n<!--^ab0002-->\n{ANFANG}\n\nSie plant den Umsturz.\n[Geheim: Ende]\nImmer noch geheim.\n\n{ENDE}\n\n<!--^ab0003-->\n{ANFANG}\n\nNur Anna weiß vom Dolch.\n\n{ENDE}\n\n<!--^ab0004-->\nOffener Schluss.\n");
    assert!(vera.ends_with(&soll), "{vera}");
    let bund = t.values().find(|x| x.contains("kennung: \"geheimbund1\"")).unwrap();
    assert!(bund.contains("\ngeheim: ja\n") && bund.contains("[GEHEIM] Der ganze Artikel ist nur für die Spielleitung."), "{bund}");
    assert!(t.values().any(|x| x.contains("\ngeheim: nein\n")));

    // Zweimal dasselbe, und nie aus der Sicht eines Spielers.
    let mut nochmal = Verzeichnis::neu(b.artikel_ordner());
    nochmal.aktualisiere().unwrap();
    assert_eq!(texte(&b, &nochmal).unwrap(), t);
    assert!(texte(&b, &v.fuer(&Betrachter::Zuschauer)).is_err());
}

#[test]
fn der_ordner_folgt_dem_wiki_und_laesst_fremdes_liegen() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let daten = b.ordner.parent().unwrap();
    let ziel = ordner_neben(daten).unwrap();
    assert_eq!(ziel, daten.parent().unwrap().join("Wiki-Texte"));
    let vorher = dateien(daten);
    let mut s = Schreiber::neu(&ziel, daten);
    let mut runde = |v: &mut Verzeichnis| {
        v.aktualisiere().unwrap();
        s.gleiche_ab(&texte(&b, v).unwrap(), &HashSet::new()).unwrap()
    };
    let erst = runde(&mut v);
    assert_eq!((erst.artikel, erst.geschrieben, erst.entfernt), (v.anzahl(), v.anzahl(), 0));
    assert_eq!(dateien(&ziel).len(), v.anzahl() + 3, "dazu LIESMICH, das Suchprogramm und die Liste");
    assert_eq!(runde(&mut v).geschrieben, 0, "nichts Neues, nichts zu schreiben");
    assert_eq!(dateien(daten), vorher, "am Wiki ändert sich nichts");

    // Neu, dann geheim, dann umbenannt, dann gelöscht.
    let o = b.artikel_ordner();
    let neu = |sicht: &str| artikel("neu000001", "Neu", "lebewesen", "Held", sicht, "<!--^ab0001-->\nDer Text.");
    let hier = |name: &str| ziel.join(b.ordnername()).join(name);
    fs::write(o.join("Neu.md"), neu("")).unwrap();
    assert_eq!(runde(&mut v).geschrieben, 1);
    assert!(!fs::read_to_string(hier("Neu.md")).unwrap().contains("GEHEIM"));
    fs::write(o.join("Neu.md"), neu("absaetze:\n  ab0001:\n    sicht: spielleiter\n")).unwrap();
    runde(&mut v);
    assert!(fs::read_to_string(hier("Neu.md")).unwrap().contains(&format!("{ANFANG}\n\nDer Text.\n\n{ENDE}")));
    fs::create_dir(o.join("Unten")).unwrap();
    fs::rename(o.join("Neu.md"), o.join("Unten/NEU.md")).unwrap();
    assert_eq!(runde(&mut v).entfernt, 1);
    assert!(!hier("Neu.md").exists() && hier("Unten/NEU.md").exists());
    fs::rename(o.join("Unten/NEU.md"), o.join("Unten/neu.md")).unwrap();
    runde(&mut v);
    assert!(hier("Unten/neu.md").exists(), "nur anders geschrieben, also noch da");
    fs::write(hier("Unten/Meins.txt"), "eigene Notiz").unwrap();
    fs::remove_file(o.join("Unten/neu.md")).unwrap();
    runde(&mut v);
    assert!(!hier("Unten/neu.md").exists() && hier("Unten/Meins.txt").exists());

    // Nach einem Neustart wird auch bemerkt, was jemand dort geändert hat.
    let eine = dateien(&ziel).into_iter().find(|(k, _)| k.ends_with(".md") && k.contains('/')).unwrap();
    fs::write(ziel.join(&eine.0), "von Hand").unwrap();
    let mut s = Schreiber::neu(&ziel, daten);
    let soll = texte(&b, &v).unwrap();
    assert_eq!(s.gleiche_ab(&soll, &HashSet::new()).unwrap().geschrieben, 1);
    assert_eq!(fs::read_to_string(ziel.join(&eine.0)).unwrap(), eine.1);
    // Ein Arbeitsbereich, der gerade nicht lesbar ist, behält seine Texte.
    s.gleiche_ab(&BTreeMap::new(), &HashSet::from([b.ordnername()])).unwrap();
    assert!(ziel.join(&eine.0).exists());

    // Aus: Nur Eigenes der App verschwindet.
    assert!(s.entferne().unwrap(), "die eigene Notiz hält den Ordner");
    assert_eq!(dateien(&ziel).into_keys().collect::<Vec<_>>(), [format!("{}/Unten/Meins.txt", b.ordnername())]);
    fs::remove_dir_all(&ziel).unwrap();
    s.gleiche_ab(&soll, &HashSet::new()).unwrap();
    assert!(!s.entferne().unwrap() && !ziel.exists(), "ohne Fremdes geht der ganze Ordner");
    assert_eq!(v.lies(&Kennung::parse("berta0001").unwrap()).unwrap().kopf.titel, "Berta");
}

#[test]
fn ein_fremder_ordner_bleibt_unberuehrt() {
    let (_ort, b, v) = bereich_mit_welt();
    let daten = b.ordner.parent().unwrap();
    let ziel = ordner_neben(daten).unwrap();
    fs::create_dir(&ziel).unwrap();
    fs::write(ziel.join("Meins.md"), "gehört mir").unwrap();
    let soll = texte(&b, &v).unwrap();
    let mut s = Schreiber::neu(&ziel, daten);
    assert!(s.gleiche_ab(&soll, &HashSet::new()).is_err() && s.entferne().is_err() && !s.angelegt());
    assert_eq!(dateien(&ziel).len(), 1);
    // Eine verfälschte Liste löscht nichts außerhalb.
    fs::remove_file(ziel.join("Meins.md")).unwrap();
    let draussen = ziel.with_file_name("Draussen.txt");
    fs::write(&draussen, "bleibt").unwrap();
    let l = Liste { datenordner: daten.to_path_buf(), dateien: ["../Draussen.txt".to_string(), draussen.to_string_lossy().into_owned()].into() };
    fs::write(ziel.join(LISTE), serde_json::to_vec(&l).unwrap()).unwrap();
    s.entferne().unwrap();
    assert!(draussen.exists());
    // Zu einem anderen Datenordner gehört der Ordner nicht.
    fs::create_dir_all(&ziel).unwrap();
    fs::write(ziel.join(LISTE), serde_json::to_vec(&Liste { datenordner: "X:/anders".into(), dateien: BTreeSet::new() }).unwrap()).unwrap();
    assert!(s.gleiche_ab(&soll, &HashSet::new()).unwrap_err().to_string().contains("anderen Datenordner"));
}

#[test]
fn ordner_in_einer_cloud_werden_erkannt() {
    assert!(in_einer_cloud(Path::new("C:/Users/x/OneDrive - Haus/Dokumente/Wiki-Texte")));
    assert!(!in_einer_cloud(Path::new("C:/Users/x/Desktop/Wiki-Texte")));
}
