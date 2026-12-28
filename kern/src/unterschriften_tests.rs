//! Unterschriften: verdeckt, aufgedeckt, nachgetragen. Alles ist erfunden.

use super::*;
use crate::bogen::Abgabe;
use crate::kampagne::{Fraktion, Tag, sicht as kampagnensicht};
use crate::kennung::Kennung;

const K: &str = "kampagne00001";
const A: &str = "konto00000001";
const B: &str = "konto00000002";
const X: &str = "figur00000001";
const Y: &str = "figur00000002";

fn bogen(id: &str, konto: &str) -> Bogen {
    let mut b = Bogen::neu(&format!("Figur {id}"));
    b.id = Kennung::parse(id).unwrap();
    b.besitzer = konto.into();
    b.art = "charakter".into();
    b
}

fn abgabe(blatt: &str, stand: &str, am: i64) -> Abgabe {
    fuer("rosen", blatt, stand, am)
}

fn fuer(fraktion: &str, blatt: &str, stand: &str, am: i64) -> Abgabe {
    Abgabe { id: blatt.into(), kampagne: K.into(), fraktion: fraktion.into(), stand: stand.into(), fassung: 1, am, ..Default::default() }
}

fn rat() -> (Kampagne, BTreeMap<String, Bogen>) {
    let mut k = Kampagne::neu("Gartenrat");
    k.id = Kennung::parse(K).unwrap();
    k.stand = "laeuft".into();
    k.mit_fraktionen = true;
    let f = |id: &str, sicht: &str| Fraktion { id: id.into(), name: format!("Beet {id}"), sicht: sicht.into(), stimmt: true, ..Default::default() };
    k.fraktionen = vec![f("rosen", "alle"), f("kohl", "alle"), f("moos", "")];
    k.plaetze = [("p1", X, "rosen"), ("p2", Y, "kohl")].map(|(id, b, f)| Platz { id: id.into(), bogen: b.into(), fraktion: f.into(), ..Default::default() }).into();
    k.blaetter = vec![
        Blatt { id: "zaun".into(), name: "Zaun".into(), text: "Der Zaun bleibt.".into(), fassung: 1, stand: AUSGELEGT.into(), notiz: "NOTIZGEHEIM".into(), stimmen: vec![Stimme { id: "moos".into(), vormerkung: "VORMERKGEHEIM".into(), ..Default::default() }], ..Default::default() },
        Blatt { id: "teich".into(), name: "TEICHGEHEIM".into(), fassung: 1, ..Default::default() },
    ];
    let boegen = [bogen(X, A), bogen(Y, B)].into_iter().map(|b| (b.id.to_string(), b)).collect();
    (k, boegen)
}

fn stand<'a>(k: &'a Kampagne, blatt: usize, f: &str) -> &'a str {
    k.blaetter[blatt].stimmen.iter().find(|s| s.id == f).map_or("-", |s| s.stand.as_str())
}

/// Alles, was dieser Spieler von der Kampagne bekommt.
fn paket(k: &Kampagne, b: &BTreeMap<String, Bogen>, konto: &str) -> String {
    serde_json::to_string(&kampagnensicht(k, konto, b, &crate::regelwerk::tests::garten(), &|_| true)).unwrap()
}

#[test]
fn verdeckt_erfaehrt_der_andere_gar_nichts() {
    let (mut k, mut b) = rat();
    let vorher = paket(&k, &b, B);
    let mut a = abgabe("zaun", BEDINGUNG, 5);
    a.text = "Nur mit Tor. WUNSCHGEHEIM".into();
    b.get_mut(X).unwrap().abgaben = vec![a];
    uebernimm(&mut k, &b, 100);
    assert_eq!(stand(&k, 0, "rosen"), BEDINGUNG);
    assert_eq!(paket(&k, &b, B), vorher, "nicht einmal, dass jemand abgegeben hat");
    for wort in ["NOTIZGEHEIM", "VORMERKGEHEIM", "TEICHGEHEIM", "moos"] {
        assert!(!paket(&k, &b, A).contains(wort) && !vorher.contains(wort), "{wort}");
    }
    assert!(paket(&k, &b, A).contains("WUNSCHGEHEIM"), "die eigene sieht er");

    k.blaetter[0].stand = AUFGEDECKT.into();
    let offen = paket(&k, &b, B);
    assert!(offen.contains("WUNSCHGEHEIM"));
    for wort in ["NOTIZGEHEIM", "VORMERKGEHEIM", "moos"] {
        assert!(!offen.contains(wort), "{wort}: eine verborgene Fraktion fehlt auch im Ergebnis");
    }
}

#[test]
fn die_zuletzt_angekommene_entscheidung_gilt() {
    let (mut k, mut b) = rat();
    let gib = |b: &mut BTreeMap<String, Bogen>, s: &str, am| b.get_mut(X).unwrap().abgaben = vec![abgabe("zaun", s, am)];
    gib(&mut b, UNTERSCHRIEBEN, 50);
    uebernimm(&mut k, &b, 100);
    let einmal = k.clone();
    uebernimm(&mut k, &b, 200);
    assert_eq!(k, einmal, "ein zweiter Lauf ändert nichts");
    // Die Spielleitung trägt selbst etwas ein: Die alte Abgabe holt es nicht zurück.
    k.blaetter[0].stimmen.iter_mut().find(|s| s.id == "rosen").unwrap().stand = ABGELEHNT.into();
    uebernimm(&mut k, &b, 300);
    assert_eq!(stand(&k, 0, "rosen"), ABGELEHNT);
    // Eine neue Abgabe zählt, auch wenn die Uhr des Spielers weit nachgeht.
    gib(&mut b, UNTERSCHRIEBEN, 51);
    uebernimm(&mut k, &b, 400);
    assert_eq!(stand(&k, 0, "rosen"), UNTERSCHRIEBEN);
    // Zurücknehmen geht verdeckt, streichen erst offen. Offen verschwindet
    // eine Unterschrift nie spurlos, und Streichen setzt eine voraus.
    let schritte = [
        (AUSGELEGT, GESTRICHEN, UNTERSCHRIEBEN),
        (AUSGELEGT, "", ""),
        (AUFGEDECKT, GESTRICHEN, ""),
        (AUFGEDECKT, UNTERSCHRIEBEN, UNTERSCHRIEBEN),
        (AUFGEDECKT, ABGELEHNT, UNTERSCHRIEBEN),
        (AUFGEDECKT, "", UNTERSCHRIEBEN),
        (AUFGEDECKT, GESTRICHEN, GESTRICHEN),
        (AUFGEDECKT, ABGELEHNT, GESTRICHEN),
    ];
    for (i, (lage, will, wird)) in schritte.into_iter().enumerate() {
        k.blaetter[0].stand = lage.into();
        gib(&mut b, will, 60 + i as i64);
        uebernimm(&mut k, &b, 500);
        assert_eq!(stand(&k, 0, "rosen"), wird, "{i}: {lage}, {will}");
        // Angekommen ist es in jedem Fall. Beim Spieler steht nichts mehr „unterwegs“.
        assert_eq!(sicht(&k, "rosen", X, &|_| true)[0].mein.as_ref().unwrap().gezaehlt, 60 + i as i64);
    }
}

/// Trägt die Spielleitung etwas ein, zählt eine Abgabe, die danach ankommt,
/// auch wenn die Uhr des Spielers nachgeht oder er vorher offline entschied.
#[test]
fn keine_uhr_entscheidet_zwischen_spielleitung_und_spieler() {
    let (mut k, mut b) = rat();
    k.blaetter[0].stimmen.push(Stimme { id: "rosen".into(), stand: ABGELEHNT.into(), am: 1_000_000, ..Default::default() });
    b.get_mut(X).unwrap().abgaben = vec![abgabe("zaun", UNTERSCHRIEBEN, 5)];
    uebernimm(&mut k, &b, 2_000_000);
    assert_eq!(stand(&k, 0, "rosen"), UNTERSCHRIEBEN);
}

/// Wer auf einen anderen Platz wechselt, nimmt seine Entscheidung nicht mit,
/// und wer einen frei gewordenen nimmt, liest die alte nicht.
#[test]
fn ein_platzwechsel_verraet_und_vererbt_nichts() {
    let (mut k, mut b) = rat();
    let mut a = abgabe("zaun", BEDINGUNG, 5);
    a.text = "WUNSCHGEHEIM".into();
    b.get_mut(X).unwrap().abgaben = vec![a];
    uebernimm(&mut k, &b, 10);
    (k.plaetze[0].bogen, k.plaetze[1].bogen) = (Y.into(), X.into());
    uebernimm(&mut k, &b, 20);
    assert_eq!((stand(&k, 0, "rosen"), stand(&k, 0, "kohl")), (BEDINGUNG, "-"));
    assert!(!paket(&k, &b, B).contains("WUNSCHGEHEIM"));
    let mein = sicht(&k, "rosen", Y, &|_| true)[0].mein.clone().unwrap();
    assert_eq!(mein, Stimmsicht { fraktion: "rosen".into(), name: "Beet rosen".into(), fremd: true, ..Default::default() });
    // Er entscheidet selbst, und das gilt.
    b.get_mut(Y).unwrap().abgaben = vec![abgabe("zaun", ABGELEHNT, 1)];
    uebernimm(&mut k, &b, 30);
    assert_eq!(stand(&k, 0, "rosen"), ABGELEHNT);
}

/// Eine Vormerkung ändert beim Spieler gar nichts, auch nicht an der eigenen
/// Fraktion, und eine verborgene nennt ihren Namen nicht.
#[test]
fn eine_vormerkung_hinterlaesst_keine_spur() {
    let (mut k, b) = rat();
    let vorher = paket(&k, &b, A);
    k.blaetter[0].stimmen.push(Stimme { id: "rosen".into(), vormerkung: "kaum".into(), ..Default::default() });
    assert_eq!(paket(&k, &b, A), vorher);
    k.plaetze[0].fraktion = "moos".into();
    assert!(!paket(&k, &b, A).contains("Beet moos"));
}

#[test]
fn nur_wer_dort_sitzt_stimmt_und_nur_fuer_seine_fraktion() {
    let (mut k, mut b) = rat();
    b.get_mut(Y).unwrap().abgaben = vec![
        fuer("kohl", "zaun", UNTERSCHRIEBEN, 1),
        // Für eine fremde Fraktion zählt nichts, auch wenn sein Gerät es behauptet.
        fuer("rosen", "zaun", ABGELEHNT, 9),
        fuer("kohl", "teich", UNTERSCHRIEBEN, 1),
        fuer("kohl", "gibtesnicht", UNTERSCHRIEBEN, 1),
        Abgabe { kampagne: "andere0000001".into(), ..fuer("kohl", "zaun", ABGELEHNT, 9) },
    ];
    uebernimm(&mut k, &b, 10);
    assert_eq!((stand(&k, 0, "kohl"), stand(&k, 0, "rosen"), stand(&k, 1, "kohl")), (UNTERSCHRIEBEN, "-", "-"));
    // Eine Fraktion, die nicht mitstimmt, und ein Bogen ohne Platz.
    k.fraktionen[0].stimmt = false;
    b.get_mut(X).unwrap().abgaben = vec![abgabe("zaun", ABGELEHNT, 1)];
    uebernimm(&mut k, &b, 20);
    assert_eq!(stand(&k, 0, "rosen"), "-");
    k.fraktionen[0].stimmt = true;
    k.plaetze[0].bogen.clear();
    uebernimm(&mut k, &b, 30);
    assert_eq!(stand(&k, 0, "rosen"), "-");
    // Unbekanntes und eine Bedingung ohne Text fallen weg.
    k.plaetze[0].bogen = X.into();
    for (falsch, am) in [("quatsch", 5), (BEDINGUNG, 6)] {
        b.get_mut(X).unwrap().abgaben = vec![abgabe("zaun", falsch, am)];
        uebernimm(&mut k, &b, 40);
        assert_eq!(stand(&k, 0, "rosen"), "", "{falsch}");
    }
}

#[test]
fn wer_den_platz_uebernimmt_stimmt_weiter() {
    let (mut k, mut b) = rat();
    b.get_mut(X).unwrap().abgaben = vec![abgabe("zaun", UNTERSCHRIEBEN, 5)];
    uebernimm(&mut k, &b, 10);
    k.plaetze[0].bogen = Y.into();
    k.plaetze[1].bogen.clear();
    b.get_mut(Y).unwrap().abgaben = vec![abgabe("zaun", ABGELEHNT, 20)];
    uebernimm(&mut k, &b, 30);
    assert_eq!(stand(&k, 0, "rosen"), ABGELEHNT);
}

#[test]
fn ein_neuer_wortlaut_macht_alte_stimmen_kenntlich() {
    let (mut k, mut b) = rat();
    b.get_mut(X).unwrap().abgaben = vec![Abgabe { fassung: 99, ..abgabe("zaun", UNTERSCHRIEBEN, 5) }];
    uebernimm(&mut k, &b, 10);
    assert_eq!(k.blaetter[0].stimmen.iter().find(|s| s.id == "rosen").unwrap().fassung, 1, "keine erfundene Fassung");
    let z = &mut k.blaetter[0];
    z.fassungen.push(Fassung { id: "f1".into(), nummer: 1, text: z.text.clone(), am: 11, ..Default::default() });
    (z.text, z.fassung) = ("Der Zaun wird rot.".into(), 2);
    let s = sicht(&k, "rosen", X, &|_| true);
    assert_eq!(s[0].frueher, ["Der Zaun bleibt."]);
    let mein = s[0].mein.as_ref().unwrap();
    assert!(mein.alt && mein.stand == UNTERSCHRIEBEN && mein.gezaehlt == 5);
}

#[test]
fn vorlagen_kommen_erst_ab_ihrem_tag_und_nur_zur_spielleitung() {
    let (mut k, mut b) = rat();
    assert!(!antraege_offen(&k));
    k.antraege = true;
    assert!(antraege_offen(&k));
    k.start.tage = ["t1", "t2"].map(|id| Tag { id: id.into(), ..Default::default() }).into();
    k.antraege_ab = "t2".into();
    for (heute, offen) in [("", false), ("t1", false), ("t2", true)] {
        k.start.heute = heute.into();
        assert_eq!(antraege_offen(&k), offen, "{heute}");
    }
    b.get_mut(X).unwrap().antraege = vec![Antrag { id: "v1".into(), kampagne: K.into(), name: "Hecke".into(), text: "HECKENGEHEIM".into(), am: 4, ..Default::default() }];
    let v = vorlagen(&k, &b);
    assert_eq!((v.len(), v[0].fraktion.as_str()), (1, "rosen"));
    assert!(!paket(&k, &b, B).contains("HECKENGEHEIM"));
    k.antworten = vec![Antwort { id: "v1".into(), stand: "zurueck".into(), text: "ANTWORTGEHEIM".into(), am: 4, ..Default::default() }];
    assert!(vorlagen(&k, &b).is_empty());
    assert!(paket(&k, &b, A).contains("ANTWORTGEHEIM"));
    assert!(!paket(&k, &b, B).contains("ANTWORTGEHEIM"));
    // Hat er sie inzwischen geändert, geht das nicht verloren.
    b.get_mut(X).unwrap().antraege[0].am = 5;
    assert_eq!(vorlagen(&k, &b).len(), 1);
    // Ein verändertes Gerät schickt beliebig viele beliebig lange.
    let viele = (0..500).map(|i| Antrag { id: format!("w{i}"), kampagne: K.into(), name: "N".repeat(5000), am: 9, ..Default::default() }).collect();
    b.get_mut(X).unwrap().antraege = viele;
    let v = vorlagen(&k, &b);
    assert!(v.len() == HOECHSTENS_ANTRAEGE && v[0].name.len() == LAENGSTER_NAME);
}

#[test]
fn ohne_platz_gibt_es_keine_blaetter() {
    let (mut k, b) = rat();
    k.plaetze[1].bogen.clear();
    k.eingeladen = vec![crate::kampagne::Nennung { id: B.into(), ..Default::default() }];
    assert!(!paket(&k, &b, B).contains("Der Zaun bleibt."));
}

#[test]
fn die_uhr_des_spielers_laeuft_nie_rueckwaerts() {
    assert_eq!((naechstes(100, 50), naechstes(100, 100), naechstes(10, 100)), (100, 101, 101));
}
