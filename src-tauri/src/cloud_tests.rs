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
    Cloudeinstellung { aus: false, verschluesselt }
}

fn passwort(name: &str) -> String {
    format!("{name} Passwort 1")
}

/// Derselbe Spieler auf einem zweiten, frischen Gerät.
fn zweites_geraet(w: &Welt, name: &str) -> Spieler {
    let d = Datenordner::neu(w._tmp.path().join(format!("{name}-zweiter-pc")));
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
        geaendert: kaiserreich_kern::artikel::kopf::jetzt(),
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
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), K), "der Schlüssel für „Nur für mich“ entsteht");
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
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &pc2, an(false)), &passwort("bena"), K));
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
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), K));
    schreibe_notizen(&bena, vec![notiz("n1", NUR_FUER_MICH, false)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();
    let pc2 = zweites_geraet(&w, "bena");
    // Nach einem Zwangs-Reset passt das alte Passwort nicht mehr zum Fach:
    // Es entsteht ein neuer Schlüssel, die alte Notiz bleibt in der Cloud zu.
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &pc2, an(true)), "ein ganz neues Passwort", K));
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
    nach_anmeldung_mit(&lage_fuer(&w, &bena, an(false)), &passwort("bena"), K);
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
    let l = lage_fuer(&w, &bena, Cloudeinstellung { aus: true, verschluesselt: false });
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
    nach_anmeldung_mit(&lage_fuer(&w, &pc1, an(true)), &passwort("bena"), K);
    gleiche_ab_mit(&lage_fuer(&w, &pc1, an(true)), jetzt()).unwrap();
    assert!(nach_anmeldung_mit(&lage_fuer(&w, &pc2, an(true)), &passwort("bena"), K));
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

/// Nach dem Zurückspielen einer Rück-Sicherung verliert kein Spieler Notizen,
/// die er danach geschrieben hat.
#[test]
fn eine_ruecksicherung_loescht_keine_neueren_notizen() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    nach_anmeldung_mit(&lage_fuer(&w, &bena, an(true)), &passwort("bena"), K);
    let ab = |s: &Spieler| gleiche_ab_mit(&lage_fuer(&w, s, an(true)), jetzt()).unwrap().unwrap();
    schreibe_notizen(&bena, vec![notiz("n1", "Von damals", true)]);
    ab(&bena);
    let sicherung = w.sicherung();
    schreibe_notizen(&bena, vec![notiz("n2", NUR_FUER_MICH, false)]);
    ab(&bena);
    schreibe_notizen(&bena, vec![notiz("n3", AN_DIE_SPIELLEITUNG, true)]);
    ab(&bena);
    let alle = texte(&bena);
    assert_eq!(alle.len(), 3);

    // Der Dienst lief weiter: Das neuere Fach bleibt dort, samt Freigabe.
    w.ersetze(&sicherung);
    assert!(!ab(&bena).hochgeladen, "auf dem Server liegt noch der heutige Stand");
    assert_eq!(texte(&bena), alle);
    let (konten, _) = hole_spielerkonten_fuer(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap();
    assert_eq!(konten[bena.kennung.als_str()].notizen.len(), 2);

    // Der Dienst hatte das Fach verloren, und niemand glich seither ab.
    let cloud = w.dienstdaten.join("cloud");
    std::fs::remove_dir_all(&cloud).unwrap();
    w.ersetze(&sicherung);
    assert!(ab(&bena).hochgeladen);
    assert_eq!(texte(&bena), alle);
    let (konten, _) = hole_spielerkonten_fuer(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap();
    assert_eq!(konten[bena.kennung.als_str()].notizen.len(), 2, "die Freigabe geht neu hinauf");
    ab(&bena);
    assert!(!ab(&bena).hochgeladen, "danach ist Ruhe");
}

/// Der Server ist neu aufgesetzt, die Apps haben schon wieder abgeglichen,
/// und erst dann kommt die Rück-Sicherung.
#[test]
fn eine_ruecksicherung_auf_einen_frischen_dienst_fuehrt_beides_zusammen() {
    let w = starte();
    let pc1 = spieler_mit_welt(&w, "bena");
    let ab = |s: &Spieler| gleiche_ab_mit(&lage_fuer(&w, s, an(false)), jetzt()).unwrap().unwrap();
    for (id, text) in [("n1", "Eins"), ("n2", "Zwei"), ("n3", "Drei")] {
        schreibe_notizen(&pc1, vec![notiz(id, text, true)]);
        ab(&pc1);
    }
    // Schon angemeldet, aber noch nie abgeglichen.
    let pc2 = zweites_geraet(&w, "bena");
    let sicherung = w.sicherung();
    schreibe_notizen(&pc1, vec![notiz("n4", "Vier", true)]);
    std::fs::remove_dir_all(w.dienstdaten.join("cloud")).unwrap();
    // Auf dem frischen Server meldet sich zuerst ein neuer PC.
    schreibe_notizen(&pc2, vec![notiz("n5", "Fünf", true)]);
    ab(&pc2);
    w.ersetze(&sicherung);
    ab(&pc2);
    assert_eq!(texte(&pc2), ["Drei", "Eins", "Fünf", "Zwei"], "die alten Notizen kommen dazu");
    ab(&pc1);
    ab(&pc2);
    for s in [&pc1, &pc2] {
        assert_eq!(texte(s), ["Drei", "Eins", "Fünf", "Vier", "Zwei"]);
    }
    // Löschen geht danach wieder wie sonst.
    let b = bereich(&pc1);
    let mut e = b.lese_ecke(&nutzer(&pc1)).unwrap();
    e.notizen.retain(|n| n.id != "n1");
    b.speichere_lese_ecke(&nutzer(&pc1), e).unwrap();
    ab(&pc1);
    ab(&pc2);
    assert_eq!(texte(&pc2), ["Drei", "Fünf", "Vier", "Zwei"]);
}

/// War die Cloud zur Zeit der Sicherung unverschlüsselt, schaltet das
/// Zurückspielen die Verschlüsselung nicht wieder aus.
#[test]
fn eine_ruecksicherung_schaltet_die_verschluesselung_nicht_aus() {
    let w = starte();
    let bena = spieler_mit_welt(&w, "bena");
    schreibe_notizen(&bena, vec![notiz("n1", "Von damals", true)]);
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(false)), jetzt()).unwrap();
    let sicherung = w.sicherung();
    for id in ["n2", "n3"] {
        schreibe_notizen(&bena, vec![notiz(id, "Von heute", true)]);
        gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();
    }
    std::fs::remove_dir_all(w.dienstdaten.join("cloud")).unwrap();
    w.ersetze(&sicherung);
    let fach = || std::fs::read_to_string(w.dienstdaten.join("cloud").join(bena.kennung.als_str()).join("fach.json")).unwrap();
    assert!(fach().contains("Von damals"));
    gleiche_ab_mit(&lage_fuer(&w, &bena, an(true)), jetzt()).unwrap();
    assert!(!fach().contains("Von damals"));
}
