//! „Ansehen als …“ für „Pen & Paper“ (0.6.13). Alles erfunden.

use std::collections::BTreeMap;

use super::*;
use crate::archivbefehle::tests::starte;
use crate::kontenbefehle::Ansichtsinfo;
use kaiserreich_kern::bogen::{Baustein, Beitrag, Bogen, Bogenordner, Bucheintrag, Faehigkeit, Schreiber};
use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung};
use kaiserreich_kern::kampagne::{Ablage, Kampagne, Kampagnenordner, Platz, Werkzeug, Werkzeugzeile};
use kaiserreich_kern::regelwerk::{Eintrag, Entwurf, Regelordner};
use kaiserreich_kern::spielerwelt::{Abschied, GEFALLEN, Weltordner};

const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "gleitung" };

fn dateien(o: &std::path::Path, aus: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for e in std::fs::read_dir(o).into_iter().flatten().flatten() {
        if e.path().is_dir() { dateien(&e.path(), aus) } else { drop(aus.insert(e.path(), std::fs::read(e.path()).unwrap())) }
    }
}

/// Jede Seite der App fragt den Kern mit einem dieser Aufrufe. Keiner davon
/// nennt in der Spieleransicht etwas, das dieser Spieler nicht hat.
#[test]
fn ansehen_als_zeigt_ueberall_nur_was_der_spieler_hat() {
    let w = starte();
    let (bena, caro) = (w.spieler("bena"), w.spieler("caro"));
    let daten = w.spielleitung.clone();
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.anmeldung) = Some(daten.melde_an("Admin Passwort 1", None, 0).unwrap());

    // Regeln, ein verdeckter Eintrag und ein Verweis auf einen geheimen Artikel.
    let regeln = Regelordner::neu(&daten).unwrap();
    let e = |id: &str, name: &str| Eintrag { id: id.into(), liste: "volk".into(), name: name.into(), ..Default::default() };
    let r = Entwurf { eintraege: vec![e("elf", "Elf"), Eintrag { verdeckt: true, ..e("nacht", "GEHEIMVOLK") }], ..Default::default() };
    regeln.uebernimm(&r, &regeln.pruefe(&r).unwrap().stand, S).unwrap();

    let boegen = Bogenordner::neu(&daten).unwrap();
    let lege = |name: &str, wem: &str| boegen.speichere(None, &Bogen { besitzer: wem.into(), ..Bogen::neu(name) }, S).unwrap();
    let (alva, bero, tot) = (lege("Alva", bena.kennung.als_str()), lege("Bero", caro.kennung.als_str()), lege("Tote Tinka", caro.kennung.als_str()));
    lege("GEHEIMFIGUR", "spielleitung");

    let ordner = Kampagnenordner::neu(&daten).unwrap();
    let zeile = |id: &str, name: &str, verdeckt| Werkzeugzeile { id: id.into(), name: name.into(), verdeckt, ..Default::default() };
    let mut k = Kampagne { stand: "laeuft".into(), ..Kampagne::neu("Honigfest") };
    let (karte, geheim) = (ordner.lege_ablage(&k.id, "Karte.txt", b"Eine Karte").unwrap(), ordner.lege_ablage(&k.id, "Plan.txt", b"GEHEIMPLAN").unwrap());
    k.plaetze = vec![Platz { id: "p1".into(), bogen: alva.id.to_string(), ..Default::default() }, Platz { id: "p2".into(), bogen: bero.id.to_string(), ..Default::default() }];
    k.ablage = vec![Ablage { id: "a1".into(), name: "Karte".into(), datei: karte.clone(), groesse: 10, frei: true, ..Default::default() }, Ablage { id: "a2".into(), name: "GEHEIMDATEI".into(), datei: geheim.clone(), groesse: 10, ..Default::default() }];
    k.werkzeuge = vec![
        Werkzeug { id: "w1".into(), art: "buch".into(), name: "Rezeptbuch".into(), sicht: "alle".into(), zeilen: vec![zeile("z1", "Offene Zeile", false), zeile("z2", "GEHEIMZEILE", true)], ..Default::default() },
        Werkzeug { id: "w2".into(), art: "tabelle".into(), name: "GEHEIMWERKZEUG".into(), sicht: "alle".into(), verdeckt: true, ..Default::default() },
    ];
    let k = ordner.speichere(None, &k, S).unwrap();
    ordner.speichere(None, &Kampagne::neu("GEHEIMKAMPAGNE"), S).unwrap();
    let aendere = |b: &Bogen, tu: &dyn Fn(&mut Bogen)| {
        let da = boegen.lies(&b.id).unwrap();
        let mut neu = da.clone();
        tu(&mut neu);
        boegen.speichere(Some(&da), &neu, S).unwrap();
    };
    let buch = format!("{}/w1", k.id);
    let eintrag = |id: &str, name: &str| Bucheintrag { id: id.into(), buch: buch.clone(), name: name.into(), ..Default::default() };
    aendere(&alva, &|b| {
        b.kampagnen = vec![format!("{}/p1", k.id)];
        b.faehigkeiten = vec![Faehigkeit { id: "f1".into(), name: "Purzelbaum".into(), ..Default::default() }, Faehigkeit { id: "f2".into(), name: "GEHEIMKUNST".into(), verdeckt: true, ..Default::default() }];
        b.bausteine = vec![Baustein { id: format!("werkzeug:{buch}"), ort: "tab".into(), ..Default::default() }];
        b.bucheintraege = vec![eintrag("e1", "Kürbissuppe")];
    });
    aendere(&bero, &|b| {
        b.bucheintraege = vec![eintrag("e2", "GEHEIMEINTRAG")];
        b.blog = vec![Beitrag { id: "b1".into(), kampagne: k.id.to_string(), titel: "Am Markt".into(), ..Default::default() }];
        b.titel = "Titel von Bero".into();
    });
    Weltordner::neu(&daten).unwrap().setze_stand(&regeln.lies().unwrap(), &tot.id, GEFALLEN, &Abschied::default(), &|_| true, S).unwrap();

    let mut vorher = BTreeMap::new();
    dateien(&daten.wurzel, &mut vorher);
    let als = |konto: &Kennung| {
        raeume(&z);
        *sperre(&z.ansicht) = Some(Ansichtsinfo { art: "konto", kennung: Some(konto.clone()), name: "Bena".into() });
        *sperre(&z.betrachter) = Betrachter::Spieler { konto: konto.clone(), gruppen: vec![] };
    };
    let js = |w: &dyn erased::Text| w.text();
    als(&bena.kennung);

    // Alle Seiten, wie die Oberfläche sie holt.
    let kampagnen = crate::kampagnenbefehle::stand(&z).unwrap();
    let offen = crate::bogenbefehle::oeffne(&z, crate::bogenbefehle::platz(&z).unwrap().lies(&alva.id).unwrap()).unwrap();
    let seiten = [
        ("Regeln", js(&crate::regelbefehle::stand(&z).unwrap())),
        ("Kampagnen", js(&kampagnen)),
        ("Charaktere", js(&crate::bogenbefehle::liste(&z).unwrap())),
        ("Bogen", js(&offen)),
        ("Friedhof und Profil", js(&crate::weltbefehle::stand(&z, None).unwrap())),
        ("Buch", js(&crate::sitzungsbefehle::buchstand(&z, k.id.als_str(), "w1").unwrap())),
    ];
    for (seite, text) in &seiten {
        assert!(!text.contains("GEHEIM"), "{seite}: {text}");
    }
    let hat = |i: usize, wort: &str| assert!(seiten[i].1.contains(wort), "{} ohne „{wort}“: {}", seiten[i].0, seiten[i].1);
    hat(0, "Elf");
    for wort in ["Honigfest", "Offene Zeile", "Karte", "Am Markt", "Bero"] {
        hat(1, wort);
    }
    hat(2, "Alva");
    hat(3, "Purzelbaum");
    hat(4, "Tote Tinka");
    hat(5, "Kürbissuppe");
    assert!(!seiten[2].1.contains("Bero"), "fremde Bögen stehen nicht in seiner Liste");
    // Auch mit der Kennung in der Hand kommt nichts Fremdes.
    assert!(crate::bogenbefehle::platz(&z).unwrap().lies(&bero.id).is_err());
    assert_eq!(crate::sitzungsbefehle::lies_ablage(&z, k.id.als_str(), &karte).unwrap(), b"Eine Karte");
    assert!(crate::sitzungsbefehle::lies_ablage(&z, k.id.als_str(), &geheim).is_err());
    let akte = Weltordner::neu(&daten).unwrap().lies().unwrap().akten[0].clone();
    assert!(crate::weltbefehle::fest(&z, tot.id.als_str(), &akte.fassung, "").is_err());

    // Im Schatten liegt nichts offen und nichts Verborgenes, im echten Ordner ändert sich nichts.
    let (schattendaten, konto) = schatten(&z).unwrap().unwrap();
    assert_eq!(konto, bena.kennung);
    let mut da = BTreeMap::new();
    dateien(&schattendaten.wurzel, &mut da);
    assert!(!da.is_empty());
    for (pfad, roh) in &da {
        assert!(krypto::ist_verschluesselt(roh), "{} liegt offen", pfad.display());
        let klar = String::from_utf8_lossy(&kaiserreich_kern::ablage::lies_bytes(pfad).unwrap()).into_owned();
        assert!(!klar.contains("GEHEIM"), "{}", pfad.display());
    }
    let mut nachher = BTreeMap::new();
    dateien(&daten.wurzel, &mut nachher);
    assert_eq!(vorher, nachher, "ansehen ändert nichts");

    // Ein anderer Spieler bekommt seinen eigenen Schatten, der alte ist weg.
    als(&caro.kennung);
    let text = js(&crate::bogenbefehle::liste(&z).unwrap());
    assert!(text.contains("Bero") && !text.contains("Alva"));
    assert!(!schattendaten.wurzel.exists());
    let zweiter = schatten(&z).unwrap().unwrap().0.wurzel;
    // Im Hintergrund ordnet die App die Plätze weiter, ändern darf hier niemand etwas.
    assert!(crate::kampagnenbefehle::ordne(&z).is_ok());
    assert!(darf_aendern(&z).is_err());
    // Wer auf den Schatten wartet, während jemand zurückschaltet, baut keinen neuen.
    std::thread::scope(|t| {
        let sperre_ = sperre(&z.schatten);
        let wartet = t.spawn(|| schatten(&z).map(|s| s.map(|s| s.0.wurzel)));
        std::thread::sleep(Duration::from_millis(300));
        *sperre(&z.ansicht) = None;
        drop(sperre_);
        assert!(!matches!(wartet.join().unwrap(), Ok(Some(_))), "zu spät gebaut");
    });
    // Zurück: wieder alles, und nichts bleibt liegen.
    *sperre(&z.ansicht) = None;
    *sperre(&z.betrachter) = Betrachter::Spielleiter;
    raeume(&z);
    assert!(!zweiter.exists());
    assert!(js(&crate::kampagnenbefehle::stand(&z).unwrap()).contains("GEHEIMWERKZEUG"));
}

mod erased {
    pub trait Text {
        fn text(&self) -> String;
    }
    impl<T: serde::Serialize> Text for T {
        fn text(&self) -> String {
            serde_json::to_string(self).unwrap()
        }
    }
}
