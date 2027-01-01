//! Friedhof, Akten und Profil in der App. Alles erfunden.

use super::*;
use kaiserreich_kern::datenordner::{Datenordner, Datenort, Ortsart, Umgebung};
use kaiserreich_kern::krypto::Kosten;
use kaiserreich_kern::spielerwelt::{Akte, Grabsicht, Spielersicht};

fn leitung() -> (tempfile::TempDir, Zustand) {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let (anmeldung, _) = daten.richte_schutz_ein_mit("erfundenes Passwort", Kosten::PROBE, Kosten::PROBE).unwrap();
    daten.schliesse_auf(&anmeldung);
    daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
    let umgebung = Umgebung { merkdatei: Some(tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.anmeldung) = Some(anmeldung);
    (tmp, z)
}

#[test]
fn eine_liste_wird_gelesen_und_gleiche_werden_einer() {
    let text = "\u{feff}Kampagne;Charakter;Volk;Spieler;Status\nHonigfest;Tinka;Igel;Mia;Tot\nHochbeet;Tinka;Igel;Mia;Lebt\nHochbeet;Tinka;Igel;Ole;Gestorben\n\nHochbeet;\"Anna; die Alte\";Dachs;Mia;Verschwunden\n";
    let l = lies_liste(text).unwrap();
    let kurz: Vec<_> = l.iter().map(|z| (z.name.as_str(), z.spieler.as_str(), z.stand.as_str(), z.kampagnen.join("+"))).collect();
    assert_eq!(kurz, [("Tinka", "Mia", "gefallen", "Honigfest+Hochbeet".to_string()), ("Tinka", "Ole", "gefallen", "Hochbeet".into()), ("Anna; die Alte", "Mia", "offen", "Hochbeet".into())]);
    assert_eq!(l[2].angabe, "Verschwunden", "was die App nicht versteht, fragt sie");
    assert!(lies_liste("Irgendwas;Anderes\n1;2").is_err());
}

#[test]
fn die_spielleitung_fuehrt_akten_und_stand_auch_verschluesselt() {
    let (_tmp, z) = leitung();
    let daten = z.datenordner().unwrap();
    let boegen = Bogenordner::neu(&daten).unwrap();
    let b = boegen.speichere(None, &Bogen { besitzer: "konto00000001".into(), ..Bogen::neu("Alva") }, Schreiber { wer: "spielleitung", geraet: "g" }).unwrap();
    setze_stand(&z, b.id.als_str(), "gefallen", &Abschied { todestag: "1240".into(), ..Default::default() }).unwrap();
    let w = Weltordner::neu(&daten).unwrap().lies().unwrap();
    assert_eq!((w.akten.len(), w.akten[0].todestag.as_str(), w.akten[0].nr), (1, "1240", 1));
    assert!(setze_blume(&z, b.id.als_str(), true).is_err(), "die Blume legt nur der Spieler");
    assert_eq!(halte_fest(&z, b.id.als_str(), "Nachher").unwrap().len(), 2);
    assert_eq!(fest(&z, b.id.als_str(), &w.akten[0].fassung, "").unwrap().bogen.name, "Alva");
    // Jemand ohne Konto wird gespeichert und taucht in keiner Sicht auf.
    let mut neu = w.clone();
    neu.akten.push(Akte { spieler: "frueher000001".into(), stand: "gefallen".into(), name: "Ohnekonto".into(), ..Default::default() });
    speichere(&z, &w, &neu).unwrap();
    assert!(!serde_json::to_string(&stand(&z, None).unwrap()).unwrap().contains("Ohnekonto"));
    // Auf der Platte liegt nichts offen.
    fn offen(o: &std::path::Path, aus: &mut Vec<String>) {
        for e in std::fs::read_dir(o).into_iter().flatten().flatten() {
            if e.path().is_dir() { offen(&e.path(), aus) } else if !kaiserreich_kern::krypto::ist_verschluesselt(&std::fs::read(e.path()).unwrap()) { aus.push(e.path().display().to_string()) }
        }
    }
    let mut klar = vec![];
    for o in ["spielerwelt", "charakterarchiv"] {
        offen(&daten.wurzel.join(o), &mut klar);
    }
    assert!(klar.is_empty(), "{klar:?}");
}

/// Was ein Spieler mit selbst gebauten Befehlen versucht.
#[test]
fn ein_spieler_kommt_nur_an_eigenes_und_freigegebenes() {
    let w = crate::archivbefehle::tests::starte();
    let s = w.spieler("bena");
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.spieler) = Some(s.anmeldung.clone());
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: s.kennung.clone(), gruppen: vec![] };
    let boegen = Bogenordner::neu(&s.daten).unwrap();
    let ich = Schreiber { wer: s.kennung.als_str(), geraet: "g" };
    let lege = |besitzer: &str, zustand: &str| boegen.speichere(None, &Bogen { besitzer: besitzer.into(), zustand: zustand.into(), ..Bogen::neu("Tinka") }, ich).unwrap().id.to_string();
    let (tot, lebt, fremd) = (lege(s.kennung.als_str(), "gefallen"), lege(s.kennung.als_str(), ""), lege("konto-anderes", "gefallen"));
    setze_blume(&z, &tot, true).unwrap();
    for falsch in [&lebt, &fremd] {
        assert!(setze_blume(&z, falsch, true).is_err());
    }
    for nur in [setze_stand(&z, &lebt, "gefallen", &Abschied::default()).err(), halte_fest(&z, &lebt, "x").err(), uebersicht(&z, s.kennung.als_str()).err(), speichere(&z, &Spielerwelt::default(), &Spielerwelt::default()).err()] {
        assert!(matches!(nur, Some(Fehler::NurSpielleitung)), "{nur:?}");
    }
    // Über das Speichern eines Bogens kommt er auch nicht daran vorbei.
    let da = boegen.lies(&kennung(&lebt).unwrap()).unwrap();
    crate::bogenbefehle::speichere_fuer_test(&z, &da, &Bogen { zustand: "gefallen".into(), blume: true, name: "Neu".into(), ..da.clone() }).unwrap();
    let nach = boegen.lies(&da.id).unwrap();
    assert_eq!((nach.name.as_str(), nach.zustand.as_str(), nach.blume), ("Neu", "", false));
    // Eine Datei öffnet nur, wer sie in seiner Sicht genannt bekommt.
    let o = kaiserreich_kern::regelwerk::Regelordner::neu(&s.daten).unwrap();
    let mut r = o.lies().unwrap();
    let grab = Grabsicht { id: "g1".into(), datei: "fest-0123456789abcdef.json".into(), blume: true, ..Default::default() };
    welt::lege_bei(&mut r, &Weltsicht { spieler: vec![Spielersicht { konto: s.kennung.to_string(), mein: true, graeber: vec![grab], ..Default::default() }], ..Default::default() });
    ablage::schreibe_atomar(&o.pfad(), &serde_json::to_vec(&r).unwrap()).unwrap();
    std::fs::create_dir_all(s.daten.wurzel.join("spielerwelt")).unwrap();
    let teil = welt::friere_ein(&r, &da, "", &|_| true, 0).spieler;
    for name in ["fest-0123456789abcdef.json", "fest-ffffffffffffffff.json"] {
        std::fs::write(s.daten.wurzel.join("spielerwelt").join(name), serde_json::to_vec(&teil).unwrap()).unwrap();
    }
    assert_eq!(fest(&z, "", "", "fest-0123456789abcdef.json").unwrap().bogen.name, "Tinka");
    for falsch in ["fest-ffffffffffffffff.json", "../regelwerk/regeln.json", ""] {
        assert!(fest(&z, &tot, "x", falsch).is_err(), "{falsch}");
    }
    // Das Profil: nur bekannte Angaben, und kein Charakter in der Liste.
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    setze_profil(&z, vec![p("zitat", "Erst gießen."), p("notiz", "Hallo")]).unwrap();
    setze_profil(&z, vec![p("notiz", "")]).unwrap();
    assert!(setze_profil(&z, vec![p("erfolg", "alle")]).is_err());
    assert!(setze_profil(&z, vec![p("notiz", &"a".repeat(LAENGSTE_ANGABE + 1))]).is_err());
    let ich = stand(&z, None).unwrap().spieler.remove(0);
    assert_eq!((ich.profil.zitat.as_str(), ich.profil.notiz.as_str()), ("Erst gießen.", ""));
    assert_eq!(boegen.alle().iter().filter(|g| g.ergebnis.as_ref().is_ok_and(|b| b.art == "profil")).count(), 1);
    for nur in ["charakter_stand", "charakter_festhalten", "charakter_feste", "welt_akten", "welt_akten_speichern", "welt_liste_einlesen", "welt_bild_waehlen", "welt_bilder_waehlen", "welt_rahmen_waehlen", "welt_verborgen", "spieler_uebersicht", "fassungen_umfang"] {
        assert!(!crate::rollen::FUER_SPIELER.contains(&nur), "{nur}");
    }
}

/// Sperrt jemand, während noch ein Dateifenster offen ist, landet danach kein
/// Bild unverschlüsselt im Datenordner.
#[test]
fn nach_dem_sperren_schreibt_niemand_ein_bild_offen() {
    let w = crate::archivbefehle::tests::starte();
    let daten = w.spielleitung.clone();
    let ordner = Weltordner::neu(&daten).unwrap();
    let jpeg = [0xFF, 0xD8, 0xFF, 1];
    let name = ordner.lege_bild(&jpeg).unwrap();
    assert!(kaiserreich_kern::krypto::ist_verschluesselt(&std::fs::read(daten.wurzel.join("spielerwelt").join(&name)).unwrap()));
    daten.schliesse_ab();
    assert!(matches!(ordner.lege_bild(&jpeg), Err(Fehler::Gesperrt)));
}
