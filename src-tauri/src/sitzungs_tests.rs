//! Dateien, Blogs, Lieferungen und Kampagnen-Texte in der App. Alles erfunden.

use super::*;
use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung};
use kaiserreich_kern::kampagne::{Ablagesicht, Person, Platzsicht, Sicht, Werkzeug, lege_bei};
use kaiserreich_kern::krypto::Kosten;
use kaiserreich_kern::sicht::Betrachter;

pub(crate) fn starte() -> (tempfile::TempDir, Zustand) {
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

fn lege_an(z: &Zustand, name: &str) -> Kampagne {
    schreibend(z, |o, _, s| o.speichere(None, &Kampagne::neu(name), s)).unwrap()
}

#[test]
fn der_kampagnenordner_nimmt_nur_erlaubtes_und_liegt_verschluesselt() {
    let (tmp, z) = starte();
    let k = lege_an(&z, "Honigfest");
    let datei = |n: &str, b: &[u8]| {
        let p = tmp.path().join(n);
        std::fs::write(&p, b).unwrap();
        p
    };
    let pfade = [datei("Karte.pdf", b"%PDF-1.7 Karte"), datei("spiel.exe", b"MZ\x90\0"), datei("Notiz.txt", "Grüße".as_bytes())];
    let neu = lege_ab(&z, k.id.als_str(), &pfade).unwrap();
    assert_eq!((neu.dateien.len(), neu.abgelehnt.len()), (2, 1));
    assert!(neu.abgelehnt[0].starts_with("spiel.exe"));
    let text = zeige(&z, k.id.als_str(), &neu.dateien[1].datei).unwrap();
    assert_eq!((text.art, text.inhalt.as_str()), ("text", "Grüße"));
    let pfad = Kampagnenordner::neu(&z.datenordner().unwrap()).unwrap().dateipfad(&k.id, &neu.dateien[0].datei).unwrap();
    assert!(kaiserreich_kern::krypto::ist_verschluesselt(&std::fs::read(pfad).unwrap()));
    assert!(zeige(&z, k.id.als_str(), "kampagne.json").is_err());
}

#[test]
fn eine_lieferung_legt_die_kampagne_an_und_sichert_vorher() {
    let (tmp, z) = starte();
    let o = tmp.path().join("Rueckgabe");
    std::fs::create_dir_all(o.join("bilder")).unwrap();
    std::fs::write(o.join("kampagne.yaml"), "kampagne: { kennung: honigfest, name: Honigfest, status: bestaetigt }").unwrap();
    std::fs::write(o.join("gestaltung.yaml"), "bilder:\n  banner: { datei: bilder/banner.png, status: bestaetigt }").unwrap();
    image::DynamicImage::new_rgb8(90, 30).save(o.join("bilder/banner.png")).unwrap();
    let g = sieh_nach(&z, "", &o).unwrap();
    assert!(g.kampagne.is_empty() && g.vorschau.geht, "{:?}", g.vorschau.maengel);
    let an: Vec<String> = g.vorschau.zeilen.iter().filter(|x| x.an).map(|x| x.id.clone()).collect();
    assert!(Kampagnenordner::neu(&z.datenordner().unwrap()).unwrap().alle().is_empty(), "die Vorschau schreibt nichts");
    let id = uebernimm(&z, "", &o, &an).unwrap();
    let k = Kampagnenordner::neu(&z.datenordner().unwrap()).unwrap().lies(&kennung(&id).unwrap()).unwrap();
    assert!(k.name == "Honigfest" && k.aussehen.banner.starts_with("bild-"));
    // Dieselbe Kennung trifft wieder dieselbe Kampagne, und das Banner bleibt ungehakt.
    let g = sieh_nach(&z, "", &o).unwrap();
    assert_eq!((g.kampagne.as_str(), g.vorschau.zeilen.iter().filter(|x| x.an).count()), (id.as_str(), 0));
    // Eine fehlerhafte ändert nichts.
    std::fs::write(o.join("fraktionen.yaml"), "fraktionen: [").unwrap();
    assert!(uebernimm(&z, &id, &o, &["name".into()]).is_err());
}

#[test]
fn kampagnen_texte_folgen_und_verschwinden_wieder() {
    let (tmp, z) = starte();
    let (a, b) = (lege_an(&z, "Honigfest"), lege_an(&z, "Andere"));
    let ordner = tmp.path().join("Kampagnen-Texte");
    assert!(!runde(&z) && !ordner.exists(), "ab Werk aus");
    schalte(&z, a.id.als_str(), true).unwrap();
    assert!(ordner.join("Honigfest/kampagne.yaml").is_file() && !ordner.join("Andere").exists());
    schreibend(&z, |o, _, s| o.speichere(Some(&a), &Kampagne { name: "Metfest".into(), ..a.clone() }, s)).unwrap();
    runde(&z);
    assert!(ordner.join("Metfest/kampagne.yaml").is_file() && !ordner.join("Honigfest").exists());
    schalte(&z, b.id.als_str(), true).unwrap();
    assert_eq!(textstand(&z).unwrap().kampagnen.len(), 2);
    std::fs::write(ordner.join("meins.txt"), "x").unwrap();
    assert!(!schalte(&z, a.id.als_str(), false).unwrap());
    assert!(schalte(&z, b.id.als_str(), false).unwrap(), "eigene Dateien bleiben liegen");
    assert!(ordner.join("meins.txt").is_file() && !ordner.join("Andere").exists() && textstand(&z).unwrap().kampagnen.is_empty());
}

/// Der eigene Blog, und was ein Spieler mit selbst gebauten Befehlen versucht.
#[test]
fn ein_spieler_schreibt_nur_im_eigenen_blog() {
    let w = crate::archivbefehle::tests::starte();
    let s = w.spieler("bena");
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.spieler) = Some(s.anmeldung.clone());
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: s.kennung.clone(), gruppen: vec![] };
    let ordner = Bogenordner::neu(&s.daten).unwrap();
    let neu = |besitzer: &str| ordner.speichere(None, &Bogen { besitzer: besitzer.into(), ..Bogen::neu("Tinka") }, Wer { wer: besitzer, geraet: "g" }).unwrap().id.to_string();
    let (meiner, fremder) = (neu(s.kennung.als_str()), neu("konto-anderes"));
    const K: &str = "kampagne00001";
    let regeln = |mein: bool| {
        let o = Regelordner::neu(&s.daten).unwrap();
        let mut r = o.lies().unwrap();
        let person = Person { bogen: meiner.clone(), ..Default::default() };
        let ablage = vec![Ablagesicht { datei: "datei-karte0000001.txt".into(), ..Default::default() }];
        lege_bei(&mut r, &[Sicht { id: K.into(), plaetze: vec![Platzsicht { mein, person: Some(person), ..Default::default() }], ablage, ..Default::default() }]);
        ablage::schreibe_atomar(&o.pfad(), &serde_json::to_vec(&r).unwrap()).unwrap();
    };
    let beitrag = |id: &str, text: &str| Beitrag { id: id.into(), kampagne: K.into(), text: text.into(), ..Default::default() };
    regeln(false);
    assert!(schreibe_beitrag(&z, &meiner, beitrag("b1", "x"), true).is_err(), "ohne Platz kein neuer Beitrag");
    regeln(true);
    schreibe_beitrag(&z, &meiner, beitrag("b1", "Nur ein Gedanke"), false).unwrap();
    let id = Kennung::parse(&meiner).unwrap();
    assert!(ordner.lies(&id).unwrap().blog.is_empty(), "ein Entwurf steht nie im Bogen");
    assert_eq!(mein_blog(&z, K).unwrap().entwuerfe.len(), 1);
    schreibe_beitrag(&z, &meiner, beitrag("b1", "Fertig"), true).unwrap();
    let stand = mein_blog(&z, K).unwrap();
    assert_eq!((stand.entwuerfe.len(), stand.beitraege.len(), stand.beitraege[0].beitrag.am > 0), (0, 1, true));
    // Ohne Platz bleibt der Beitrag und lässt sich noch ändern und löschen.
    regeln(false);
    schreibe_beitrag(&z, &meiner, beitrag("b1", "Geändert"), true).unwrap();
    assert_eq!(ordner.lies(&id).unwrap().blog[0].text, "Geändert");
    // Fremdes, zu Langes, erfundene Bilder und nicht genannte Dateien.
    regeln(true);
    assert!(schreibe_beitrag(&z, &fremder, beitrag("b2", "x"), true).is_err());
    assert!(loesche_beitrag(&z, &fremder, "b1", false).is_err());
    assert!(lege_blogbild(&z, &fremder, b"x").is_err());
    assert!(schreibe_beitrag(&z, &meiner, beitrag("b3", &"a".repeat(blog::LAENGSTER_TEXT + 1)), true).is_err());
    let mit_bild = Beitrag { bilder: vec![Beitragsbild { id: "../bogen.json".into(), ..Default::default() }], ..beitrag("b4", "x") };
    assert!(schreibe_beitrag(&z, &meiner, mit_bild, true).is_err());
    let k = Kampagnenordner::neu(&s.daten).unwrap();
    let geheim = k.lege_ablage(&kennung(K).unwrap(), "geheim.txt", b"GEHEIM").unwrap();
    assert!(lies_ablage(&z, K, &geheim).is_err(), "nur was die Sicht nennt");
    assert!(matches!(als_spielleitung(&z), Err(Fehler::NurSpielleitung)));
    loesche_beitrag(&z, &meiner, "b1", false).unwrap();
    assert!(mein_blog(&z, K).unwrap().beitraege.is_empty());
}

/// 0.6.12: Im Eingang meldet die App jede Lieferung, bis sie abgehakt ist,
/// und wieder, sobald das Projekt sie ändert. Sie schreibt dort nichts.
#[test]
fn der_eingang_meldet_neues_und_geaendertes() {
    let tmp = tempfile::tempdir().unwrap();
    let texte = tmp.path().join("Kampagnen-Texte");
    let l = texte.join("Eingang").join("Honigfest 2");
    std::fs::create_dir_all(&l).unwrap();
    std::fs::create_dir_all(texte.join("Eingang").join("Nur Notizen")).unwrap();
    std::fs::write(l.join("kampagne.yaml"), "kampagne:\n  name: Das Honigfest\n").unwrap();
    let mut fertig = std::collections::BTreeMap::new();
    let da = super::eingang_in(&texte, &fertig);
    assert_eq!(da.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Honigfest 2"], "ein Ordner ohne Formular zählt nicht");
    // Abgehakt: still, bis sich etwas ändert.
    fertig.insert("Honigfest 2".to_string(), super::abdruck(&l));
    assert!(super::eingang_in(&texte, &fertig).is_empty());
    std::fs::write(l.join("quests.yaml"), "quests: []\n").unwrap();
    assert_eq!(super::eingang_in(&texte, &fertig).len(), 1, "geändert heißt neu");
    assert_eq!(std::fs::read_dir(&l).unwrap().count(), 2, "die App legt im Eingang nichts ab");
    assert!(super::eingang_in(&tmp.path().join("fehlt"), &fertig).is_empty());
}

/// 0.6.12: Bilder liegen als Kopie im Stand, Überholtes verschwindet dort,
/// und die Liste der Änderungen nennt, was neu geschrieben wird.
#[test]
fn bilder_und_die_liste_der_aenderungen() {
    let tmp = tempfile::tempdir().unwrap();
    let (ordner, quelle) = (tmp.path().join("Texte"), tmp.path().join("bild-a.png"));
    std::fs::create_dir_all(ordner.join("Fest").join("bilder")).unwrap();
    std::fs::write(&quelle, b"PNG").unwrap();
    std::fs::write(ordner.join("Fest").join("bilder").join("alt.png"), b"x").unwrap();
    std::fs::write(ordner.join("Fest").join("quests.yaml"), "gleich").unwrap();
    let texte = std::collections::BTreeMap::from([("Fest/bilder.yaml".to_string(), "bilder:\n- datei: bild-a.png\n  liegt_in: bilder/bild-a.png\n".to_string()), ("Fest/quests.yaml".to_string(), "gleich".to_string())]);
    super::kopiere_bilder(&ordner, &texte, &std::collections::BTreeMap::from([("bild-a.png".to_string(), quelle.clone())]));
    assert_eq!(std::fs::read(ordner.join("Fest").join("bilder").join("bild-a.png")).unwrap(), b"PNG");
    assert!(!ordner.join("Fest").join("bilder").join("alt.png").exists() && quelle.is_file());
    let liste = super::geaendert_liste(&ordner, &texte, 1_798_362_000);
    assert!(liste.contains("2026-12-27 09:00 UTC  Fest/bilder.yaml") && !liste.contains("quests.yaml"), "{liste}");
    assert_eq!(super::zeitstempel(0), "1970-01-01 00:00 UTC");
}

/// 0.6.12: Einträge eines Buchs aus einer Datei hängen sich an einen Bogen,
/// in der Reihenfolge der Datei, und ein zweites Einlesen verdoppelt nichts.
#[test]
fn bucheintraege_aus_einer_datei_haengen_sich_einmal_an() {
    let e = |id: &str, register: &str, name: &str| Bucheintrag { id: id.into(), register: register.into(), name: name.into(), verdeckt: true, ..Default::default() };
    let mut b = Bogen::neu("Alva");
    b.bucheintraege = vec![Bucheintrag { id: "alt".into(), buch: "k/buch".into(), name: "Schon da".into(), ..Default::default() }];
    let datei = vec![e("", "Beete", "Am Zaun"), e("", "Beete", "Am Bach"), e("alt", "Beete", "Überschreibt nichts"), e("fest", "Fragen", "Warum welkt es?")];
    let (neu, dazu, schon) = super::haenge_bucheintraege_an(&b, "k/buch", datei.clone(), 1000).unwrap();
    assert_eq!((dazu, schon), (3, 1));
    assert_eq!(neu.bucheintraege.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Schon da", "Am Zaun", "Am Bach", "Warum welkt es?"]);
    assert!(neu.bucheintraege[1..].iter().all(|x| x.buch == "k/buch" && !x.verdeckt && !x.id.is_empty()));
    assert!(neu.bucheintraege[1].am < neu.bucheintraege[2].am, "die Reihenfolge der Datei bleibt");
    let (noch, dazu, schon) = super::haenge_bucheintraege_an(&neu, "k/buch", datei, 2000).unwrap();
    assert_eq!((dazu, schon, noch.bucheintraege.len()), (0, 4, 4), "ein zweites Einlesen verdoppelt nichts");
    let lang = vec![Bucheintrag { name: "x".repeat(401), ..Default::default() }];
    assert!(super::haenge_bucheintraege_an(&b, "k/buch", lang, 1).is_err());
    // 0.6.28: Was nicht mehr abzugleichen wäre, kommt gar nicht erst hinein.
    let viel: Vec<Bucheintrag> = (0..30)
        .map(|i| Bucheintrag { id: format!("viel{i}"), felder: vec![kaiserreich_kern::bogen::Buchfeld { id: "Text".into(), wert: "x".repeat(19_000), ..Default::default() }], ..Default::default() })
        .collect();
    assert!(super::haenge_bucheintraege_an(&b, "k/buch", viel[..5].to_vec(), 1).is_ok());
    assert!(super::haenge_bucheintraege_an(&b, "k/buch", viel, 1).unwrap_err().to_string().contains("zu groß"));
}

/// 0.6.12: Die Spielleitung hängt Einträge eines Buchs an den Bogen eines
/// Charakters mit Platz. Der Weg läuft durch, mit Sicherung davor, und lehnt
/// ab, was nicht passt.
#[test]
fn die_spielleitung_uebernimmt_bucheintraege_an_einen_bogen() {
    use kaiserreich_kern::kampagne::{Platz, Register, Werkzeug};
    let (_tmp, z) = starte();
    let daten = z.datenordner().unwrap();
    let geraet = geraetekennung(&z).unwrap();
    let mut b = Bogen::neu("Alva");
    b.besitzer = "konto00000001".into();
    let b = Bogenordner::neu(&daten).unwrap().speichere(None, &b, Wer { wer: "spielleitung", geraet: &geraet }).unwrap();
    let mut k = Kampagne::neu("Honigfest");
    k.plaetze = vec![Platz { id: "p1".into(), bogen: b.id.to_string(), ..Default::default() }];
    k.werkzeuge = vec![Werkzeug { id: "buch".into(), art: "buch".into(), register: vec![Register { id: "Beete".into(), ..Default::default() }], ..Default::default() }];
    let k = schreibend(&z, |o, _, s| o.speichere(None, &k, s)).unwrap();
    let e = |register: &str, name: &str| Bucheintrag { register: register.into(), name: name.into(), ..Default::default() };
    let (kid, bid) = (k.id.to_string(), b.id.to_string());
    assert_eq!(uebernimm_bucheintraege(&z, &kid, "buch", &bid, vec![e("Beete", "Am Zaun"), e("Beete", "Am Bach")]).unwrap(), (2, 0));
    assert_eq!(uebernimm_bucheintraege(&z, &kid, "buch", &bid, vec![e("Beete", "Am Zaun"), e("Beete", "Neu")]).unwrap(), (1, 1));
    let da = Bogenordner::neu(&daten).unwrap().lies(&b.id).unwrap();
    assert_eq!(da.bucheintraege.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Am Zaun", "Am Bach", "Neu"]);
    assert!(da.bucheintraege.iter().all(|x| x.buch == format!("{kid}/buch")));
    assert!(uebernimm_bucheintraege(&z, &kid, "buch", &bid, vec![e("Fremd", "x")]).is_err(), "ein Register, das das Buch nicht hat");
    assert!(uebernimm_bucheintraege(&z, &kid, "fehlt", &bid, vec![]).is_err());
    assert!(uebernimm_bucheintraege(&z, &kid, "buch", "figur00000009", vec![]).is_err(), "ohne Platz kein Ziel");
}

/// 0.6.13: Wer die Grenzen am Fenster vorbei umgehen will: ein Buch, das es
/// für den Spieler nicht gibt, und ein Aufstieg über das freigegebene Level.
#[test]
fn buch_und_levelgrenze_gelten_auch_fuer_selbst_gebaute_befehle() {
    let w = crate::archivbefehle::tests::starte();
    let s = w.spieler("bena");
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.spieler) = Some(s.anmeldung.clone());
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: s.kennung.clone(), gruppen: vec![] };
    let ordner = Bogenordner::neu(&s.daten).unwrap();
    const K: &str = "kampagne00001";
    let anfang = Bogen { besitzer: s.kennung.to_string(), kampagnen: vec![format!("{K}/p1")], ..Bogen::neu("Tinka") };
    let b = ordner.speichere(None, &anfang, Wer { wer: s.kennung.als_str(), geraet: "g" }).unwrap();
    let o = Regelordner::neu(&s.daten).unwrap();
    let mut r = o.lies().unwrap();
    let person = Person { bogen: b.id.to_string(), ..Default::default() };
    let werkzeug = |id: &str, art: &str| Werkzeug { id: id.into(), art: art.into(), ..Default::default() };
    let sicht = Sicht { id: K.into(), level_bis: 3, plaetze: vec![Platzsicht { mein: true, person: Some(person), ..Default::default() }], werkzeuge: vec![werkzeug("beetbuch", "buch"), werkzeug("rolle", "faecher")], ablage: vec![Ablagesicht { id: "karte".into(), beschreibbar: true, ..Default::default() }, Ablagesicht { id: "brief".into(), ..Default::default() }], ..Default::default() };
    lege_bei(&mut r, &[sicht]);
    ablage::schreibe_atomar(&o.pfad(), &serde_json::to_vec(&r).unwrap()).unwrap();

    let e = |buch: &str| Bucheintrag { buch: format!("{K}/{buch}"), name: "Am Zaun".into(), ..Default::default() };
    schreibe_bucheintrag(&z, b.id.als_str(), e("beetbuch")).unwrap();
    for falsch in ["rolle", "gibtesnicht", "beetbuch/x", ""] {
        assert!(schreibe_bucheintrag(&z, b.id.als_str(), e(falsch)).is_err(), "{falsch}");
    }
    let mut da = ordner.lies(&b.id).unwrap();
    da.bucheintraege = (0..BUCH_HOECHSTENS).map(|i| Bucheintrag { id: format!("e{i}"), ..e("beetbuch") }).collect();
    ordner.speichere(Some(&ordner.lies(&b.id).unwrap()), &da, Wer { wer: s.kennung.als_str(), geraet: "g" }).unwrap();
    assert!(schreibe_bucheintrag(&z, b.id.als_str(), e("beetbuch")).is_err(), "das Buch ist voll");
    schreibe_bucheintrag(&z, b.id.als_str(), Bucheintrag { id: "e1".into(), name: "Neu".into(), ..e("beetbuch") }).unwrap();

    // Auf ein Blatt zeichnet er nur, wenn die Spielleitung es dafür freigab (0.6.17).
    let blatt = |d: &str| format!("{K}/{d}");
    let strich = |id: &str| Blattnotiz { id: id.into(), striche: "rot 20 1,1 5,5".into(), blatt: "fremd/blatt".into(), verdeckt: true, ..Default::default() };
    schreibe_blatt(&z, b.id.als_str(), &blatt("karte"), vec![strich("strich0000001"), strich("strich0000002")], &[]).unwrap();
    for falsch in ["brief", "gibtesnicht", ""] {
        assert!(schreibe_blatt(&z, b.id.als_str(), &blatt(falsch), vec![strich("strich0000003")], &[]).is_err(), "{falsch}");
    }
    assert!(schreibe_blatt(&z, b.id.als_str(), &blatt("karte"), vec![strich("../x")], &[]).is_err());
    schreibe_blatt(&z, b.id.als_str(), &blatt("karte"), vec![Blattnotiz { text: "Hier wächst Minze".into(), ..strich("strich0000002") }], &["strich0000001".into()]).unwrap();
    let steht = blattstand(&z, K, "karte").unwrap();
    assert_eq!((steht.bogen.as_str(), steht.notizen.len(), steht.von.len()), (b.id.als_str(), 1, 0));
    assert!(steht.notizen[0].text.starts_with("Hier") && !steht.notizen[0].verdeckt && steht.notizen[0].am > 0);
    assert!(blattstand(&z, K, "brief").unwrap().notizen.is_empty());
    let viele = (0..41).map(|i| strich(&format!("strich00001{i:02}"))).collect();
    assert!(schreibe_blatt(&z, b.id.als_str(), &blatt("karte"), viele, &[]).is_err(), "die Blätter sind voll");
    let voll = ordner.lies(&b.id).unwrap();
    // Am Zeichnen vorbei, mit einem selbst gebauten Bogen, kommt nichts auf ein Blatt.
    let gebaut = Bogen { blattnotizen: vec![Blattnotiz { blatt: blatt("brief"), text: "Geschmuggelt".into(), ..strich("strich0000009") }], ..voll.clone() };
    crate::bogenbefehle::speichere_fuer_test(&z, &voll, &gebaut).unwrap();
    assert_eq!(ordner.lies(&b.id).unwrap().blattnotizen, voll.blattnotizen);
    // Eine Kopie nimmt nicht mit, was jemand auf Blätter schrieb.
    assert!(ordner.kopiere(&b.id, "Zwilling", Wer { wer: s.kennung.als_str(), geraet: "g" }).unwrap().blattnotizen.is_empty());

    let auf = |von: &Bogen, l: u32, kampagnen: Vec<String>| {
        let aufstiege = (1..=l).map(|l| serde_json::from_value(serde_json::json!({ "id": format!("stufe-{l}"), "level": l })).unwrap()).collect();
        Bogen { aufstiege, kampagnen, ..von.clone() }
    };
    let da = ordner.lies(&voll.id).unwrap();
    let hier = || vec![format!("{K}/p1")];
    crate::bogenbefehle::speichere_fuer_test(&z, &da, &auf(&da, 3, hier())).unwrap();
    let da = ordner.lies(&voll.id).unwrap();
    // Das Fenster behauptet, der Bogen sei schon auf Level 9 oder in keiner Kampagne.
    assert!(crate::bogenbefehle::speichere_fuer_test(&z, &auf(&da, 9, hier()), &auf(&da, 9, hier())).is_err());
    assert!(crate::bogenbefehle::speichere_fuer_test(&z, &da, &auf(&da, 9, vec![])).is_err());
}
