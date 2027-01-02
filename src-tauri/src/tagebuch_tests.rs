//! Das Tagebuch: wer was darf, zwei PCs ohne Verbindung, Bände, Entwurf und
//! Grenzen. Alles erfunden.

use super::*;
use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung};
use kaiserreich_kern::kalender::{Kalenderregeln, Monat};
use kaiserreich_kern::kampagne::{Kampagne, Person, Platz, Platzsicht, Sicht, Sitzung, Sitzungssicht, lege_bei};
use kaiserreich_kern::sicht::Betrachter;

const W: &str = "tagebuch";

fn werkzeug() -> Werkzeug {
    Werkzeug { id: W.into(), art: "buch".into(), aussehen: AUSSEHEN.into(), ..Default::default() }
}

fn eintrag(id: &str, name: &str, text: &str) -> Bucheintrag {
    let f = |id: &str, wert: &str| Buchfeld { id: id.into(), wert: wert.into(), ..Default::default() };
    Bucheintrag { id: id.into(), register: EINTRAG.into(), name: name.into(), felder: vec![f(TAG, "3. Honigmond 12"), f(TEXT, text)], ..Default::default() }
}

fn band(name: &str) -> Bucheintrag {
    Bucheintrag { register: BAND.into(), name: name.into(), ..Default::default() }
}

/// Die App eines Spielers mit Platz in einer Kampagne.
struct Spielerpc {
    _w: crate::archivbefehle::tests::Welt,
    z: Zustand,
    daten: Datenordner,
    bogen: String,
}
const K: &str = "kampagne00001";

fn spieler() -> Spielerpc {
    let w = crate::archivbefehle::tests::starte();
    let s = w.spieler("bena");
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.spieler) = Some(s.anmeldung.clone());
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: s.kennung.clone(), gruppen: vec![] };
    let anfang = Bogen { besitzer: s.kennung.to_string(), kampagnen: vec![format!("{K}/p1")], ..Bogen::neu("Tinka") };
    let b = Bogenordner::neu(&s.daten).unwrap().speichere(None, &anfang, Wer { wer: s.kennung.als_str(), geraet: "g" }).unwrap();
    let o = Regelordner::neu(&s.daten).unwrap();
    let mut r = o.lies().unwrap();
    let person = Person { bogen: b.id.to_string(), ..Default::default() };
    let schlicht = Werkzeug { aussehen: String::new(), id: "schlicht".into(), ..werkzeug() };
    let sicht = Sicht {
        id: K.into(),
        plaetze: vec![Platzsicht { mein: true, person: Some(person), ..Default::default() }],
        sitzungen: vec![Sitzungssicht { id: "s1".into(), text: "Wir gossen die Minze.".into(), ..Default::default() }],
        werkzeuge: vec![werkzeug(), schlicht],
        ..Default::default()
    };
    lege_bei(&mut r, &[sicht]);
    kaiserreich_kern::ablage::schreibe_atomar(&o.pfad(), &serde_json::to_vec(&r).unwrap()).unwrap();
    Spielerpc { daten: s.daten.clone(), bogen: b.id.to_string(), _w: w, z }
}

impl Spielerpc {
    fn schreibe(&self, e: Bucheintrag) -> Result<String, Fehler> {
        schreibe(&self.z, K, W, &self.bogen, e, None)
    }
    fn lies(&self) -> Tagebuch {
        lies(&self.z, K, W, "").unwrap()
    }
    fn lade(&self) -> Bogen {
        Bogenordner::neu(&self.daten).unwrap().lies(&Kennung::parse(&self.bogen).unwrap()).unwrap()
    }
    /// Schreibt am Tagebuch vorbei, wie ein Abgleich es tut.
    fn von_aussen(&self, mach: impl FnOnce(&mut Bogen)) {
        let da = self.lade();
        let mut neu = da.clone();
        mach(&mut neu);
        Bogenordner::neu(&self.daten).unwrap().speichere(Some(&da), &neu, Wer { wer: "spielleitung", geraet: "anderer" }).unwrap();
    }
}

#[test]
fn der_spieler_schreibt_aendert_und_loescht_alles() {
    let p = spieler();
    let id = p.schreibe(eintrag("", "Am Zaun", "Die Minze wächst.\n\nUnd wie.")).unwrap();
    let t = p.lies();
    assert!(!t.leitung && t.bogen == p.bogen && t.eintraege.len() == 1);
    assert_eq!((feld(&t.eintraege[0], TEXT), feld(&t.eintraege[0], VON)), ("Die Minze wächst.\n\nUnd wie.", ""));
    assert_eq!((t.sitzungen.len(), t.sitzungen[0].text.as_str()), (1, "Wir gossen die Minze."));
    // Auch was die Spielleitung schrieb. Woher es kam, bleibt daran stehen.
    p.von_aussen(|b| {
        let mut e = Bucheintrag { id: "sl00000001".into(), buch: format!("{K}/{W}"), ..eintrag("", "Regen", "Es regnete.") };
        setze(&mut e, VON, LEITUNG);
        b.bucheintraege.push(e);
    });
    p.schreibe(eintrag("sl00000001", "Regen", "Es goss.")).unwrap();
    let sl = p.lies().eintraege.into_iter().find(|e| e.id == "sl00000001").unwrap();
    assert_eq!((feld(&sl, TEXT), feld(&sl, VON)), ("Es goss.", LEITUNG));
    for weg in [id.as_str(), "sl00000001", "gibtesnicht"] {
        loesche(&p.z, K, W, &p.bogen, weg).unwrap();
    }
    assert!(p.lies().eintraege.is_empty());
    // Was nicht passt, kommt nicht hinein, auch nicht mit einem selbst gebauten Befehl.
    assert!(p.schreibe(eintrag("", " ", "Text")).is_err() && p.schreibe(eintrag("", "Ohne Text", " ")).is_err());
    assert!(p.schreibe(Bucheintrag { register: "Beete".into(), ..eintrag("", "a", "b") }).is_err());
    assert!(p.schreibe(eintrag("", "Zu lang", &"x".repeat(ZEICHEN + 1))).is_err());
    for (k, w, b) in [(K, "schlicht", p.bogen.as_str()), (K, W, "fremd00000001"), ("kampagne00002", W, p.bogen.as_str())] {
        assert!(schreibe(&p.z, k, w, b, eintrag("", "a", "b"), None).is_err(), "{k} {w} {b}");
    }
    let gemogelt = { let mut e = eintrag("", "Angeblich", "von oben"); setze(&mut e, VON, LEITUNG); e };
    p.schreibe(gemogelt).unwrap();
    assert_eq!(feld(&p.lies().eintraege[0], VON), "", "woher ein Eintrag kommt, sagt die App, nicht der Absender");
}

#[test]
fn ein_langer_text_bleibt_ganz_und_der_entwurf_ueberlebt() {
    let p = spieler();
    let lang: String = (0..30_000).map(|i| if i % 9 == 8 { ' ' } else { 'ä' }).collect::<String>() + "Ende";
    p.schreibe(eintrag("", "Lang", &lang)).unwrap();
    assert_eq!(feld(&p.lies().eintraege[0], TEXT), lang);
    merke(&p.z, K, W, &p.bogen, Some("{\"name\":\"Halb\"}")).unwrap();
    assert_eq!(p.lies().entwurf.as_deref(), Some("{\"name\":\"Halb\"}"));
    merke(&p.z, K, W, &p.bogen, None).unwrap();
    assert_eq!(p.lies().entwurf, None);
    // An der Grenze geht nichts verloren, und kürzen geht immer.
    let riesig = "x".repeat(190_000);
    let mut voll = vec![];
    let fehler = loop {
        match p.schreibe(eintrag("", "Riesig", &riesig)) {
            Ok(id) => voll.push(id),
            Err(f) => break f,
        }
    };
    assert!(fehler.to_string().contains("Entwurf"), "{fehler}");
    let t = p.lies();
    assert!(t.voll >= 50 && t.eintraege.len() == voll.len() + 1 && t.eintraege.iter().any(|e| feld(e, TEXT) == lang));
    p.schreibe(eintrag(&voll[0], "Riesig", "kurz")).unwrap();
}

#[test]
fn wer_auf_altem_stand_schreibt_loescht_keine_andere_fassung() {
    let p = spieler();
    let id = p.schreibe(eintrag("", "Am Zaun", "Erst")).unwrap();
    let basis = p.lies().eintraege[0].clone();
    // Während das Fenster offen ist, kommt eine andere Fassung an.
    p.von_aussen(|b| {
        setze(&mut b.bucheintraege[0], TEXT, "Von dort");
        setze(&mut b.bucheintraege[0], TAG, "4. Honigmond 12");
    });
    schreibe(&p.z, K, W, &p.bogen, eintrag(&id, "Am Zaun", "Von hier"), Some(basis)).unwrap();
    let t = p.lies();
    assert_eq!((feld(&t.eintraege[0], TEXT), feld(&t.eintraege[0], TAG)), ("Von hier", "4. Honigmond 12"), "was ich nicht anfasste, bleibt das Neuere");
    assert_eq!(t.andere.iter().map(|a| (a.feld.as_str(), a.wert.as_str(), a.leitung)).collect::<Vec<_>>(), [(TEXT, "Von dort", true)]);
    entscheide(&p.z, K, W, &p.bogen, &t.andere[0].id, true).unwrap();
    let t = p.lies();
    assert!(t.andere.is_empty() && feld(&t.eintraege[0], TEXT) == "Von dort");
}

#[test]
fn baende_gehoeren_dem_spieler_und_gehen_nur_leer() {
    let p = spieler();
    // Ein neuer Band kommt zum ersten dazu, auch wenn den noch niemand gestaltet hat.
    let eins = p.lies().baende[0].id.clone();
    let zwei = p.schreibe(band("")).unwrap();
    p.schreibe(Bucheintrag { id: eins.clone(), ..band("Lehrjahre") }).unwrap();
    assert_eq!(p.lies().baende.iter().map(|b| (b.id.clone(), b.name.clone())).collect::<Vec<_>>(), [(eins.clone(), "Lehrjahre".into()), (zwei.clone(), String::new())]);
    let mut e = eintrag("", "Am Zaun", "Text");
    let id = p.schreibe(e.clone()).unwrap();
    assert!(loesche(&p.z, K, W, &p.bogen, &eins).is_err(), "ohne Angabe steht ein Eintrag im ersten Band");
    e.id = id;
    setze(&mut e, IM_BAND, &zwei);
    p.schreibe(e.clone()).unwrap();
    assert!(loesche(&p.z, K, W, &p.bogen, &zwei).is_err());
    p.schreibe(Bucheintrag { id: zwei.clone(), felder: vec![Buchfeld { id: EINBAND.into(), wert: "feder".into(), ..Default::default() }], ..band(&"Ä".repeat(80)) }).unwrap();
    assert!(p.schreibe(band(&"Ä".repeat(81))).is_err());
    loesche(&p.z, K, W, &p.bogen, &eins).unwrap();
    let t = p.lies();
    assert_eq!((t.baende.len(), feld(&t.baende[0], EINBAND), feld(&t.eintraege[0], IM_BAND)), (1, "feder", zwei.as_str()));
    assert!(p.schreibe(Bucheintrag { register: BAND.into(), ..e }).is_err(), "ein Eintrag wird kein Band");
}

#[test]
fn die_spielleitung_liest_alles_und_aendert_nur_ihres() {
    let (_tmp, z) = crate::sitzungsbefehle::tests::starte();
    let daten = z.datenordner().unwrap();
    let ordner = Bogenordner::neu(&daten).unwrap();
    let buch;
    let mut k = Kampagne::neu("Honigfest");
    buch = format!("{}/{W}", k.id);
    let lege = |name: &str| ordner.speichere(None, &Bogen { besitzer: "konto00000001".into(), ..Bogen::neu(name) }, Wer { wer: "konto00000001", geraet: "g" }).unwrap();
    let (a, c) = (lege("Alva"), lege("Cleo"));
    let mit = Bogen { bucheintraege: vec![Bucheintrag { buch, ..eintrag("seins00001", "Meins", "Geheim vor Cleo") }], ..a.clone() };
    ordner.speichere(Some(&a), &mit, Wer { wer: "konto00000001", geraet: "g" }).unwrap();
    k.plaetze = [&a, &c].iter().enumerate().map(|(i, b)| Platz { id: format!("p{i}"), bogen: b.id.to_string(), ..Default::default() }).collect();
    k.werkzeuge = vec![Werkzeug { bogen: a.id.to_string(), ..werkzeug() }];
    let s = |id: &str, stand: &str| Sitzung { id: id.into(), stand: stand.into(), zusammenfassung: "Kurz".into(), plan: "Plan".into(), ..Default::default() };
    k.sitzungen = vec![s("s1", "beendet"), s("s2", "geplant"), s("s3", "laeuft")];
    let k = crate::kampagnenbefehle::schreibend(&z, |o, _, s| o.speichere(None, &k, s)).unwrap();
    let (kid, aid) = (k.id.to_string(), a.id.to_string());
    let t = lies(&z, &kid, W, "").unwrap();
    assert!(t.leitung && t.name == "Alva" && t.figuren.len() == 1, "nur der, dem das Werkzeug gehört");
    assert_eq!((t.eintraege.len(), t.sitzungen.iter().map(|s| s.id.as_str()).collect::<Vec<_>>()), (1, vec!["s1"]));
    let schreib = |e: Bucheintrag| schreibe(&z, &kid, W, &aid, e, None);
    let neu = schreib(eintrag("", "Regen", "Es regnete.")).unwrap();
    schreib(eintrag(&neu, "Regen", "Es goss.")).unwrap();
    assert!(schreib(eintrag("seins00001", "Meins", "Umgeschrieben")).is_err());
    assert!(schreib(band("Ein Band")).is_err());
    assert!(loesche(&z, &kid, W, &aid, "seins00001").is_err());
    assert!(schreibe(&z, &kid, W, c.id.als_str(), eintrag("", "a", "b"), None).is_err(), "Cleo hat dieses Tagebuch nicht");
    let t = lies(&z, &kid, W, "").unwrap();
    assert_eq!(t.eintraege.iter().map(|e| (e.name.as_str(), feld(e, TEXT), feld(e, VON))).collect::<Vec<_>>(), [("Meins", "Geheim vor Cleo", ""), ("Regen", "Es goss.", LEITUNG)]);
    loesche(&z, &kid, W, &aid, &neu).unwrap();
    assert_eq!(lies(&z, &kid, W, "").unwrap().eintraege.len(), 1);
}

#[test]
fn tage_von_bis_stehen_im_kalender() {
    let m = |name: &str| Monat { name: name.into(), tage: 30, farbe: None };
    let k = Kalender::neu(None, "Beet", Kalenderregeln { monate: vec![m("Honigmond"), m("Minzmond")], ..Default::default() });
    let (a, e) = lies_tage(&k, "3. bis 7. Minzmond 12", "").unwrap();
    assert_eq!(e - a, 4);
    for (von, bis) in [("3.", "7. Minzmond 12"), ("3. Minzmond", "7. Minzmond 12"), ("3. Minzmond 12", "7. Minzmond 12")] {
        assert_eq!(lies_tage(&k, von, bis).unwrap(), (a, e), "{von}");
    }
    let fuenf = lies_tage(&k, "5. Minzmond 12", "").unwrap();
    assert!(a <= fuenf.0 && fuenf.1 <= e);
    assert_eq!(lies_tage(&k, "29. Honigmond 12", "2. Minzmond 12").map(|(a, e)| e - a), Ok(3));
    assert!(lies_tage(&k, "9. Minzmond 12", "7. Minzmond 12").is_err() && lies_tage(&k, "irgendwann", "").is_err());
}

#[test]
fn zwei_pcs_ohne_netz_behalten_beide_fassungen() {
    let p = spieler();
    let id = p.schreibe(eintrag("", "Am Zaun", "Erst")).unwrap();
    let vorher = p.lade();
    // Hier und dort zugleich geändert, dort dazu ein neuer Eintrag.
    p.schreibe(eintrag(&id, "Am Zaun", "Von hier")).unwrap();
    let mut dort = vorher.clone();
    setze(&mut dort.bucheintraege[0], TEXT, "Von dort");
    dort.bucheintraege.push(Bucheintrag { id: "dort000001".into(), buch: format!("{K}/{W}"), ..eintrag("", "Regen", "Es regnete.") });
    std::thread::sleep(std::time::Duration::from_millis(5));
    // Der andere PC kannte nur den Stand von vorher, der Abgleich vereint.
    Bogenordner::neu(&p.daten).unwrap().speichere(Some(&vorher), &dort, Wer { wer: "spielleitung", geraet: "anderer" }).unwrap();
    let t = p.lies();
    assert_eq!(t.eintraege.len(), 2);
    let e = t.eintraege.iter().find(|e| e.id == id).unwrap();
    assert_eq!((feld(e, TEXT), t.andere.len(), t.andere[0].wert.as_str()), ("Von dort", 1, "Von hier"), "die spätere gilt, die frühere bleibt lesbar");
    entscheide(&p.z, K, W, &p.bogen, &t.andere[0].id, false).unwrap();
    let t = p.lies();
    assert!(t.andere.is_empty() && t.eintraege.iter().any(|e| feld(e, TEXT) == "Von dort"));
}
