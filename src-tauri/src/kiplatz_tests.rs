//! Zugang und Ablageort der KI in beiden Fassungen (0.5.0, Schritt 8). Alle
//! Inhalte, Konten und Schlüssel sind erfunden.

use super::*;
use crate::archivbefehle::tests::K;
#[cfg(not(feature = "testversion"))]
use crate::archivbefehle::tests::starte;
use crate::kiauftraege::tests::trage_probe_ein;
#[cfg(all(windows, not(feature = "testversion")))]
use crate::kibefehle::tests::lege_erfundenen_ab;
use kaiserreich_kern::datenordner::{Art, Datenort, Ortsart};
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::ki::kosten::Ausgang;
use kaiserreich_kern::ki::preise::DOLLAR;
use kaiserreich_kern::sicht::Betrachter;

const PASSWORT: &str = "Admin Passwort 1";

/// Wie auf einem PC: das Windows-Konto und daneben der Datenordner.
struct Aufbau {
    tmp: tempfile::TempDir,
    zustand: Zustand,
    daten: Datenordner,
}

fn umgebung(konto: &Path) -> Umgebung {
    Umgebung { merkdatei: Some(konto.join("Kaiserreich").join("datenort.toml")), ..Default::default() }
}

fn zustand(konto: &Path, daten: &Datenordner) -> Zustand {
    Zustand::neu(umgebung(konto), Some(Datenort { pfad: daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false)
}

/// Eine geschützte Welt mit Server, die Spielleitung ist angemeldet.
fn aufbau() -> Aufbau {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
    let (anmeldung, _) = daten.richte_schutz_ein_mit(PASSWORT, K, K).unwrap();
    daten.schliesse_auf(&anmeldung);
    daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
    daten.speichere_dienstzugang(&Dienstzugang::neu("https://kaiserreich.test").unwrap()).unwrap();
    let zustand = zustand(&tmp.path().join("Konto"), &daten);
    *sperre(&zustand.anmeldung) = Some(anmeldung);
    Aufbau { tmp, zustand, daten }
}

impl Aufbau {
    fn fassungen(&self) -> [Fassung; 2] {
        [Fassung::App, Fassung::Test(Testordner::neu(&self.tmp.path().join("Test")))]
    }

    fn an(&self) -> Kiplatz {
        assert!(schalte(&self.zustand, Fassung::App, true).unwrap().an);
        pruefe(&self.zustand, Fassung::App).unwrap()
    }

    /// Nichts zu sehen und nichts zu holen, auch nicht der Schalter.
    fn ist_zu(&self, warum: &str) {
        assert!(pruefe(&self.zustand, Fassung::App).is_err(), "{warum}");
        assert!(zugang(&self.zustand, Fassung::App).is_err(), "{warum}");
        assert_eq!(schalterstand(&self.zustand, Fassung::App), Schalterstand { sichtbar: false, an: false, schluessel: false, hindernis: None }, "{warum}");
        for an in [true, false] {
            assert!(schalte(&self.zustand, Fassung::App, an).is_err(), "{warum}");
        }
    }
}

fn grund<T>(e: Result<T, Fehler>) -> String {
    e.err().map(|f| f.to_string()).unwrap_or_default()
}

#[test]
fn ab_werk_ist_sie_aus_und_der_schalter_liegt_beim_windows_konto() {
    let a = aufbau();
    let stand = |z: &Zustand| schalterstand(z, Fassung::App);
    assert_eq!(stand(&a.zustand), Schalterstand { sichtbar: true, an: false, schluessel: false, hindernis: None });
    assert!(grund(pruefe(&a.zustand, Fassung::App)).contains("ausgeschaltet"));
    let ki = a.tmp.path().join("Konto/Kaiserreich/ki");
    assert!(!ki.exists(), "nachsehen legt nichts an");

    let platz = a.an();
    assert_eq!((platz.wurzel.clone(), platz.schluesseldatei()), (ki.clone(), ki.join("ki-schluessel.bin")));
    assert!(platz.test().is_none() && platz.nur_im_test().is_err());
    assert_eq!(platz.kostenbuch().hoechstes_monatslimit(), 70 * DOLLAR);
    assert!(ki.join(SCHALTER).is_file());
    // Er gilt nach einem Neustart und nur auf diesem Windows-Konto.
    assert!(Kiplatz::der_app(&umgebung(&a.tmp.path().join("Konto")), &a.daten.wurzel).unwrap().ist_an());
    assert!(!Kiplatz::der_app(&umgebung(&a.tmp.path().join("Laptop")), &a.daten.wurzel).unwrap().ist_an());

    // Der Schlüssel lässt sich auch ausgeschaltet noch finden und entfernen.
    std::fs::write(platz.schluesseldatei(), "x").unwrap();
    assert_eq!(schalte(&a.zustand, Fassung::App, false).unwrap(), Schalterstand { sichtbar: true, an: false, schluessel: true, hindernis: None });
    assert!(pruefe(&a.zustand, Fassung::App).is_err() && zugang(&a.zustand, Fassung::App).is_ok());

    // Was die App nicht versteht, heißt aus.
    for kaputt in ["", "{", "true", r#"{"an":true}"#, r#"{"format":2,"an":true}"#, r#"{"format":1,"an":1}"#] {
        std::fs::write(ki.join(SCHALTER), kaputt).unwrap();
        assert!(!stand(&a.zustand).an && pruefe(&a.zustand, Fassung::App).is_err(), "{kaputt}");
    }
    a.an();
}

#[test]
fn die_testversion_braucht_weder_schalter_noch_server() {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
    let z = zustand(&tmp.path().join("Konto"), &daten);
    let t = Testordner::neu(&tmp.path().join("Test"));
    let platz = pruefe(&z, Fassung::Test(t.clone())).unwrap();
    assert_eq!(platz.schluesseldatei(), t.wurzel.join("Anmeldung").join("ki-schluessel.bin"));
    assert_eq!(platz.kostenbuch().hoechstes_monatslimit(), 20 * DOLLAR);
    assert!(platz.nur_im_test().is_ok());
    assert!(!schalterstand(&z, Fassung::Test(t.clone())).sichtbar);
    assert!(schalte(&z, Fassung::Test(t), false).is_err());
    assert!(!tmp.path().join("Konto").exists() && !tmp.path().join("Test").exists());
}

/// K1: Alles, was fehlen kann, und jeder, der nicht die Spielleitung ist.
#[test]
fn nur_die_angemeldete_spielleitung_kommt_an_die_ki() {
    let a = aufbau();
    a.an();
    let offen = || a.fassungen().map(|f| pruefe(&a.zustand, f).is_ok());
    assert_eq!(offen(), [true, true]);

    // Spieler und Spieleransicht, in beiden Fassungen.
    let spieler = Betrachter::Spieler { konto: kaiserreich_kern::kennung::Kennung::neu(), gruppen: vec![] };
    for b in [spieler, Betrachter::Zuschauer] {
        *sperre(&a.zustand.betrachter) = b;
        for f in a.fassungen() {
            assert!(matches!(pruefe(&a.zustand, f), Err(Fehler::NurSpielleitung)));
        }
        a.ist_zu("mit den Augen eines Spielers");
        *sperre(&a.zustand.betrachter) = Betrachter::Spielleiter;
    }
    assert_eq!(offen(), [true, true]);

    // Gesperrt, in beiden Fassungen.
    let anmeldung = sperre(&a.zustand.anmeldung).take();
    a.daten.schliesse_ab();
    for f in a.fassungen() {
        assert!(matches!(pruefe(&a.zustand, f), Err(Fehler::Gesperrt)));
    }
    a.ist_zu("gesperrt");
    // Offene Dateien allein genügen nicht, es braucht die Anmeldung.
    a.daten.schliesse_auf(anmeldung.as_ref().unwrap());
    a.ist_zu("ohne Anmeldung");
    *sperre(&a.zustand.anmeldung) = anmeldung;
    assert_eq!(offen(), [true, true]);

    // Ohne Server. Eine unlesbare Datei ist auch keiner.
    let zugang_datei = a.daten.dienstzugang().unwrap().unwrap();
    a.daten.entferne_dienstzugang().unwrap();
    a.ist_zu("ohne Server");
    a.daten.speichere_dienstzugang(&zugang_datei).unwrap();
    assert_eq!(offen(), [true, true]);

    // Ohne Datenordner.
    let ort = a.zustand.ort.write().unwrap().take();
    a.ist_zu("ohne Datenordner");
    *a.zustand.ort.write().unwrap() = ort;
    assert_eq!(offen(), [true, true]);
}

#[test]
fn ohne_admin_schutz_gibt_es_sie_nicht() {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
    daten.speichere_dienstzugang(&Dienstzugang::neu("https://kaiserreich.test").unwrap()).unwrap();
    let a = Aufbau { zustand: zustand(&tmp.path().join("Konto"), &daten), daten, tmp };
    a.ist_zu("ohne Schutz");
    assert!(!a.tmp.path().join("Konto").exists());
}

/// Ein echter Spieler an seinem PC, auch wenn dort jemand die Angaben der
/// Spielleitung hinkopiert. Die Testversion erreicht keinen Dienst, auch nicht hier.
#[cfg(not(feature = "testversion"))]
#[test]
fn im_ordner_eines_spielers_gibt_es_sie_nicht() {
    let w = starte();
    let s = w.spieler("bena");
    let konto = w._tmp.path().join("Konto");
    Kiplatz::der_app(&umgebung(&konto), &s.daten.wurzel).unwrap().schalte(true).unwrap();
    s.daten.speichere_dienstzugang(&w.zugang).unwrap();
    let a = Aufbau { zustand: zustand(&konto, &s.daten), daten: s.daten.clone(), tmp: tempfile::tempdir().unwrap() };
    crate::kontenbefehle::uebernimm_spieler(&a.zustand, s.anmeldung.clone(), None);
    a.ist_zu("angemeldeter Spieler");
    for f in a.fassungen() {
        assert!(matches!(pruefe(&a.zustand, f), Err(Fehler::NurSpielleitung)));
    }
    // Selbst wenn die App ihn für die Spielleitung hielte.
    *sperre(&a.zustand.spieler) = None;
    *sperre(&a.zustand.betrachter) = Betrachter::Spielleiter;
    *sperre(&a.zustand.anmeldung) = Some(w.spielleitung.melde_an(PASSWORT, None, 0).unwrap());
    assert!(a.daten.ist_geschuetzt());
    a.ist_zu("Ordner eines Spielers");
}

#[cfg(windows)]
fn verknuepfe(link: &Path, ziel: &Path) {
    assert!(std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(ziel).output().unwrap().status.success());
}

#[cfg(unix)]
fn verknuepfe(link: &Path, ziel: &Path) {
    std::os::unix::fs::symlink(ziel, link).unwrap();
}

#[test]
fn im_datenordner_oder_ohne_ort_geht_es_nicht() {
    let tmp = tempfile::tempdir().unwrap();
    let konto = tmp.path().join("Konto");
    let u = umgebung(&konto);
    let der = |daten: &Path| Kiplatz::der_app(&u, daten);
    let geht_nicht = |daten: &Path| assert!(grund(der(daten)).contains("Datenordner enthält"), "{}", daten.display());
    assert!(grund(Kiplatz::der_app(&Default::default(), &konto)).contains("Windows nennt keinen Ordner"));
    let nackt = Umgebung { merkdatei: Some("datenort.toml".into()), ..Default::default() };
    assert!(Kiplatz::der_app(&nackt, &tmp.path().join("Daten")).is_err(), "ohne ganzen Pfad");

    for daten in ["Konto", "Konto/Kaiserreich", "Konto/Kaiserreich/ki", ""] {
        geht_nicht(&tmp.path().join(daten));
    }
    for daten in ["Daten", "Konto/Kaiserreich/ki2", "Konto/Kaiserreich/Daten", "Konto/Kaiserreich/ki/Daten"] {
        assert!(der(&tmp.path().join(daten)).is_ok(), "{daten}");
    }

    // Über eine Verknüpfung in den Datenordner, ganz oder nur das Kostenbuch.
    let daten = tmp.path().join("Daten");
    std::fs::create_dir_all(daten.join("versteckt")).unwrap();
    std::fs::create_dir_all(konto.join("Kaiserreich")).unwrap();
    let ki = konto.join("Kaiserreich").join("ki");
    verknuepfe(&ki, &daten.join("versteckt"));
    geht_nicht(&daten);
    std::fs::remove_dir(&ki).or_else(|_| std::fs::remove_file(&ki)).unwrap();
    std::fs::create_dir_all(&ki).unwrap();
    verknuepfe(&ki.join("KI-Kosten"), &daten.join("versteckt"));
    geht_nicht(&daten);

    // Der Schalter sagt, woran es liegt, und lässt sich nicht umlegen.
    let mut a = aufbau();
    a.zustand.umgebung = umgebung(&a.daten.wurzel.join("Konto"));
    let s = schalterstand(&a.zustand, Fassung::App);
    assert!(s.sichtbar && !s.an && s.hindernis.is_some_and(|h| h.contains("Datenordner enthält")));
    assert!(schalte(&a.zustand, Fassung::App, true).is_err() && pruefe(&a.zustand, Fassung::App).is_err());
    assert!(!a.daten.wurzel.join("Konto").exists());
}

#[test]
fn der_datenordner_zieht_nicht_ueber_den_schluessel() {
    let a = aufbau();
    let konto = a.tmp.path().join("Konto");
    let u = umgebung(&konto);
    let app_ordner = konto.join("Kaiserreich");
    assert!(pruefe_datenort(&u, &app_ordner).is_ok(), "noch liegt dort nichts von der KI");
    a.an();
    for neu in [&konto, &app_ordner, &app_ordner.join("ki")] {
        assert!(grund(pruefe_datenort(&u, neu)).contains("Wähle einen anderen"), "{}", neu.display());
    }
    assert!(pruefe_datenort(&u, &a.daten.wurzel).is_ok() && pruefe_datenort(&Default::default(), &konto).is_ok());
}

#[test]
fn ausschalten_wartet_auf_den_laufenden_auftrag() {
    let a = aufbau();
    a.an();
    trage_probe_ein(&a.zustand);
    assert!(grund(schalte(&a.zustand, Fassung::App, false)).contains("Es läuft noch ein Auftrag"));
    assert!(pruefe(&a.zustand, Fassung::App).is_ok());
    schalte(&a.zustand, Fassung::App, true).unwrap();
}

#[test]
fn nach_einem_absturz_raeumt_der_start_das_kostenbuch_auf() {
    let a = aufbau();
    let u = umgebung(&a.tmp.path().join("Konto"));
    raeume_auf(&u, Some(&a.daten.wurzel));
    assert!(!a.tmp.path().join("Konto").exists(), "ohne Kostenbuch entsteht nichts");
    let buch = a.an().kostenbuch();
    let jetzt = kaiserreich_kern::artikel::kopf::jetzt();
    for _ in 0..2 {
        let mut platz = buch.reserviere(jetzt, "x", "claude-sonnet-5-6", DOLLAR, None).unwrap();
        platz.sage_zu(jetzt).unwrap();
        std::mem::forget(platz);
    }
    // Ohne Ort oder im Datenordner bleibt es unberührt.
    raeume_auf(&u, None);
    raeume_auf(&Default::default(), Some(&a.daten.wurzel));
    raeume_auf(&u, Some(a.tmp.path()));
    assert_eq!(buch.uebersicht_jetzt().unwrap().reserviert, 2 * DOLLAR);
    // Auch wenn die KI inzwischen ausgeschaltet ist.
    schalte(&a.zustand, Fassung::App, false).unwrap();
    raeume_auf(&u, Some(&a.daten.wurzel));
    let b = buch.uebersicht_jetzt().unwrap();
    assert_eq!((b.reserviert, b.verbraucht), (0, 2 * DOLLAR), "es zählt der Höchstpreis");
    assert!(b.eintraege.iter().all(|e| e.ausgang == Ausgang::Abgebrochen));
    // Hatte der Server noch nicht zugesagt, ging sicher nichts hinaus.
    std::mem::forget(buch.reserviere(jetzt, "x", "claude-sonnet-5-6", DOLLAR, None).unwrap());
    raeume_auf(&u, Some(&a.daten.wurzel));
    let b = buch.uebersicht_jetzt().unwrap();
    assert_eq!((b.reserviert, b.verbraucht, b.eintraege[0].ausgang), (0, 2 * DOLLAR, Ausgang::Gescheitert));
}

/// K2: Schlüssel, Kostenbuch und Schalter kommen auf keinem Weg hinaus, auf dem
/// die App etwas aus dem Datenordner weitergibt.
#[cfg(all(windows, not(feature = "testversion")))]
#[test]
fn schluessel_und_kostenbuch_verlassen_das_windows_konto_nicht() {
    use kaiserreich_kern::export::Form;
    use kaiserreich_kern::fehlerbericht::Quelle;
    use kaiserreich_kern::geraete::{Geraeteschluessel, Wache};
    use kaiserreich_kern::sicherung::Anlass;
    use std::sync::atomic::AtomicBool;

    const SPUR: &str = "profil:spurnase";
    let w = starte();
    let s = w.spieler("bena");
    let d = &w.spielleitung;
    d.speichere_dienstzugang(&w.zugang).unwrap();
    let konto = w._tmp.path().join("Konto");
    let z = zustand(&konto, d);
    *sperre(&z.anmeldung) = Some(d.melde_an(PASSWORT, None, 0).unwrap());
    schalte(&z, Fassung::App, true).unwrap();
    let ort = pruefe(&z, Fassung::App).unwrap();
    let klar = lege_erfundenen_ab(&ort);
    let jetzt = kaiserreich_kern::artikel::kopf::jetzt();
    ort.kostenbuch().reserviere(jetzt, SPUR, "claude-sonnet-5-6", DOLLAR, None).unwrap().fertig(7).unwrap();
    ort.kostenbuch().setze_limits(kaiserreich_kern::ki::kosten::Limits { monat: DOLLAR, auftrag: DOLLAR }).unwrap();
    // Eine Meldung, die den Schlüssel wiederholt.
    crate::berichtbefehle::halte_fest(&z, Quelle::Kern, &format!("Abgelehnt: {klar}"), &format!("x-api-key {klar}"));

    // Alle Dateien eines Ordners, roh. Namen stehen auch in Zip-Dateien offen.
    fn sammle(o: &Path, aus: &mut Vec<(PathBuf, Vec<u8>)>) {
        for e in std::fs::read_dir(o).unwrap().flatten() {
            if e.path().is_dir() { sammle(&e.path(), aus) } else { aus.push((e.path(), std::fs::read(e.path()).unwrap())) }
        }
    }
    let verschlossen = std::fs::read(ort.schluesseldatei()).unwrap();
    let mut spuren: Vec<Vec<u8>> = [&klar[20..40], SPUR, "ki-schluessel", "ki-geraet", "KI-Kosten", "kosten.json", "limits.json", "zaehler.json", "schaetzung.json", SCHALTER].iter().map(|t| t.as_bytes().to_vec()).collect();
    spuren.push(verschlossen[verschlossen.len() - 24..].to_vec());
    let findet = |inhalt: &[u8], spur: &[u8]| inhalt.windows(spur.len()).any(|f| f == spur);
    let sauber = |weg: &str, ordner: &Path| {
        let mut alle = Vec::new();
        sammle(ordner, &mut alle);
        assert!(!alle.is_empty(), "{weg}: nichts zu durchsuchen");
        for (pfad, inhalt) in &alle {
            for spur in &spuren {
                let name = pfad.strip_prefix(ordner).unwrap().to_string_lossy();
                assert!(!findet(inhalt, spur) && !findet(name.as_bytes(), spur), "{weg}: {} in {}", String::from_utf8_lossy(spur), pfad.display());
            }
        }
        alle
    };
    // Die Suche fände sie: Am Ablageort stehen Kostenbuch und Verschlossenes.
    let mut da = Vec::new();
    sammle(&ort.wurzel, &mut da);
    assert!(da.iter().any(|(_, i)| findet(i, SPUR.as_bytes())) && da.iter().any(|(_, i)| findet(i, spuren.last().unwrap())));
    assert!(da.iter().all(|(_, i)| !findet(i, klar[20..40].as_bytes())), "auch dort nie offen");

    let nach = |name: &str| {
        let o = w._tmp.path().join("hinaus").join(name);
        std::fs::create_dir_all(&o).unwrap();
        o
    };
    // Sicherung. Dass Namen darin offen stehen, zeigt der Artikel.
    let o = nach("Sicherung");
    d.sichere(&o, Anlass::Hand, &Default::default()).unwrap().neu.expect("eine neue Sicherung");
    assert!(sauber("Sicherung", &o).iter().any(|(_, i)| findet(i, b"Hafen.md")));
    // Export in beiden Formen.
    for (name, form) in [("Export", Form::WieGespeichert), ("Export offen", Form::Klartext)] {
        let o = nach(name);
        d.exportiere_als(form, &o, &[], &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        assert!(sauber(name, &o).iter().any(|(_, i)| findet(i, b"Hafen.md")));
    }
    // Abgleich zwischen den PCs: was hinaufginge, Datei für Datei.
    let haupt = sperre(&z.anmeldung).as_ref().unwrap().schluessel.clone();
    let (bestand, zu_gross, unlesbar) = d.geraetedateien(&Geraeteschluessel::aus(&haupt), &Wache::default()).unwrap();
    assert!(!bestand.is_empty() && zu_gross.is_empty() && unlesbar.is_empty());
    for (rel, l) in &bestand {
        assert!(l.pfad.starts_with(&d.wurzel) && !l.pfad.starts_with(&konto), "{rel}");
        assert!(spuren.iter().all(|spur| !findet(rel.as_bytes(), spur)), "{rel}");
    }
    // Spielerpaket als Datei, und das Archiv der Spieler auf einem echten Dienst.
    let o = nach("Paket");
    d.erstelle_spielerpaket(&s.kennung, &o, true, crate::geraet::jetzt()).unwrap();
    sauber("Spielerpaket", &o);
    assert!(w.hochladen().neue_teile > 0);
    sauber("Dienst", w.dienstdaten.parent().unwrap());
    w.hole(&s);
    sauber("PC des Spielers", &s.daten.wurzel);
    // Fehlerbericht, roh und beide Fassungen zum Weitergeben.
    let o = nach("Bericht");
    let bericht = d.fehlerbericht();
    assert!(bericht.als_text().contains("Abgelehnt"));
    std::fs::write(o.join("roh.txt"), bericht.als_text()).unwrap();
    bericht.speichere_als(&o.join("bericht.txt")).unwrap();
    for datei in crate::debugbefehle::probe_berichtsinhalt(&z).unwrap() {
        std::fs::write(o.join(datei.name), datei.inhalt).unwrap();
    }
    sauber("Fehlerbericht", &o);
    // Und im Datenordner selbst, aus dem all das kommt.
    sauber("Datenordner", &d.wurzel);
}

/// Jeder Befehl der KI fragt zuerst, ob er darf. Ein neuer fällt hier auf.
#[test]
fn jeder_ki_befehl_fragt_nach_dem_zugang() {
    let quellen = [include_str!("kibefehle.rs"), include_str!("kiauftraege.rs"), include_str!("kiverwaltung.rs"), include_str!("kibilder.rs"), include_str!("kizaehler.rs"), include_str!("kigespraech.rs")];
    let mut zahl = 0;
    for quelle in quellen {
        let ohne_tests = quelle.split("#[cfg(test)]").next().unwrap();
        for befehl in ohne_tests.split("#[tauri::command]").skip(1) {
            let rumpf = &befehl[..befehl.find("\n}\n").unwrap()];
            let name = rumpf.split("fn ").nth(1).unwrap().split('(').next().unwrap();
            assert!(name.starts_with("ki_"), "{name}: sonst gälte die Sperre für Spieler nicht");
            let wege = ["im_hintergrund(app", "darf(&zustand)", "kiplatz::zugang(&zustand", "kiplatz::schalterstand(&zustand", "kiplatz::schalte(&zustand"];
            assert!(wege.iter().any(|weg| rumpf.contains(weg)), "{name} fragt nicht nach dem Zugang");
            zahl += 1;
        }
    }
    assert!(zahl >= 40, "{zahl}");
}

/// Nur `kibefehle.rs` baut die Verbindung zu Claude, und Bezahltes geht dort
/// allein über `zum_senden`. So gelangt nichts an der Sendesperre vorbei.
#[test]
fn nur_eine_stelle_verbindet_sich_zum_senden() {
    let mut funde = Vec::new();
    for e in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".rs") || name.ends_with("tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(e.path()).unwrap();
        for zeile in text.split("mod tests {").next().unwrap().lines().filter(|z| z.contains("Claude::neu(")) {
            funde.push(format!("{name}: {}", zeile.trim()));
        }
    }
    funde.sort();
    assert_eq!(funde.len(), 2, "{funde:?}");
    assert!(funde.iter().all(|f| f.starts_with("kibefehle.rs")), "{funde:?}");
    assert!(funde[0].contains("None => Ok(Claude::neu(") && funde[1].contains(".modelle()?"), "{funde:?}");
}

/// Ohne Server oder ohne Admin-Schutz gibt es die KI nicht mehr. Der Schlüssel
/// liegt aber noch auf diesem PC, und die Spielleitung kann ihn löschen.
#[test]
fn der_schluessel_laesst_sich_auch_ohne_server_und_schutz_entfernen() {
    let a = aufbau();
    let datei = a.an().schluesseldatei();
    let entfernbar = |z: &Zustand| (zum_entfernen(z, &Fassung::App).is_ok(), schalterstand(z, Fassung::App));
    let nur_knopf = |schluessel| Schalterstand { sichtbar: false, an: false, schluessel, hindernis: None };
    a.daten.entferne_dienstzugang().unwrap();
    assert_eq!(entfernbar(&a.zustand), (false, nur_knopf(false)), "ohne Schlüssel kein Knopf");
    std::fs::write(&datei, "x").unwrap();
    assert_eq!(entfernbar(&a.zustand), (true, nur_knopf(true)));
    assert!(pruefe(&a.zustand, Fassung::App).is_err() && zugang(&a.zustand, Fassung::App).is_err(), "mehr geht nicht auf");
    // Weder für Spieler noch gesperrt noch in der Testversion.
    *sperre(&a.zustand.betrachter) = Betrachter::Zuschauer;
    assert_eq!(entfernbar(&a.zustand), (false, nur_knopf(false)));
    *sperre(&a.zustand.betrachter) = Betrachter::Spielleiter;
    let anmeldung = sperre(&a.zustand.anmeldung).take();
    assert_eq!(entfernbar(&a.zustand), (false, nur_knopf(false)));
    *sperre(&a.zustand.anmeldung) = anmeldung;
    assert!(zum_entfernen(&a.zustand, &a.fassungen()[1]).is_err());

    // Eine Welt ganz ohne Schutz auf demselben PC.
    let daten = Datenordner::neu(a.tmp.path().join("Offen"));
    daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
    let offen = zustand(&a.tmp.path().join("Konto"), &daten);
    assert_eq!(zum_entfernen(&offen, &Fassung::App).unwrap(), datei);
    assert_eq!(entfernbar(&offen), (true, nur_knopf(true)));
}
