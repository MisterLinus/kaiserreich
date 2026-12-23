//! 0.4.9 von Ende zu Ende: Zwangs-Reset, neue Einladung im alten Ordner und
//! die Anmeldung ohne Server, mit einem echten Dienst auf diesem PC. Alle
//! Konten, Passwörter und Inhalte sind erfunden.

use super::*;
use crate::archivbefehle::tests::{K, Spieler, Welt, alles, starte};
use crate::cloudbefehle::{gleiche_ab, merke_passwort};
use crate::kontenbefehle::uebernimm_spieler;
use kaiserreich_kern::cloud::Wer;
use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung};
use kaiserreich_kern::leseecke::{LeseEcke, Notiz};

const ALT: &str = "bena Passwort 1";
const NEU: &str = "bena Passwort 2";
const PRIVAT: &str = "Spinnennetz im Keller";
const DANACH: &str = "nach dem Reset";

fn app(w: &Welt, d: &Datenordner, geraet: &str) -> Zustand {
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join(geraet).join("ort.toml")), ..Default::default() };
    Zustand::neu(umgebung, Some(Datenort { pfad: d.wurzel.clone(), art: Ortsart::Gewaehlt }), false)
}

/// Wie `hinein`, ohne Fenster.
fn tritt_ein(z: &Zustand, d: &Datenordner, a: Spieleranmeldung, sitzung: Option<&str>, passwort: &str, altes: Option<&str>) {
    let konto = a.konto.clone();
    crate::schutzbefehle::vergiss_anmeldung(z);
    uebernimm_spieler(z, a, altes);
    match sitzung {
        Some(s) => geraet::lege_sitzung_ab(z, d, s).unwrap(),
        None => geraet::vergiss_sitzung(z, d),
    }
    merke_passwort(z, &konto, passwort, altes);
}

/// Bena mit der Welt, einer Notiz „Nur für mich“, einem Favoriten und einer
/// abgeglichenen Cloud.
fn bena(w: &Welt, verschluesselt: bool) -> (Spieler, Zustand) {
    let s = w.spieler("bena");
    w.hochladen();
    w.hole(&s);
    let z = app(w, &s.daten, "pc1");
    let mut e = s.daten.lies_einstellungen().unwrap();
    e.cloud.verschluesselt = verschluesselt;
    s.daten.speichere_einstellungen(&e).unwrap();
    tritt_ein(&z, &s.daten, s.anmeldung.clone(), Some(&s.sitzung), ALT, None);
    schreibe(&s.daten, "n1", PRIVAT);
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    (s, z)
}

fn nutzer(d: &Datenordner) -> String {
    Wer::Spieler(d.spielerkennung().unwrap()).nutzer()
}

fn ecke(d: &Datenordner) -> LeseEcke {
    let b = d.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist da");
    b.lese_ecke(&nutzer(d)).unwrap()
}

fn schreibe(d: &Datenordner, id: &str, text: &str) {
    let b = d.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist da");
    let mut e = b.lese_ecke(&nutzer(d)).unwrap();
    e.favoriten = vec!["hafen0001".into()];
    e.notizen.push(Notiz {
        id: id.into(),
        artikel: String::new(),
        praesentation: String::new(),
        folie: None,
        text: text.into(),
        fuer_admin: false,
        geaendert: kaiserreich_kern::artikel::kopf::jetzt(),
    });
    b.speichere_lese_ecke(&nutzer(d), e).unwrap();
}

fn texte(d: &Datenordner) -> Vec<String> {
    let mut t: Vec<String> = ecke(d).notizen.into_iter().map(|n| n.text).collect();
    t.sort();
    t
}

/// Zwangs-Reset bei der Spielleitung, zum Server geschickt. Liefert den Code.
fn reset(w: &Welt, konto: &Kennung) -> String {
    let brief = w.spielleitung.setze_konto_zurueck(konto, jetzt()).unwrap();
    fk::gleiche_ab(&w.fern(), &w.spielleitung, &w.zugang, None).unwrap();
    w.hochladen();
    brief.startkennwort
}

fn nimm_an(w: &Welt, d: &Datenordner, code: &str, altes: Option<&str>) -> Result<(Spieleranmeldung, String), Fehler> {
    let blick = fk::oeffne_einladung(&w.fern(), code, jetzt())?;
    fk::pruefe_einladung(d, &blick, altes)?;
    fk::nimm_einladung_an(&w.fern(), d, code, &blick, NEU, K, jetzt()).map(|(a, b)| (a, b.sitzung))
}

/// Holt den Wiki-Stand mit der neuen Sitzung.
fn hole(w: &Welt, s: &Spieler, a: &Spieleranmeldung, sitzung: &str) {
    w.hole(&Spieler { daten: s.daten.clone(), sitzung: sitzung.into(), kennung: a.konto.clone(), anmeldung: a.clone() });
}

fn nichts_offen(d: &Datenordner) {
    let da = alles(&d.wurzel);
    for wort in [ALT, NEU, PRIVAT, DANACH] {
        assert!(!da.contains(&wort.to_lowercase()), "„{wort}“ steht lesbar im Datenordner");
    }
}

#[test]
fn neue_einladung_im_alten_ordner_mit_altem_passwort() {
    for verschluesselt in [false, true] {
        let w = starte();
        let (s, z) = bena(&w, verschluesselt);
        // Der Server meldet ihn ab, die App sperrt sich.
        crate::schutzbefehle::vergiss_anmeldung(&z);
        let code = reset(&w, &s.kennung);
        assert!(fk::melde_an(&w.fern(), &s.daten, "bena", ALT, None, K, jetzt()).is_err(), "das alte Passwort gilt nicht mehr");
        // Ein Tippfehler im alten Passwort verbraucht die Einladung nicht.
        assert!(matches!(nimm_an(&w, &s.daten, &code, Some("vertippt")), Err(Fehler::AltesPasswortFalsch)));
        let (a, sitzung) = nimm_an(&w, &s.daten, &code, Some(ALT)).unwrap();
        tritt_ein(&z, &s.daten, a.clone(), Some(&sitzung), NEU, Some(ALT));
        hole(&w, &s, &a, &sitzung);
        assert_eq!(texte(&s.daten), vec![PRIVAT]);
        assert_eq!(ecke(&s.daten).favoriten, vec!["hafen0001"]);
        assert_eq!(lage(&z).unwrap().alte_daten, None);

        // Die Cloud läuft weiter, auch mit einer neuen Notiz.
        schreibe(&s.daten, "n2", DANACH);
        assert_eq!(gleiche_ab(&z, jetzt()).unwrap().unwrap().hochgeladen, verschluesselt, "„Nur für mich“ geht nur verschlüsselt in die Cloud");
        assert_eq!(lage(&z).unwrap().alte_daten, None);
        nichts_offen(&s.daten);
        assert!(!alles(&w.dienstdaten).contains(&PRIVAT.to_lowercase()));

        // Ein frisches Gerät bekommt verschlüsselt alles, sonst die Favoriten.
        let d2 = Datenordner::neu(w._tmp.path().join("pc2-daten"));
        let (a2, brief) = fk::melde_an(&w.fern(), &d2, "bena", NEU, None, K, jetzt()).unwrap();
        let z2 = app(&w, &d2, "pc2");
        tritt_ein(&z2, &d2, a2.clone(), Some(&brief.sitzung), NEU, None);
        w.hole(&Spieler { daten: d2.clone(), sitzung: brief.sitzung, kennung: a2.konto.clone(), anmeldung: a2 });
        gleiche_ab(&z2, jetzt()).unwrap().unwrap();
        assert_eq!(ecke(&d2).favoriten, vec!["hafen0001"]);
        assert_eq!(texte(&d2), if verschluesselt { vec![PRIVAT, DANACH] } else { vec![] });
    }
}

#[test]
fn ohne_altes_passwort_geht_die_anmeldung_und_das_alte_bleibt_liegen() {
    for verschluesselt in [false, true] {
        let w = starte();
        let (s, z) = bena(&w, verschluesselt);
        // Der Server meldet ihn ab, die App sperrt sich.
        crate::schutzbefehle::vergiss_anmeldung(&z);
        let code = reset(&w, &s.kennung);
        let (a, sitzung) = nimm_an(&w, &s.daten, &code, None).unwrap();
        tritt_ein(&z, &s.daten, a.clone(), Some(&sitzung), NEU, None);
        let alte = lage(&z).unwrap().alte_daten.expect("die App sagt es");
        assert!(alte.dateien > 0 && alte.oeffenbar);
        hole(&w, &s, &a, &sitzung);
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        schreibe(&s.daten, "n2", DANACH);
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        // Was offen in der Cloud lag, ist gleich wieder da.
        assert_eq!(ecke(&s.daten).favoriten, vec!["hafen0001"]);
        assert_eq!(texte(&s.daten), vec![DANACH]);
        assert!(lage(&z).unwrap().alte_daten.is_some());

        assert!(matches!(oeffne_alte_daten(&z, "vertippt"), Err(Fehler::AltesPasswortFalsch)));
        oeffne_alte_daten(&z, ALT).unwrap();
        assert_eq!(texte(&s.daten), vec![PRIVAT, DANACH]);
        assert_eq!(lage(&z).unwrap().alte_daten, None);
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        assert_eq!(texte(&s.daten), vec![PRIVAT, DANACH]);
        nichts_offen(&s.daten);
    }
}

#[test]
fn einladung_auf_einem_anderen_geraet_angenommen() {
    let w = starte();
    let (s, z) = bena(&w, true);
    // Der Server meldet ihn ab, die App sperrt sich.
    crate::schutzbefehle::vergiss_anmeldung(&z);
    let code = reset(&w, &s.kennung);
    let d2 = Datenordner::neu(w._tmp.path().join("pc2-daten"));
    let z2 = app(&w, &d2, "pc2");
    let (a2, sitzung2) = nimm_an(&w, &d2, &code, None).unwrap();
    tritt_ein(&z2, &d2, a2.clone(), Some(&sitzung2), NEU, None);
    w.hole(&Spieler { daten: d2.clone(), sitzung: sitzung2, kennung: a2.konto.clone(), anmeldung: a2 });
    let mut e = d2.lies_einstellungen().unwrap();
    e.cloud.verschluesselt = true;
    d2.speichere_einstellungen(&e).unwrap();
    schreibe(&d2, "n2", DANACH);
    gleiche_ab(&z2, jetzt()).unwrap().unwrap();

    // Am alten PC genügt danach das neue Passwort.
    let (a, brief) = fk::melde_an(&w.fern(), &s.daten, "bena", NEU, None, K, jetzt()).unwrap();
    tritt_ein(&z, &s.daten, a.clone(), Some(&brief.sitzung), NEU, None);
    assert!(lage(&z).unwrap().alte_daten.unwrap().oeffenbar);
    hole(&w, &s, &a, &brief.sitzung);
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    assert_eq!(texte(&s.daten), vec![DANACH], "die Notiz vom anderen Gerät ist da");
    oeffne_alte_daten(&z, ALT).unwrap();
    assert_eq!(texte(&s.daten), vec![PRIVAT, DANACH]);
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    gleiche_ab(&z2, jetzt()).unwrap().unwrap();
    assert_eq!(texte(&d2), vec![PRIVAT, DANACH], "und umgekehrt");
}

#[test]
fn eine_einladung_fuer_jemand_anderen_aendert_nichts() {
    let w = starte();
    let (s, _z) = bena(&w, false);
    let vorher = s.daten.spielerakte().unwrap();
    let b = w.spielleitung.lege_konto_an_mit("cedo", "", &[], jetzt(), K, K).unwrap();
    fk::gleiche_ab(&w.fern(), &w.spielleitung, &w.zugang, None).unwrap();
    assert!(matches!(nimm_an(&w, &s.daten, &b.startkennwort, None), Err(Fehler::EinladungFremd)));
    assert_eq!(s.daten.spielerakte().unwrap(), vorher);

    // Lehnt der Server ab, bleibt ein leerer Ordner leer.
    let blick = fk::oeffne_einladung(&w.fern(), &b.startkennwort, jetzt()).unwrap();
    let (d, d2) = (Datenordner::neu(w._tmp.path().join("cedo")), Datenordner::neu(w._tmp.path().join("cedo2")));
    fk::nimm_einladung_an(&w.fern(), &d, &b.startkennwort, &blick, NEU, K, jetzt()).unwrap();
    assert!(matches!(fk::nimm_einladung_an(&w.fern(), &d2, &b.startkennwort, &blick, NEU, K, jetzt()), Err(Fehler::CodeBenutzt)));
    assert!(!d2.ist_spielerordner() && d2.spielerzugang().is_none());
    // Antwortet er gar nicht, bleibt der Ordner, wo das Konto wohnt, unverändert.
    let code = reset(&w, &s.kennung);
    let blick = fk::oeffne_einladung(&w.fern(), &code, jetzt()).unwrap();
    let weg = Fern::probe("http://127.0.0.1:1", kaiserreich_kern::APP_VERSION);
    assert!(matches!(fk::nimm_einladung_an(&weg, &s.daten, &code, &blick, NEU, K, jetzt()), Err(Fehler::ServerWeg { .. })));
    assert_eq!(s.daten.spielerakte().unwrap(), vorher);
}

#[test]
fn ohne_sitzung_beim_server_laesst_sich_am_konto_nichts_aendern() {
    let w = starte();
    let (s, z) = bena(&w, false);
    assert!(pruefe_sitzung(&z).is_ok() && !lage(&z).unwrap().nur_hier);
    // Gesperrt, der Server ist weg, die Anmeldung gilt nur auf diesem PC.
    let zugang = s.daten.spielerzugang().unwrap();
    s.daten.speichere_spielerzugang(&kaiserreich_kern::dienstzugang::Spielerzugang { adresse: "http://127.0.0.1:1".into(), ..zugang.clone() }).unwrap();
    let a = s.daten.melde_spieler_an("bena", ALT, None, None, jetzt()).unwrap();
    tritt_ein(&z, &s.daten, a, None, ALT, None);
    assert!(matches!(pruefe_sitzung(&z), Err(Fehler::ServerAnmeldungNoetig)));
    assert!(!server_ist_wieder_da(&z));
    let l = lage(&z).unwrap();
    assert!(l.nur_hier && !l.server_da);
    // Er ist wieder da: Das sagt die App genau einmal, ändern lässt sich noch nichts.
    s.daten.speichere_spielerzugang(&zugang).unwrap();
    assert!(server_ist_wieder_da(&z));
    assert!(!server_ist_wieder_da(&z));
    assert!(lage(&z).unwrap().server_da);
    assert!(pruefe_sitzung(&z).is_err());
    // Neu angemeldet geht alles wieder.
    let (a, brief) = fk::melde_an(&w.fern(), &s.daten, "bena", ALT, None, K, jetzt()).unwrap();
    tritt_ein(&z, &s.daten, a, Some(&brief.sitzung), ALT, None);
    assert!(pruefe_sitzung(&z).is_ok() && !lage(&z).unwrap().server_da);
}
