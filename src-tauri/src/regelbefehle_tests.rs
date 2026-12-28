//! Das Regelwerk in der App: wer darf, Entwurf, Übernehmen. Alles erfunden.

use super::*;
use kaiserreich_kern::bruch::Bruch;
use kaiserreich_kern::datenordner::{Datenordner, Datenort, Ortsart, Umgebung};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::krypto::Kosten;
use kaiserreich_kern::regelwerk::{Eintrag, Glied};
use kaiserreich_kern::sicht::Betrachter;

fn starte() -> (tempfile::TempDir, Zustand) {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let (anmeldung, _) = daten.richte_schutz_ein_mit("erfundenes Passwort", Kosten::PROBE, Kosten::PROBE).unwrap();
    daten.schliesse_auf(&anmeldung);
    let umgebung = Umgebung { merkdatei: Some(tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.anmeldung) = Some(anmeldung);
    (tmp, z)
}

fn garten() -> Entwurf {
    let e = |id: &str, liste: &str, name: &str| Eintrag { id: id.into(), liste: liste.into(), name: name.into(), ..Default::default() };
    let beet = Eintrag { formel: vec![Glied { von: "level".into(), faktor: Bruch::from(2), ..Default::default() }], ..e("beet", "wert", "Beet") };
    Entwurf { eintraege: vec![e("wuchs", "grundwert", "Wuchs"), beet, e("volk-rueben", "volk", "Rüben")], notiz: "Erste".into(), ..Default::default() }
}

#[test]
fn entwurf_pruefen_uebernehmen_und_zurueckholen() {
    let (tmp, z) = starte();
    let anmeldung = sperre(&z.anmeldung).clone().unwrap();
    z.datenordner().unwrap().setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
    assert!(stand(&z).unwrap().eintraege.is_empty(), "die App bringt keine Regeln mit");
    let e = garten();
    speichere(&z, &e).unwrap();
    assert_eq!(stand(&z).unwrap().entwurf, e, "der Entwurf übersteht einen Neustart");
    assert!(stand(&z).unwrap().eintraege.is_empty(), "ein Entwurf gilt noch nicht");
    let wahl = Figurwahl { level: 4, ..Default::default() };
    assert!(probe(&z, &wahl, None).unwrap().wert("beet").is_none());
    assert_eq!(probe(&z, &wahl, Some(&e)).unwrap().wert("beet").unwrap().zahl, 8);

    assert!(uebernimm(&z, &e, "falsch").is_err());
    let stempel = hier(&z).unwrap().0.pruefe(&e).unwrap().stand;
    let neu = uebernimm(&z, &e, &stempel).unwrap();
    assert_eq!((neu.eintraege.len(), neu.verlauf.len()), (3, 1));
    assert!(neu.entwurf.ist_leer() && neu.verdraengt.is_empty());

    let e2 = Entwurf { entfernt: vec!["volk-rueben".into()], ..Default::default() };
    let stempel = hier(&z).unwrap().0.pruefe(&e2).unwrap().stand;
    assert_eq!(uebernimm(&z, &e2, &stempel).unwrap().eintraege.len(), 2);
    let zurueck = als_entwurf(&z, |o| o.aus_fassung(&neu.verlauf[0].id)).unwrap();
    assert_eq!(zurueck.eintraege.len(), 2, "auch Zurückholen ist erst ein Entwurf");
    assert_eq!(zurueck.entwurf.eintraege[0].id, "volk-rueben");
    let roh = std::fs::read(tmp.path().join("Daten/regelwerk/grund/regeln.json")).unwrap();
    assert!(kaiserreich_kern::krypto::ist_verschluesselt(&roh));
}

#[test]
fn eine_falsche_datei_aendert_nichts() {
    let (tmp, z) = starte();
    speichere(&z, &garten()).unwrap();
    let datei = tmp.path().join("falsch.json");
    std::fs::write(&datei, "{\"name\":\"kein Regelwerk\"}").unwrap();
    assert!(als_entwurf(&z, |o| aus_datei(o, &datei)).is_err());
    assert_eq!(stand(&z).unwrap().entwurf, garten());
}

#[test]
fn spieler_und_abgemeldete_kommen_nicht_heran() {
    let (_tmp, z) = starte();
    speichere(&z, &garten()).unwrap();
    let zu = |z: &Zustand| {
        assert!(matches!(stand(z), Err(Fehler::NurSpielleitung)));
        assert!(matches!(speichere(z, &Entwurf::default()), Err(Fehler::NurSpielleitung)));
        assert!(matches!(uebernimm(z, &garten(), ""), Err(Fehler::NurSpielleitung)));
        assert!(matches!(probe(z, &Figurwahl::default(), None), Err(Fehler::NurSpielleitung)));
        assert!(matches!(muster(z, &[Figurwahl::default()], None, None), Err(Fehler::NurSpielleitung)));
        assert!(matches!(vergleiche(z, &[]), Err(Fehler::NurSpielleitung)));
    };
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: Kennung::neu(), gruppen: vec![] };
    zu(&z);
    // Lesen dürfen Spieler die Regeln, die bei ihnen ankamen, sonst nichts.
    assert_eq!(crate::rollen::FUER_SPIELER.iter().filter(|b| b.starts_with("regelwerk")).collect::<Vec<_>>(), [&"regelwerk_stand"]);
}
