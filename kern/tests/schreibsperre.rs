//! Die Schreibsperre der Testversion (0.5.0, Schritt 1). Eigene Datei, weil
//! die Grenze für das ganze Programm gilt und nicht mehr weggeht.

use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use kaiserreich_kern::ablage;
use kaiserreich_kern::datenordner::{Art, Datenordner};
use kaiserreich_kern::platte;
use kaiserreich_kern::sicherung::{Anlass, Sicherungseinstellung};
use kaiserreich_kern::testwelt::{Auftrag, Testordner};

fn abdruck(ordner: &Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    fn hinein(o: &Path, alle: &mut Vec<(String, Vec<u8>, std::time::SystemTime)>) {
        for e in fs::read_dir(o).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                alle.push((p.display().to_string(), vec![], fs::metadata(&p).unwrap().modified().unwrap()));
                hinein(&p, alle);
            } else {
                alle.push((p.display().to_string(), fs::read(&p).unwrap(), fs::metadata(&p).unwrap().modified().unwrap()));
            }
        }
    }
    let mut alle = Vec::new();
    hinein(ordner, &mut alle);
    alle.sort();
    alle
}

#[test]
fn ausserhalb_des_eigenen_ordners_geht_nichts() {
    let tmp = tempfile::tempdir().unwrap();
    let (echt, eigen, sicherungen) = (tmp.path().join("echt"), tmp.path().join("Test"), tmp.path().join("echte Sicherungen"));
    for o in [&eigen, &sicherungen] {
        fs::create_dir_all(o).unwrap();
    }
    fs::write(sicherungen.join("alt.zip"), "alt").unwrap();
    let echte = Datenordner::neu(&echt);
    let bereich = echte.lege_arbeitsbereich_an("Probe", Art::Welt).unwrap();
    let artikel = bereich.ordner.join("artikel/Kaiser.md");
    fs::write(&artikel, "geheim").unwrap();
    // Verknüpfungen, die aus dem eigenen Ordner hinausführen.
    let tunnel = eigen.join("Tunnel");
    #[cfg(windows)]
    assert!(std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&tunnel).arg(&echt).output().unwrap().status.success());
    #[cfg(unix)]
    std::os::unix::fs::symlink(&echt, &tunnel).unwrap();

    let vorher = (abdruck(&echt), abdruck(&sicherungen));
    platte::begrenze(&eigen).unwrap();
    assert!(platte::begrenze(tmp.path()).is_err(), "die Grenze lässt sich nicht verschieben");

    // Jede Grundfunktion, auf geradem Weg, über die Verknüpfung und mit „..“.
    let umweg = eigen.join("..").join("echt");
    for wurzel in [echt.clone(), tunnel.clone(), umweg] {
        let da = wurzel.join(artikel.strip_prefix(&echt).unwrap());
        assert!(da.is_file());
        assert!(platte::write(&da, "x").is_err());
        assert!(platte::write(wurzel.join("neu.md"), "x").is_err());
        assert!(platte::erstelle(&da).is_err());
        assert!(platte::setze_zeit(&da, std::time::SystemTime::now()).is_err());
        assert!(platte::copy(&da, wurzel.join("kopie.md")).is_err());
        assert!(platte::rename(&da, eigen.join("geklaut.md")).is_err());
        assert!(platte::remove_file(&da).is_err());
        assert!(platte::remove_dir_all(da.parent().unwrap()).is_err());
        assert!(platte::remove_dir(wurzel.join("Probe/papierkorb")).is_err());
        assert!(platte::create_dir_all(wurzel.join("a/b")).is_err());
        assert!(ablage::schreibe_atomar(&da, b"x").is_err());
    }
    assert!(platte::remove_dir_all(&eigen).is_err(), "auch der eigene Ordner selbst bleibt");

    // Dasselbe über die Funktionen der App.
    assert!(echte.lege_arbeitsbereich_an("Zweite", Art::Welt).is_err());
    assert!(echte.speichere_einstellungen(&Default::default()).is_err());
    assert!(echte.exportiere(&sicherungen, &[], &AtomicBool::new(false), &mut |_, _| {}).is_err());

    // Im eigenen Ordner geht alles, auch das Holen der Kopie.
    fs::remove_dir(&tunnel).unwrap();
    let t = Testordner::neu(&eigen);
    t.fuehre_aus(Auftrag::Auffrischen, &echt, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
    let kopie = Datenordner::neu(&t.testwelt());
    assert_eq!(ablage::lies_text(&t.testwelt().join(artikel.strip_prefix(&echt).unwrap())).unwrap(), "geheim");
    kopie.lege_arbeitsbereich_an("Zweite", Art::Welt).unwrap();
    kopie.sichere(&eigen.join("Sicherungen"), Anlass::Hand, &Sicherungseinstellung::default()).unwrap();
    assert!(kopie.sichere(&sicherungen, Anlass::Hand, &Sicherungseinstellung::default()).is_err());
    assert!(kopie.exportiere(&sicherungen, &[], &AtomicBool::new(false), &mut |_, _| {}).is_err());
    kopie.exportiere(&eigen.join("Exporte"), &[], &AtomicBool::new(false), &mut |_, _| {}).unwrap();
    t.fuehre_aus(Auftrag::Zuruecksetzen, &echt, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();

    assert_eq!((abdruck(&echt), abdruck(&sicherungen)), vorher, "draußen ist alles unverändert, samt Zeiten der Ordner");
}
