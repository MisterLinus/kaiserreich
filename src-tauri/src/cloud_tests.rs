//! Abnahme 12e von Ende zu Ende: ein echter Dienst auf diesem PC, die App
//! der Spielleitung und Spieler auf einem oder zwei Geräten, jeweils mit
//! eigenem Datenordner. Alle Inhalte, Konten und Passwörter sind erfunden.

use super::*;
use crate::archivbefehle::tests::{K, Spieler, Welt, alles, jetzt, starte};
use crate::fernkonten::melde_an;
use kaiserreich_kern::datenordner::Arbeitsbereich;
use kaiserreich_kern::leseecke::{LeseEcke, Notiz};

const NUR_FUER_MICH: &str = "Spinnennetz im Keller";
const AN_DIE_SPIELLEITUNG: &str = "Frage zur Brücke";

fn lage_fuer(w: &Welt, s: &Spieler, einstellung: Cloudeinstellung) -> Lage {
    let wer = Wer::Spieler(s.kennung.clone());
    Lage {
        daten: s.daten.clone(),
        weg: Weg::Spieler { fern: w.fern(), sitzung: s.sitzung.clone() },
        bund: Cloudschluessel {
            wer: wer.clone(),
            haupt: Some(s.anmeldung.schluessel.clone()),
            privat: s.daten.privatschluessel().and_then(|(p, f)| f.map(|f| (p, f))),
        },
        wer,
        einstellung,
        wache: Wache::default(),
    }
}

fn an(verschluesselt: bool) -> Cloudeinstellung {
    Cloudeinstellung { aus: false, verschluesselt, aus_offen: None }
}

fn passwort(name: &str) -> String {
    format!("{name} Passwort 1")
}

/// Derselbe Spieler auf einem zweiten, frischen Gerät.
fn zweites_geraet(w: &Welt, name: &str) -> Spieler {
    zweites_geraet_in(w, name, "zweiter")
}

fn zweites_geraet_in(w: &Welt, name: &str, pc: &str) -> Spieler {
    let d = Datenordner::neu(w._tmp.path().join(format!("{name}-{pc}-pc")));
    let (a, brief) = melde_an(&w.fern(), &d, name, &passwort(name), None, K, jetzt()).unwrap();
    d.schliesse_spielerordner_auf(&a);
    let s = Spieler { daten: d, sitzung: brief.sitzung, kennung: a.konto.clone(), anmeldung: a };
    w.hole(&s);
    s
}

/// Ein Spieler mit der Welt auf seinem PC und dem Schlüssel für „Nur für mich“.
fn spieler_mit_welt(w: &Welt, name: &str) -> Spieler {
    let s = w.spieler(name);
    w.hochladen();
    w.hole(&s);
    s
}

fn bereich(s: &Spieler) -> Arbeitsbereich {
    s.daten.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist beim Spieler")
}

fn nutzer(s: &Spieler) -> String {
    Wer::Spieler(s.kennung.clone()).nutzer()
}

fn notiz(id: &str, text: &str, fuer_admin: bool) -> Notiz {
    Notiz {
        id: id.into(),
        artikel: "hafen0001".into(),
        praesentation: String::new(),
        folie: None,
        text: text.into(),
        fuer_admin,
        geaendert: kaiserreich_kern::artikel::kopf::jetzt(), ..Notiz::default()
    }
}

fn schreibe_notizen(s: &Spieler, notizen: Vec<Notiz>) {
    let b = bereich(s);
    let mut e = b.lese_ecke(&nutzer(s)).unwrap();
    e.notizen.extend(notizen);
    if !e.favoriten.contains(&"hafen0001".to_string()) {
        e.favoriten.push("hafen0001".into());
    }
    b.speichere_lese_ecke(&nutzer(s), e).unwrap();
}

fn ecke(s: &Spieler) -> LeseEcke {
    bereich(s).lese_ecke(&nutzer(s)).unwrap()
}

fn texte(s: &Spieler) -> Vec<String> {
    let mut t: Vec<String> = ecke(s).notizen.into_iter().map(|n| n.text).collect();
    t.sort();
    t
}

#[test]
fn ein_neues_geraet_holt_alles_zurueck_und_verschluesselt_ist_nichts_lesbar() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), &[], K).unwrap(), "der Schlüssel für „Nur für mich“ entsteht");
    schreibe_notizen(&bena, vec![notiz("n1", NUR_FUER_MICH, false), notiz("n2", AN_DIE_SPIELLEITUNG, true)]);
    let mut e = bena.daten.lies_einstellungen().unwrap();
    e.allgemein.hinweisdauer = 30;
    bena.daten.speichere_einstellungen(&e).unwrap();

    let a = gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap().unwrap();
    assert!(a.hochgeladen);
    // Auch auf dem PC liegt der Schlüssel für „Nur für mich“ nur verschlossen.
    let privat = std::fs::read(bena.daten.wurzel.join("cloud/privat.json")).unwrap();
    assert!(!String::from_utf8_lossy(&privat).contains("schluessel"), "privat.json liegt im Klartext");
    // Auf dem Server steht nichts davon lesbar, auch nicht in der Freigabe.
    let server = alles(&w.dienstdaten);
    for wort in ["spinnennetz", "brücke", "hafen0001\""] {
        assert!(!server.contains(wort), "„{wort}“ steht lesbar auf dem Server");
    }

    // Ein frischer PC: anmelden, und alles ist wieder da, auch „Nur für mich“.
    let pc2 = zweites_geraet(&w, "bena");
    assert_eq!(texte(&pc2), Vec::<String>::new());
    // Der frische PC weiß noch nichts von der Verschlüsselung; er übernimmt sie.
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &pc2, an(false)), &passwort("bena"), &[], K).unwrap());
    let a2 = gleiche_ab_mit(&lage_fuer(&w, &pc2, an(false)), jetzt()).unwrap().unwrap();
    assert!(a2.uebernommen.einstellungen && !a2.uebernommen.ecken.is_empty(), "{a2:?} {:?}", pc2.daten.cloudbasis().unwrap());
    assert_eq!(ecke(&pc2), ecke(&bena), "Favoriten und beide Notizen sind da");
    let e2 = pc2.daten.lies_einstellungen().unwrap();
    assert_eq!(e2.allgemein.hinweisdauer, 30);
    assert!(e2.cloud.verschluesselt, "die Verschlüsselung gilt für das Konto");
}

#[test]
fn mit_falschem_passwort_bleibt_nur_fuer_mich_zu() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), &[], K).unwrap());
    schreibe_notizen(&bena, vec![notiz("n1", NUR_FUER_MICH, false)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();
    let pc2 = zweites_geraet(&w, "bena");
    // Nach einem Zwangs-Reset passt das alte Passwort nicht mehr zum Fach:
    // Es entsteht ein neuer Schlüssel, die alte Notiz bleibt in der Cloud zu.
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &pc2, an(true)), "ein ganz neues Passwort", &[], K).unwrap());
    gleiche_ab_mit(&lage_fuer(&w, &pc2, an(true)), jetzt()).unwrap();
    assert!(!texte(&pc2).contains(&NUR_FUER_MICH.to_string()));
    // Auf dem alten PC bleibt sie.
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();
    assert!(texte(&bena).contains(&NUR_FUER_MICH.to_string()));
}

#[test]
fn nur_fuer_mich_erscheint_nie_bei_der_spielleitung_und_aus_loescht_alles() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    nach_anmeldung_mit(&lage_fuer(&w, &bena, an(false)), &passwort("bena"), &[], K).unwrap();
    schreibe_notizen(&bena, vec![notiz("n1", NUR_FUER_MICH, false), notiz("n2", AN_DIE_SPIELLEITUNG, true)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(false)), jetzt()).unwrap();

    // Ohne Verschlüsselung ist das Fach lesbar, aber „Nur für mich“ ist nicht darin.
    let server = alles(&w.dienstdaten);
    assert!(server.contains("brücke") && !server.contains("spinnennetz"));

    let (konten, neu) = hole_spielerkonten_fuer(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap();
    assert!(neu);
    let k = &konten[bena.kennung.als_str()];
    assert_eq!(k.notizen.iter().map(|n| n.notiz.text.as_str()).collect::<Vec<_>>(), vec![AN_DIE_SPIELLEITUNG]);
    let arten: Vec<&str> = k.feed.iter().map(|z| z.art.as_str()).collect();
    assert!(arten.contains(&"anmeldung") && arten.contains(&"wiki") && arten.contains(&"notiz"), "{arten:?}");
    let alles_bei_der_spielleitung = serde_json::to_string(&konten).unwrap().to_lowercase() + &alles(&w.spielleitung.wurzel);
    assert!(!alles_bei_der_spielleitung.contains("spinnennetz"), "„Nur für mich“ kommt nie zur Spielleitung");
    // Ein zweiter Blick ändert nichts, solange nichts Neues kam.
    assert!(!hole_spielerkonten_fuer(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap().1);

    // Cloud aus: Beim Dienst liegt nichts mehr, und der Abgleich tut nichts.
    let l = lage_fuer(&w, &bena, an(false));
    melde_aus(&l).unwrap();
    let server = alles(&w.dienstdaten);
    assert!(!server.contains("brücke") && !server.contains("hafen0001\""));
    let (konten, _) = hole_spielerkonten_fuer(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap();
    assert!(konten[bena.kennung.als_str()].aus && konten[bena.kennung.als_str()].notizen.is_empty());
    let vorher = alles(&w.dienstdaten);
    schreibe_notizen(&bena, vec![notiz("n3", "Noch eine Frage", true)]);
    let l = lage_fuer(&w, &bena, Cloudeinstellung { aus: true, verschluesselt: false, aus_offen: None });
    assert_eq!(gleiche_ab_mit(&l, jetzt()).unwrap(), None);
    assert_eq!(alles(&w.dienstdaten), vorher, "außer der Anmeldung verlässt nichts den PC");
}

#[test]
fn kein_spieler_kommt_an_fremde_daten() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    let cora = spieler_mit_welt(&w, "cora");
    schreibe_notizen(&bena, vec![notiz("n2", AN_DIE_SPIELLEITUNG, true)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(false)), jetzt()).unwrap();

    let f = w.fern();
    let (s, t) = f.rufe_roh("GET", "/spieler/cloud", format!("Sitzung {}", cora.sitzung), None).unwrap();
    assert_eq!(s, 200);
    assert!(!t.to_lowercase().contains("brücke"), "Cora sieht nur ihr eigenes Fach");
    for weg in ["/admin/cloud/uebersicht", "/admin/cloud/eigene"] {
        let (s, _) = f.rufe_roh("GET", weg, format!("Sitzung {}", cora.sitzung), None).unwrap();
        assert_eq!(s, 401, "{weg}");
        let (s, _) = f.rufe_roh("GET", weg, format!("Bearer {}", cora.sitzung), None).unwrap();
        assert_eq!(s, 401, "{weg}");
    }
    let (s, _) = f.rufe_roh("GET", "/spieler/cloud", "Sitzung falsch".into(), None).unwrap();
    assert_ne!(s, 200);
    // Coras App kann Benas Freigabe nicht öffnen, selbst wenn sie sie hätte.
    let freigabe = cloud::versiegle_freigabe(&bena.anmeldung.schluessel, &bena.kennung, &[]);
    assert!(cora.daten.oeffne_freigabe(&bena.kennung, &freigabe).is_err());
}

#[test]
fn zwei_geraete_offline_verlieren_keine_notiz() {
    let w = starte();
    let pc1 = spieler_mit_welt(&w, "bena");
    schreibe_notizen(&pc1, vec![notiz("alt", "Alte Notiz", true)]);
    gleiche_ab_mit(&lage_fuer(&w, &pc1, an(false)), jetzt()).unwrap();
    let pc2 = zweites_geraet(&w, "bena");
    gleiche_ab_mit(&lage_fuer(&w, &pc2, an(false)), jetzt()).unwrap();
    assert_eq!(texte(&pc2), vec!["Alte Notiz"]);

    // Beide offline: PC 1 schreibt eine, PC 2 eine andere und löscht die alte.
    schreibe_notizen(&pc1, vec![notiz("eins", "Vom ersten PC", true)]);
    let b2 = bereich(&pc2);
    let mut e2 = b2.lese_ecke(&nutzer(&pc2)).unwrap();
    e2.notizen.retain(|n| n.id != "alt");
    e2.notizen.push(notiz("zwei", "Vom zweiten PC", false));
    b2.speichere_lese_ecke(&nutzer(&pc2), e2).unwrap();

    gleiche_ab_mit(&lage_fuer(&w, &pc1, an(false)), jetzt()).unwrap();
    gleiche_ab_mit(&lage_fuer(&w, &pc2, an(false)), jetzt()).unwrap();
    gleiche_ab_mit(&lage_fuer(&w, &pc1, an(false)), jetzt()).unwrap();
    // „Vom zweiten PC“ ist „Nur für mich“ und ohne Verschlüsselung nicht in der Cloud:
    // Sie bleibt auf PC 2, PC 1 bekommt sie nicht.
    assert_eq!(texte(&pc1), vec!["Vom ersten PC"]);
    assert_eq!(texte(&pc2), vec!["Vom ersten PC", "Vom zweiten PC"]);

    // Mit Verschlüsselung und dem Schlüssel für „Nur für mich“ kommt auch sie hinüber.
    nach_anmeldung_mit(&lage_fuer(&w, &pc1, an(true)), &passwort("bena"), &[], K).unwrap();
    gleiche_ab_mit(&lage_fuer(&w, &pc1, an(true)), jetzt()).unwrap();
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &pc2, an(true)), &passwort("bena"), &[], K).unwrap());
    gleiche_ab_mit(&lage_fuer(&w, &pc2, an(true)), jetzt()).unwrap();
    gleiche_ab_mit(&lage_fuer(&w, &pc1, an(true)), jetzt()).unwrap();
    assert_eq!(texte(&pc1), vec!["Vom ersten PC", "Vom zweiten PC"]);
}

#[test]
fn die_spielleitung_hat_ihre_eigene_cloud() {
    let w = starte();
    let ecke = LeseEcke { notizen: vec![notiz("sl1", "Plan für den Drachenangriff", false)], ..LeseEcke::default() };
    w.bereich.speichere_lese_ecke(kaiserreich_kern::leseecke::ADMIN, ecke).unwrap();
    let haupt = w.spielleitung.cloudschluessel_spielleitung();
    assert!(haupt.is_some(), "mit Admin-Passwort lässt sich verschlüsseln");
    let l = Lage {
        daten: w.spielleitung.clone(),
        wer: Wer::Spielleitung,
        weg: Weg::Spielleitung { fern: w.fern(), zugang: w.zugang.clone() },
        bund: Cloudschluessel { wer: Wer::Spielleitung, haupt, privat: None },
        einstellung: an(true),
        wache: Wache::default(),
    };
    assert!(gleiche_ab_mit(&l, jetzt()).unwrap().unwrap().hochgeladen);
    assert!(!alles(&w.dienstdaten).contains("drachenangriff"));
    assert!(w.dienstdaten.join("cloud-spielleitung/fach.json").is_file());
    // Nichts Neues: Der nächste Abgleich lädt nichts hoch.
    assert!(!gleiche_ab_mit(&l, jetzt()).unwrap().unwrap().hochgeladen);
}

#[test]
fn eine_notiz_fuer_die_spielleitung_ist_in_unter_einer_minute_da() {
    // Spieler: zehn Sekunden Ruhe, dann senden; die Wache schaut alle zwei
    // Sekunden. Spielleitung: alle 30 Sekunden ein Blick.
    let schlimmstenfalls = RUHE + Duration::from_secs(2) + TAKT + Duration::from_secs(2);
    assert!(schlimmstenfalls <= Duration::from_secs(60), "{schlimmstenfalls:?}");
    for b in ["lese_ecke_speichern", "hinweisdauer_setzen", "aussehen_speichern"] {
        assert!(aendert_persoenliches(b), "{b}");
    }
    assert!(!aendert_persoenliches("wiki_artikel"));
}

/// Ein Weg zu einem Dienst, der nicht antwortet.
fn ohne_netz(mut l: Lage) -> Lage {
    if let Weg::Spieler { fern, .. } = &mut l.weg {
        *fern = Fern::probe("http://127.0.0.1:1", kaiserreich_kern::APP_VERSION);
    }
    l
}

fn app(w: &Welt, s: &Spieler) -> Zustand {
    use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung};
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("app").join("ort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    crate::kontenbefehle::uebernimm_spieler(&z, s.anmeldung.clone(), None);
    crate::geraet::lege_sitzung_ab(&z, &s.daten, &s.sitzung).unwrap();
    z
}

fn setze_adresse(s: &Spieler, adresse: &str) {
    let z = s.daten.spielerzugang().unwrap();
    s.daten.speichere_spielerzugang(&kaiserreich_kern::dienstzugang::Spielerzugang { adresse: adresse.into(), ..z }).unwrap();
}

/// 0.4.9: Eine gescheiterte Abfrage heißt nicht, dass es keinen Schlüssel gibt.
#[test]
fn nach_einer_gescheiterten_abfrage_entsteht_kein_neuer_schluessel() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), &[], K).unwrap();
    schreibe_notizen(&bena, vec![notiz("n1", NUR_FUER_MICH, false)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();

    let pc2 = zweites_geraet(&w, "bena");
    assert!(matches!(nach_anmeldung_mit(&ohne_netz(lage_fuer(&w, &pc2, an(true))), &passwort("bena"), &[], K), Err(Fehler::ServerWeg { .. })));
    assert!(pc2.daten.privatschluessel().is_none());

    // Dasselbe in der App: Sie gleicht nicht ab, bis die Abfrage gelingt.
    let z = app(&w, &pc2);
    merke_passwort(&z, &pc2.kennung, &passwort("bena"), None);
    setze_adresse(&pc2, "http://127.0.0.1:1");
    assert!(matches!(gleiche_ab(&z, jetzt()), Err(Fehler::ServerWeg { .. })));
    assert!(pc2.daten.privatschluessel().is_none() && sperre(&z.cloud).wartet.is_some());
    setze_adresse(&pc2, &w.adresse);
    assert!(hat_fremdes(&z).unwrap());
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    assert_eq!(texte(&pc2), vec![NUR_FUER_MICH]);
    assert!(sperre(&z.cloud).wartet.is_none());
    // Beim Sperren ist ein wartendes Passwort weg.
    merke_passwort(&z, &pc2.kennung, &passwort("bena"), None);
    crate::schutzbefehle::vergiss_anmeldung(&z);
    assert!(sperre(&z.cloud).wartet.is_none());
}

/// Ohne den Schlüssel für „Nur für mich“ (etwa mit einer gemerkten
/// Anmeldung) gleicht ein Gerät ab, ohne die Notizen anderer zu verlieren.
#[test]
fn ein_geraet_ohne_schluessel_reicht_private_notizen_weiter() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), &[], K).unwrap();
    schreibe_notizen(&bena, vec![notiz("n1", NUR_FUER_MICH, false)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();
    let pc2 = zweites_geraet(&w, "bena");
    schreibe_notizen(&pc2, vec![notiz("n2", AN_DIE_SPIELLEITUNG, true)]);
    assert!(gleiche_ab_mit(&lage_fuer(&w, &pc2, an(true)), jetzt()).unwrap().unwrap().hochgeladen);
    let pc3 = zweites_geraet_in(&w, "bena", "dritter");
    nach_anmeldung_mit(&lage_fuer(&w, &pc3, an(true)), &passwort("bena"), &[], K).unwrap();
    gleiche_ab_mit(&lage_fuer(&w, &pc3, an(true)), jetzt()).unwrap();
    assert_eq!(texte(&pc3), vec![AN_DIE_SPIELLEITUNG, NUR_FUER_MICH]);
    // Bekommt es den Schlüssel später, holt es sie, auch ohne neue Fassung.
    let pc4 = zweites_geraet_in(&w, "bena", "vierter");
    gleiche_ab_mit(&lage_fuer(&w, &pc4, an(true)), jetzt()).unwrap();
    assert_eq!(texte(&pc4), vec![AN_DIE_SPIELLEITUNG]);
    nach_anmeldung_mit(&lage_fuer(&w, &pc4, an(true)), &passwort("bena"), &[], K).unwrap();
    assert!(!gleiche_ab_mit(&lage_fuer(&w, &pc4, an(true)), jetzt()).unwrap().unwrap().hochgeladen);
    assert_eq!(texte(&pc4), vec![AN_DIE_SPIELLEITUNG, NUR_FUER_MICH]);
}

/// 0.4.9: Der Wunsch „aus“ übersteht einen Neustart.
#[test]
fn ohne_netz_ausgeschaltet_loescht_der_dienst_beim_naechsten_mal() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    schreibe_notizen(&bena, vec![notiz("n2", AN_DIE_SPIELLEITUNG, true)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(false)), jetzt()).unwrap();
    assert!(alles(&w.dienstdaten).contains("brücke"));
    setze_adresse(&bena, "http://127.0.0.1:1");
    {
        let z = app(&w, &bena);
        stelle_ein(&lage(&z).unwrap().unwrap(), true, false).unwrap();
        assert!(ansicht(&z).aus && ansicht(&z).aus_offen);
        assert!(gleiche_ab(&z, jetzt()).is_err());
    }
    // Neu gestartet, der Dienst ist wieder da.
    setze_adresse(&bena, &w.adresse);
    let z = app(&w, &bena);
    assert!(ansicht(&z).aus_offen && hat_fremdes(&z).unwrap());
    assert_eq!(gleiche_ab(&z, jetzt()).unwrap(), None);
    assert!(!ansicht(&z).aus_offen && ansicht(&z).aus && !hat_fremdes(&z).unwrap());
    assert!(!alles(&w.dienstdaten).contains("brücke"));
    assert_eq!(texte(&bena), vec![AN_DIE_SPIELLEITUNG], "auf dem PC bleibt alles");

    // Vor der Verbindung wieder eingeschaltet: Dann gilt der Wunsch nicht mehr.
    stelle_ein(&ohne_netz(lage(&z).unwrap().unwrap()), false, false).unwrap();
    stelle_ein(&ohne_netz(lage(&z).unwrap().unwrap()), true, false).unwrap();
    assert!(ansicht(&z).aus_offen);
    stelle_ein(&ohne_netz(lage(&z).unwrap().unwrap()), false, false).unwrap();
    assert!(!ansicht(&z).aus_offen && !ansicht(&z).aus);
}

/// 0.5.1: Speichert ein anderes Fenster gerade seine Einstellungen, wartet der
/// Schalter der Cloud darauf und nimmt sie mit.
#[test]
fn der_schalter_der_cloud_ueberschreibt_keine_anderen_einstellungen() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    let z = app(&w, &bena);
    let l = ohne_netz(lage(&z).unwrap().unwrap());
    let vorher = bena.daten.lies_einstellungen().unwrap();
    let mut anders = vorher.clone();
    anders.allgemein.rueckfrage_laden = !vorher.allgemein.rueckfrage_laden;
    std::thread::scope(|s| {
        let halt = sperre(&z.schreibsperre);
        let schalter = s.spawn(|| stelle_ein(&l, true, false));
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(!bena.daten.lies_einstellungen().unwrap().cloud.aus, "er wartet");
        bena.daten.speichere_einstellungen(&anders).unwrap();
        drop(halt);
        schalter.join().unwrap().unwrap();
    });
    let nachher = bena.daten.lies_einstellungen().unwrap();
    assert!(nachher.cloud.aus);
    assert_eq!(nachher.allgemein.rueckfrage_laden, anders.allgemein.rueckfrage_laden, "die andere Einstellung bleibt");
}

/// Ein neues Passwort, bevor dieses Gerät den Schlüssel je geholt hat.
#[test]
fn ein_neues_passwort_erzeugt_keinen_zweiten_schluessel() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), &[], K).unwrap();
    schreibe_notizen(&bena, vec![notiz("n1", NUR_FUER_MICH, false)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();
    let pc2 = zweites_geraet(&w, "bena");
    let z = app(&w, &pc2);
    neues_passwort(&z, &passwort("bena"), "bena Passwort 2", K);
    assert!(pc2.daten.privatschluessel().is_none());
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    assert_eq!(texte(&pc2), vec![NUR_FUER_MICH]);
    let (p, f) = pc2.daten.privatschluessel().unwrap();
    assert!(f.unwrap().oeffne("bena Passwort 2").unwrap().ist_gleich(&p));
}

// ---------- Für die Tests in fernbefehle_tests.rs ----------

/// Ein Takt der Wache: Nur wenn sich etwas tat, gleicht die App ab. Wahr,
/// wenn sie dabei hochlud.
pub(crate) fn takt(z: &Zustand) -> bool {
    hat_fremdes(z).unwrap() && gleiche_ab(z, jetzt()).unwrap().unwrap().hochgeladen
}

/// Der Schlüssel für „Nur für mich“ liegt bereit, dann endet die App, bevor
/// sie etwas hochlädt.
pub(crate) fn lege_schluessel_bereit(z: &Zustand) {
    let l = lage(z).unwrap().unwrap();
    loese_wartendes(z, &l, K).unwrap();
}

/// Das Passwort ist geändert, dann endet die App, bevor sie hochlädt.
pub(crate) fn aendere_nur_hier(z: &Zustand, altes: &str, neues: &str) {
    neues_passwort(z, altes, neues, K);
}

pub(crate) fn private_dabei(z: &Zustand) -> bool {
    ansicht(z).private_dabei
}

/// Ein Abgleich, wie ihn 0.4.8 macht: Alles, was es in der Cloud nicht lesen
/// kann, ersetzt es, und „Nur für mich“ schreibt es ohne Folge.
pub(crate) fn takt_048(z: &Zustand) -> bool {
    let l = lage(z).unwrap().unwrap();
    let mut basis = l.daten.cloudbasis().unwrap();
    let fach: Fach = l.weg.json("GET", "", None).unwrap();
    let lokal = l.daten.cloudstand(&l.wer, &basis.stand).unwrap();
    // Wie bei der Wache: nur bei einer neuen Fassung oder einer eigenen Änderung.
    if fach.version == basis.version && lokal.ecken == basis.stand.ecken {
        return false;
    }
    let e = l.bund.entpacke(true, fach.daten.as_deref().unwrap()).unwrap();
    let gemischt = if fach.version == basis.version { lokal.clone() } else { cloud::fuehre_zusammen(&basis.stand, &lokal, &l.bund.fern_stand(&e, &basis.stand)) };
    l.daten.uebernimm_cloudstand(&l.wer, &gemischt, &lokal).unwrap().unwrap();
    let gleich = l.bund.wie_hochgeladen(&e) == gemischt && e.fach.as_ref() == l.bund.privat.as_ref().map(|(_, f)| f);
    basis.version = fach.version;
    if !gleich {
        let (v, daten) = l.bund.packe(&gemischt, true).unwrap();
        let w: Value = l.weg.json("POST", "", Some(json!({ "basis": fach.version, "verschluesselt": v, "daten": daten }))).unwrap();
        basis.version = w["version"].as_u64().unwrap();
    }
    basis.stand = gemischt;
    l.daten.speichere_cloudbasis(&basis).unwrap();
    !gleich
}
