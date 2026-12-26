use super::*;
use crate::datenordner::Art;
use crate::krypto::Kosten;

/// Ein Archiv, wie es der Dienst herausgibt, mit einer Datei darin.
fn archiv(inhalt: &[u8]) -> Vec<u8> {
    let mut a = KENNUNG.to_vec();
    a.extend_from_slice(&5u16.to_le_bytes());
    a.extend_from_slice(b"a.bin");
    a.extend_from_slice(&(inhalt.len() as u64).to_le_bytes());
    a.extend_from_slice(inhalt);
    a.extend_from_slice(&0u16.to_le_bytes());
    let summe = Sha256::digest(&a);
    a.extend_from_slice(&summe);
    a
}

fn ordner() -> (tempfile::TempDir, Datenordner, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
    let basis = tmp.path().join("Sicherungen");
    (tmp, daten, basis)
}

const TAG: i64 = ABSTAND;
const START: i64 = 1_797_000_000;

#[test]
fn der_zugang_speichert_nur_einen_fingerabdruck_fuer_den_server() {
    let z = Dienstzugang::neu("https://Beispiel.test/").unwrap();
    assert_eq!(z.adresse, "https://beispiel.test");
    assert_eq!(z.schluessel.len(), 64);
    assert_eq!(z.fingerabdruck().len(), 64);
    assert_ne!(z.fingerabdruck(), z.schluessel);
    assert_ne!(
        Dienstzugang::neu("https://beispiel.test")
            .unwrap()
            .schluessel,
        z.schluessel,
        "jeder Zugang ist neu"
    );
    for schlecht in [
        "http://beispiel.test",
        "https://",
        "https://a.test/pfad",
        "https://nutzer@a.test",
        "ftp://a.test",
        "https://a.test?x=1",
    ] {
        assert!(
            matches!(
                Dienstzugang::neu(schlecht),
                Err(Fehler::AdresseNichtErlaubt)
            ),
            "{schlecht}"
        );
    }
}

#[test]
fn der_zugang_liegt_bei_eingeschaltetem_schutz_verschluesselt() {
    let (_tmp, daten, _) = ordner();
    assert_eq!(daten.dienstzugang().unwrap(), None);
    let (schluessel, _) = daten
        .richte_schutz_ein_mit("Passwort für den Test", Kosten::PROBE, Kosten::PROBE)
        .unwrap();
    daten.schliesse_auf(&schluessel);
    daten
        .setze_verschluesselung(&schluessel, true, &mut |_, _| {})
        .unwrap();
    let z = Dienstzugang::neu(STANDARD_ADRESSE).unwrap();
    // Der Testserver gehört allein der Testversion.
    for test in [TESTADRESSE, "https://TEST.kaiserreich-pen-and-paper.de:443"] {
        assert_eq!(pruefe_adresse(test).is_ok(), cfg!(feature = "messwelt"), "{test}");
    }
    daten.speichere_dienstzugang(&z).unwrap();
    let roh = fs::read(daten.wurzel.join(DATEI)).unwrap();
    assert!(krypto::ist_verschluesselt(&roh));
    assert!(!String::from_utf8_lossy(&roh).contains(&z.schluessel));
    assert_eq!(daten.dienstzugang().unwrap(), Some(z));
    daten.entferne_dienstzugang().unwrap();
    assert_eq!(daten.dienstzugang().unwrap(), None);
}

#[test]
fn faellig_ist_ein_stand_nach_einem_tag_und_es_bleiben_vierzehn() {
    let (_tmp, daten, basis) = ordner();
    assert!(
        daten.ruecksicherung_faellig(&basis, START),
        "ohne Stand ist einer fällig"
    );
    let r = daten
        .speichere_ruecksicherung(&basis, &mut &archiv(b"erster Stand")[..], START)
        .unwrap();
    assert!(r.datei.starts_with("server-") && r.datei.ends_with(".krs"));
    assert_eq!(daten.ruecksicherungen(&basis)[0].zeit, START);
    assert!(!daten.ruecksicherung_faellig(&basis, START + TAG - 60));
    assert!(daten.ruecksicherung_faellig(&basis, START + TAG));
    for tag in 1..20 {
        daten
            .speichere_ruecksicherung(
                &basis,
                &mut &archiv(format!("Stand {tag}").as_bytes())[..],
                START + tag * TAG,
            )
            .unwrap();
    }
    let liste = daten.ruecksicherungen(&basis);
    assert_eq!(liste.len(), BEHALTEN);
    assert_eq!(liste[0].zeit, START + 19 * TAG, "der neueste steht oben");
    assert_eq!(
        liste[BEHALTEN - 1].zeit,
        START + 6 * TAG,
        "die ältesten sind weg"
    );
}

#[test]
fn staende_aus_der_zukunft_halten_die_sicherung_nicht_an() {
    let (_tmp, daten, basis) = ordner();
    let sichere = |zeit: i64| {
        daten
            .speichere_ruecksicherung(&basis, &mut &archiv(b"Stand")[..], zeit)
            .unwrap()
    };
    // Die Uhr ging vor, länger als Stände aufgehoben werden.
    for tag in 0..=BEHALTEN as i64 {
        sichere(START + (300 + tag) * TAG);
    }
    for tag in 0..3 {
        let jetzt = START + tag * TAG;
        assert!(daten.ruecksicherung_faellig(&basis, jetzt), "Tag {tag}");
        let r = sichere(jetzt);
        assert!(daten.ruecksicherungen(&basis).iter().any(|x| x.datei == r.datei));
        assert!(!daten.ruecksicherung_faellig(&basis, jetzt + 60), "Tag {tag}");
    }
    let echte = daten.ruecksicherungen(&basis).iter().filter(|r| r.zeit < START + 10 * TAG).count();
    assert_eq!(echte, 3, "auch die älteren echten bleiben");
}

#[test]
fn ein_stand_kommt_verschluesselt_an_und_genau_so_zurueck() {
    let (_tmp, daten, basis) = ordner();
    let (schluessel, _) = daten
        .richte_schutz_ein_mit("Passwort für den Test", Kosten::PROBE, Kosten::PROBE)
        .unwrap();
    daten.schliesse_auf(&schluessel);
    daten
        .setze_verschluesselung(&schluessel, true, &mut |_, _| {})
        .unwrap();
    let original = archiv(b"geheime Daten der Spieler: xylofant");
    let r = daten
        .speichere_ruecksicherung(&basis, &mut &original[..], START)
        .unwrap();
    let roh = fs::read(daten.ruecksicherungsfach(&basis).unwrap().join(&r.datei)).unwrap();
    assert!(
        krypto::ist_verschluesselt(&roh),
        "auf dem PC liegt der Stand verschlüsselt"
    );
    assert!(!String::from_utf8_lossy(&roh).contains("xylofant"));
    let mut zurueck = Vec::new();
    daten
        .schreibe_ruecksicherung_nach(&basis, &r.datei, &mut zurueck)
        .unwrap();
    assert_eq!(zurueck, original);
    assert!(matches!(
        daten.schreibe_ruecksicherung_nach(&basis, "../x.krs", &mut Vec::new()),
        Err(Fehler::SicherungFehlt)
    ));
}

#[test]
fn ein_unvollstaendiger_stand_wird_nicht_behalten() {
    let (_tmp, daten, basis) = ordner();
    let gut = archiv(&vec![3u8; 100_000]);
    let mut kaputt = gut.clone();
    kaputt[5000] ^= 1;
    for schlecht in [
        &gut[..gut.len() - 1],
        &kaputt[..],
        b"<html>Fehler</html>".as_slice(),
        &[][..],
    ] {
        assert!(
            daten
                .speichere_ruecksicherung(&basis, &mut &schlecht[..], START)
                .is_err()
        );
    }
    assert!(daten.ruecksicherungen(&basis).is_empty());
    let fach = daten.ruecksicherungsfach(&basis).unwrap();
    assert_eq!(fs::read_dir(&fach).unwrap().count(), 0, "keine Reste");
    assert!(
        daten.ruecksicherung_faellig(&basis, START),
        "es bleibt fällig"
    );
}

#[test]
fn ein_zugang_mit_der_frueheren_com_adresse_zeigt_auf_de() {
    let (_tmp, daten, _) = ordner();
    let mut z = Dienstzugang::neu("https://kaiserreich-pen-and-paper.com").unwrap();
    let schluessel = z.schluessel.clone();
    daten.speichere_dienstzugang(&z).unwrap();
    let gelesen = daten.dienstzugang().unwrap().unwrap();
    assert_eq!(gelesen.adresse, "https://kaiserreich-pen-and-paper.de");
    assert_eq!(
        gelesen.schluessel, schluessel,
        "der Schlüssel bleibt, kein neuer Fingerabdruck"
    );
    z.adresse = "https://andere.test".into();
    daten.speichere_dienstzugang(&z).unwrap();
    assert_eq!(
        daten.dienstzugang().unwrap().unwrap().adresse,
        "https://andere.test",
        "andere Adressen bleiben"
    );
    let s = Spielerzugang {
        adresse: "https://kaiserreich-pen-and-paper.com".into(),
        name: "bena".into(),
        konto: "k".into(),
    };
    daten.speichere_spielerzugang(&s).unwrap();
    assert_eq!(
        daten.spielerzugang().unwrap().adresse,
        "https://kaiserreich-pen-and-paper.de"
    );
}

#[test]
fn teile_kommen_nur_einmal_und_beim_zurueckspielen_wieder_hinein() {
    let (_tmp, daten, basis) = ordner();
    let r = daten
        .speichere_ruecksicherung(&basis, &mut &archiv(b"Konten")[..], START)
        .unwrap();
    let (a, b) = ("0".repeat(32), "a".repeat(32));
    let liste = vec![a.clone(), b.clone()];
    assert_eq!(daten.fehlende_sicherungsteile(&basis, &liste), liste);
    daten
        .speichere_sicherungsteil(&basis, &a, b"verschlossener Teil A")
        .unwrap();
    assert_eq!(
        daten.fehlende_sicherungsteile(&basis, &liste),
        vec![b.clone()]
    );
    assert!(daten.speichere_sicherungsteil(&basis, "../x", b"").is_err());
    daten
        .speichere_sicherungsteil(&basis, &b, b"verschlossener Teil B")
        .unwrap();
    daten
        .merke_sicherungsteile(&basis, &r.datei, &liste)
        .unwrap();

    // Zurückgespielt wird ein ganzes Archiv: das kleine plus die Teile.
    let mut aus = Vec::new();
    daten
        .schreibe_ruecksicherung_nach(&basis, &r.datei, &mut aus)
        .unwrap();
    assert!(aus.starts_with(KENNUNG));
    let (rumpf, summe) = aus.split_at(aus.len() - 32);
    assert_eq!(
        Sha256::digest(rumpf)[..],
        summe[..],
        "der Fingerabdruck stimmt"
    );
    let text = String::from_utf8_lossy(&aus);
    assert!(text.contains(&format!("spielerarchiv/teile/{a}")));
    assert!(text.contains("verschlossener Teil B"));
    assert!(
        text.contains("a.bin"),
        "das kleine Archiv steckt ganz darin"
    );

    // Braucht kein Stand einen Teil mehr, verschwindet er.
    daten
        .merke_sicherungsteile(&basis, &r.datei, std::slice::from_ref(&b))
        .unwrap();
    assert_eq!(daten.fehlende_sicherungsteile(&basis, &liste), vec![a]);
}
