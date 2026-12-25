//! Der Ordner „Wiki-Texte“ in der App: Schalter, Nachziehen, wer darf.
//! Alles erfunden.

use super::*;
use kaiserreich_kern::artikel::Artikel;
use kaiserreich_kern::datenordner::{Art, Bereichseinstellungen, Datenort, Ortsart, Umgebung};
use kaiserreich_kern::krypto::Kosten;
use kaiserreich_kern::sicht::{Betrachter, Sicht};

struct Aufbau {
    tmp: tempfile::TempDir,
    daten: Datenordner,
    bereich: Arbeitsbereich,
    z: Zustand,
}

fn starte() -> Aufbau {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let bereich = daten.lege_arbeitsbereich_an("Salztal", Art::Welt).unwrap();
    let (anmeldung, _) = daten.richte_schutz_ein_mit("erfundenes Passwort", Kosten::PROBE, Kosten::PROBE).unwrap();
    daten.schliesse_auf(&anmeldung);
    let umgebung = Umgebung { merkdatei: Some(tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.anmeldung) = Some(anmeldung);
    Aufbau { tmp, daten, bereich, z }
}

impl Aufbau {
    fn speichere(&self, datei: &str, titel: &str, geheim: bool) {
        let pfad = self.bereich.artikel_ordner().join(datei);
        let mut a = if pfad.exists() { Artikel::lies_datei(&pfad).unwrap() } else { Artikel::neu(titel, "lebewesen") };
        a.kopf.titel = titel.into();
        a.kopf.sicht = if geheim { Sicht::Spielleiter } else { Sicht::Alle };
        a.speichere_datei(&pfad).unwrap();
    }
    fn texte(&self) -> PathBuf {
        self.tmp.path().join("Wiki-Texte")
    }
    fn lies(&self, datei: &str) -> Option<String> {
        std::fs::read_to_string(self.texte().join("Salztal").join(datei)).ok()
    }
}

#[test]
fn der_schalter_ist_ab_werk_aus_und_der_ordner_folgt_jeder_aenderung() {
    let a = starte();
    a.speichere("Alba.md", "Alba", false);
    let s = stand(&a.z).unwrap();
    assert!(!s.an && s.artikel.is_none() && s.ordner.ends_with("Wiki-Texte"));
    assert!(!runde(&a.z) && !a.texte().exists(), "ohne Schalter entsteht nichts");

    schalte_ein(&a.z).unwrap();
    assert_eq!(stand(&a.z).unwrap().artikel, Some(1));
    let text = a.lies("Alba.md").unwrap();
    assert!(text.contains("# Alba") && text.contains("geheim: nein"), "lesbar, obwohl der Datenordner verschlüsselt ist");
    assert!(!runde(&a.z), "nichts zu tun");

    a.speichere("Benno.md", "Benno", false);
    a.speichere("Alba.md", "Alba die Zweite", true);
    assert!(runde(&a.z));
    assert!(a.lies("Benno.md").is_some());
    let alba = a.lies("Alba.md").unwrap();
    assert!(alba.contains("# Alba die Zweite") && alba.contains("geheim: ja") && alba.contains("[GEHEIM] Der ganze Artikel"));
    ablage::entferne(&a.bereich.artikel_ordner().join("Benno.md")).unwrap();
    assert!(runde(&a.z) && a.lies("Benno.md").is_none());

    // Der Arbeitsbereich heißt anders, dann gibt es ihn nicht mehr.
    let b = a.daten.aendere_arbeitsbereich(a.bereich.angaben.id.als_str(), "Moorland", Art::Welt, Bereichseinstellungen::default()).unwrap();
    drop(b);
    assert!(runde(&a.z));
    assert!(!a.texte().join("Salztal").exists() && a.texte().join("Moorland/Alba.md").exists());

    // Aus: Der Ordner geht, der Schalter bleibt aus, am Wiki ändert sich nichts.
    assert!(!schalte_aus(&a.z).unwrap() && !a.texte().exists() && !stand(&a.z).unwrap().an);
    a.speichere("Cilla.md", "Cilla", false);
    assert!(!runde(&a.z) && !a.texte().exists());
}

#[test]
fn nur_die_spielleitung_und_immer_das_ganze_wiki() {
    let a = starte();
    a.speichere("Alba.md", "Alba", true);
    schalte_ein(&a.z).unwrap();
    // Die Testansicht als Spieler nimmt Geheimem weder die Marke noch die Datei.
    *sperre(&a.z.betrachter) = Betrachter::Zuschauer;
    a.speichere("Benno.md", "Benno", true);
    assert!(runde(&a.z));
    assert!(["Alba.md", "Benno.md"].iter().all(|d| a.lies(d).unwrap().contains("geheim: ja")));
    // Abgemeldet ruht alles, und was da ist, bleibt.
    *sperre(&a.z.betrachter) = Betrachter::Spielleiter;
    a.speichere("Cilla.md", "Cilla", false);
    let gemerkt = sperre(&a.z.anmeldung).take();
    assert!(!runde(&a.z) && a.lies("Cilla.md").is_none() && a.lies("Alba.md").is_some());
    assert!(stand(&a.z).is_err() && schalte_ein(&a.z).is_err() && schalte_aus(&a.z).is_err());
    *sperre(&a.z.anmeldung) = gemerkt;
    assert!(runde(&a.z) && a.lies("Cilla.md").is_some());
}

#[test]
fn der_schalter_gehoert_zu_diesem_pc_und_nichts_davon_liegt_im_datenordner() {
    let a = starte();
    a.speichere("Alba.md", "Alba", false);
    let namen = |o: &Path| -> Vec<String> { std::fs::read_dir(o).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect() };
    let vorher = namen(&a.daten.wurzel);
    schalte_ein(&a.z).unwrap();
    assert_eq!(namen(&a.daten.wurzel), vorher);
    // Ein zweites Windows-Konto oder ein anderer PC weiß nichts davon.
    let umgebung = Umgebung { merkdatei: Some(a.tmp.path().join("Konto 2/datenort.toml")), ..Default::default() };
    let z2 = Zustand::neu(umgebung, Some(Datenort { pfad: a.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z2.anmeldung) = sperre(&a.z.anmeldung).clone();
    assert!(!stand(&z2).unwrap().an);
    // Einen fremden Ordner fasst die App nicht an, und der Schalter bleibt aus.
    schalte_aus(&a.z).unwrap();
    std::fs::create_dir(a.texte()).unwrap();
    std::fs::write(a.texte().join("Meins.txt"), "x").unwrap();
    assert!(schalte_ein(&a.z).unwrap_err().to_string().contains("nicht von der App"));
    assert!(!stand(&a.z).unwrap().an && namen(&a.texte()) == ["Meins.txt"]);
}

#[test]
fn fuer_ki_stellt_nur_die_spielleitung_zusammen_und_nie_in_den_datenordner() {
    let a = starte();
    a.speichere("Alba.md", "Alba", true);
    a.speichere("Benno.md", "Benno", false);
    let id = a.bereich.angaben.id.als_str().to_string();
    let v = ganz(&a.z, &a.bereich).unwrap();
    let alba = v.eintraege().find(|e| e.titel == "Alba").unwrap().kennung.als_str().to_string();
    // Auch ohne den Ordner „Wiki-Texte“ und in der Testansicht als Spieler.
    *sperre(&a.z.betrachter) = Betrachter::Zuschauer;
    let (text, u) = stelle_zusammen(&a.z, &id, std::slice::from_ref(&alba), "").unwrap();
    assert!(text.contains("===== Alba (GEHEIM)") && u.geheim && u.kern == ["Alba"], "{text}");
    assert!(!a.texte().exists());
    assert!(stelle_zusammen(&a.z, &id, &["gibtsnicht".into()], "").is_err());
    let ort = a.tmp.path();
    assert!(pruefe_ziel(&a.z, &ort.join("Für KI.md")).is_ok());
    assert!(pruefe_ziel(&a.z, &a.daten.wurzel.join("Für KI.md")).is_err() && pruefe_ziel(&a.z, &ort.join("Wiki-Texte/Für KI.md")).is_err());
    let gemerkt = sperre(&a.z.anmeldung).take();
    assert!(stelle_zusammen(&a.z, &id, &[alba], "").is_err() && pruefe_ziel(&a.z, &ort.join("x.md")).is_err());
    *sperre(&a.z.anmeldung) = gemerkt;
}
