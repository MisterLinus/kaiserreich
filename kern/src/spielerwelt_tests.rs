//! Friedhöfe, feste Fassungen und Profile. Alles erfunden.

use super::*;
use crate::bogen::{Aufstieg, Profilangabe, Seite, Wahl};
use crate::regelwerk::tests::garten;

const A: &str = "konto00000001";
const B: &str = "konto00000002";
const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "geraetsl1" };

struct Welt {
    _tmp: tempfile::TempDir,
    daten: Datenordner,
}

impl Welt {
    fn neu() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        Self { _tmp: tmp, daten }
    }
    fn ordner(&self) -> Weltordner {
        Weltordner::neu(&self.daten).unwrap()
    }
    fn boegen(&self) -> Bogenordner {
        Bogenordner::neu(&self.daten).unwrap()
    }
    fn lege(&self, b: Bogen) -> Bogen {
        self.boegen().speichere(None, &b, S).unwrap()
    }
    fn alle(&self) -> Vec<Bogen> {
        self.boegen().alle().into_iter().filter_map(|g| g.ergebnis.ok()).collect()
    }
    fn sicht(&self, konto: &str, sieht: &dyn Fn(&str) -> bool) -> Weltsicht {
        weltsicht(&self.ordner().lies().unwrap(), &konten(), &self.alle(), &garten(), &Blick { konto, sieht, todestag: &aus_artikel, figur: &|_| None })
    }
    fn faellt(&self, b: &Bogen, tag: &str) -> Bogen {
        self.ordner().setze_stand(&garten(), &b.id, GEFALLEN, &Abschied { todestag: tag.into(), ..Default::default() }, &alles, S).unwrap()
    }
    fn aendere(&self, id: &Kennung, tu: impl FnOnce(&mut Bogen)) -> Bogen {
        let da = self.boegen().lies(id).unwrap();
        let mut neu = da.clone();
        tu(&mut neu);
        self.boegen().speichere(Some(&da), &neu, S).unwrap()
    }
}

fn alles(_: &str) -> bool {
    true
}
fn aus_artikel(a: &str) -> String {
    if a == "welt/GEHEIMARTIKEL" { "GEHEIMDATUM".into() } else { format!("Tag aus {a}") }
}
fn konten() -> Vec<(String, String)> {
    vec![(A.into(), "Tinka".into()), (B.into(), "Anton".into())]
}
fn figur(name: &str, wem: &str, artikel: &str) -> Bogen {
    let mut b = Bogen { besitzer: wem.into(), wahl: vec![Wahl { id: "w1".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }], ..Bogen::neu(name) };
    if !artikel.is_empty() {
        b.seiten = vec![Seite { id: "s-artikel".into(), art: "artikel".into(), ziel: artikel.into(), felder: [("Eigener Artikel".to_string(), "ja".to_string())].into(), ..Default::default() }];
    }
    b
}
fn seine<'a>(w: &'a Weltsicht, konto: &str) -> &'a Spielersicht {
    w.spieler.iter().find(|s| s.konto == konto).unwrap()
}
fn alben() -> Vec<Profilangabe> {
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    vec![p("bild", "welt/rose"), p("hintergrund", "welt/GEHEIMBILD"), p("zitat", "Erst gießen."), p("pin1", "welt/rose"), p("pin2", "welt/GEHEIMPIN"), p("notiz", "Hallo"), p("besonders1", "liebling")]
}

#[test]
fn wer_faellt_bekommt_ein_grab_und_eine_feste_fassung_und_kommt_zurueck() {
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, "welt/alva"));
    let c = w.lege(figur("Bero", A, ""));
    let vorher = b.clone();
    let tot = w.faellt(&b, "im Honigmond");
    assert_eq!(tot.zustand, GEFALLEN);
    let s = w.sicht(A, &alles);
    let ich = seine(&s, A);
    assert_eq!((ich.graeber.len(), ich.graeber[0].name.as_str(), ich.graeber[0].todestag.as_str(), ich.graeber[0].artikel.as_str(), ich.graeber[0].nr), (1, "Alva", "im Honigmond", "welt/alva", 1));
    assert_eq!(ich.lebende.iter().map(|l| l.person.name.as_str()).collect::<Vec<_>>(), ["Bero"]);
    assert_eq!(w.ordner().feste(&b.id).len(), 1, "genau eine feste Fassung");
    // Im Ruhestand: kein Stein, auf der Tafel mit Zusatz, mit fester Fassung.
    w.ordner().setze_stand(&garten(), &c.id, RUHESTAND, &Abschied::default(), &alles, S).unwrap();
    let s = w.sicht(A, &alles);
    assert_eq!((seine(&s, A).graeber.len(), seine(&s, A).lebende[0].ruhestand, w.ordner().feste(&c.id).len()), (1, true, 1));
    // Zurückgeholt ist alles wieder da, die feste Fassung bleibt liegen.
    let da = w.ordner().setze_stand(&garten(), &b.id, "", &Abschied::default(), &alles, S).unwrap();
    assert_eq!(Bogen { buch: Default::default(), ..da }, Bogen { buch: Default::default(), ..vorher });
    assert!(seine(&w.sicht(A, &alles), A).graeber.is_empty());
    assert_eq!(w.ordner().feste(&b.id).len(), 1);
    assert!(w.ordner().setze_stand(&garten(), &b.id, "verzaubert", &Abschied::default(), &alles, S).is_err());
}

#[test]
fn eine_feste_fassung_rechnet_nie_neu() {
    let w = Welt::neu();
    let mut b = figur("Alva", A, "");
    b.aufstiege = (1..=3).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
    let b = w.lege(b);
    let alt = serde_json::to_value(crate::rechner::rechne(&garten(), &b)).unwrap();
    w.faellt(&b, "");
    let kopf = w.ordner().feste(&b.id).remove(0);
    assert_eq!(kopf.level, 3);
    let vorher = std::fs::read(w.daten.wurzel.join(ARCHIV).join(b.id.als_str()).join(format!("{}.json", kopf.id))).unwrap();
    // Die Regeln ändern sich gründlich.
    let mut r = garten();
    r.eintraege.iter_mut().filter(|e| e.liste == "volk").for_each(|e| (e.name, e.wirkungen) = ("Umbenannt".into(), vec![]));
    assert_ne!(serde_json::to_value(crate::rechner::rechne(&r, &b)).unwrap(), alt, "sonst prüfte der Test nichts");
    let f = w.ordner().lies_fest(&b.id, &kopf.id).unwrap();
    assert_eq!(f.leitung.rechnung, alt);
    assert!(f.leitung.regeln.iter().any(|e| e.id == "v1" && e.name != "Umbenannt"));
    assert_eq!(std::fs::read(w.daten.wurzel.join(ARCHIV).join(b.id.als_str()).join(format!("{}.json", kopf.id))).unwrap(), vorher);
}

#[test]
fn ein_stein_behaelt_seinen_platz() {
    let w = Welt::neu();
    let boegen: Vec<Bogen> = (1..=12).map(|i| w.lege(figur(&format!("Figur {i}"), A, ""))).collect();
    for b in &boegen[..11] {
        w.faellt(b, "");
    }
    let plaetze = |w: &Welt| seine(&w.sicht(A, &alles), A).graeber.iter().map(|g| (g.name.clone(), g.nr)).collect::<BTreeMap<_, _>>();
    let vorher = plaetze(&w);
    assert_eq!((vorher["Figur 1"], vorher["Figur 11"]), (1, 11), "der elfte steht auf der zweiten Seite");
    w.ordner().setze_stand(&garten(), &boegen[3].id, "", &Abschied::default(), &alles, S).unwrap();
    w.faellt(&boegen[11], "");
    let nachher = plaetze(&w);
    assert_eq!(nachher["Figur 12"], 4, "der frei gewordene Platz");
    for (n, p) in vorher.iter().filter(|(n, _)| *n != "Figur 4") {
        assert_eq!(nachher[n], *p, "{n}");
    }
}

/// Sucht in allem, was ein Mitspieler bekommt, nach Verborgenem.
#[test]
fn ein_mitspieler_erfaehrt_nichts_verborgenes() {
    let w = Welt::neu();
    let mut b = figur("Alva", A, "welt/GEHEIMARTIKEL");
    b.seiten.push(Seite { id: "s2".into(), titel: "GEHEIMSEITE".into(), text: "x".into(), verdeckt: true, ..Default::default() });
    b.seiten.push(Seite { id: "s3".into(), art: "artikel".into(), titel: "Verweis".into(), ziel: "welt/GEHEIMZIEL".into(), ..Default::default() });
    let b = w.lege(b);
    let c = w.lege(figur("Bero", A, "welt/GEHEIMLEBEND"));
    let offen = w.lege(figur("Cora", A, "welt/rose"));
    w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil: alben(), ..Bogen::neu("") });
    let welt = w.ordner().lies().unwrap();
    let v = |id: &str| Verweis { id: id.into(), ..Default::default() };
    let mut neu = welt.clone();
    neu.freigaben = ["welt/rose", "welt/GEHEIMBILD"].map(|a| Freigabe { id: freigabe_fuer_artikel(a), art: PROFILBILD.into(), artikel: a.into(), fuer: vec![v(A)], ..Default::default() }).into();
    neu.akten = vec![
        Akte { spieler: "frueher000001".into(), stand: GEFALLEN.into(), name: "GEHEIMOHNEKONTO".into(), nr: 1, ..Default::default() },
        Akte { spieler: A.into(), stand: LEBT.into(), name: "Dora".into(), volk: "Igel".into(), notiz: "GEHEIMNOTIZ".into(), ..Default::default() },
        Akte { spieler: A.into(), stand: OFFEN.into(), name: "GEHEIMOFFEN".into(), ..Default::default() },
    ];
    w.ordner().speichere(&welt, &neu, S).unwrap();
    w.faellt(&b, "");
    let nur_rose = |a: &str| a == "welt/rose";
    let holen = |konto: &str, sieht: &dyn Fn(&str) -> bool| {
        let (s, d) = w.ordner().sicht_mit_dateien(&Blick { konto, sieht, todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap();
        let text = serde_json::to_string(&s).unwrap() + &d.values().map(|x| String::from_utf8_lossy(x).into_owned()).collect::<String>();
        (s, text)
    };
    let (s, text) = holen(B, &nur_rose);
    assert!(!text.contains("GEHEIM"), "{}", &text[text.find("GEHEIM").unwrap_or(0).saturating_sub(120)..][..200.min(text.len())]);
    let er = seine(&s, A);
    // Ohne Blume verrät das Grab weder Bogen noch Fassung, und der Stein ist wie einer ohne Artikel.
    assert_eq!((er.graeber[0].bogen.as_str(), er.graeber[0].fassung.as_str(), er.graeber[0].datei.as_str(), er.graeber[0].blume, er.graeber[0].artikel.as_str()), ("", "", "", false, ""));
    assert_eq!(er.lebende.iter().map(|l| (l.person.name.as_str(), l.artikel.as_str())).collect::<Vec<_>>(), [("Bero", ""), ("Cora", "welt/rose"), ("Dora", "")]);
    assert_eq!((er.profil.bild.as_str(), er.profil.hintergrund.as_str(), er.profil.angepinnt.len(), er.bilderliste.len()), ("welt/rose", "", 1, 0));
    // Mit Blume kommt die feste Fassung an, aber ohne das Verborgene.
    w.aendere(&b.id, |x| x.blume = true);
    let (s, text) = holen(B, &nur_rose);
    assert!(seine(&s, A).graeber[0].blume && seine(&s, A).graeber[0].datei.starts_with("fest-"));
    assert!(text.contains("Alva") && !text.contains("GEHEIM"));
    // Der Besitzer sieht seinen Bogen auch ohne Blume, Verdecktes nie.
    w.aendere(&b.id, |x| x.blume = false);
    let (s, text) = holen(A, &nur_rose);
    assert!(!seine(&s, A).graeber[0].datei.is_empty() && !text.contains("GEHEIMSEITE") && !text.contains("GEHEIMARTIKEL") && !text.contains("GEHEIMZIEL"));
    assert_eq!(seine(&s, A).bilderliste, ["welt/rose"], "nur was er selbst sieht");
    // Die Spielleitung sieht alles, auch das Ungeklärte bleibt in ihrer Datei.
    let s = w.sicht("", &alles);
    assert_eq!(seine(&s, A).profil.hintergrund, "welt/GEHEIMBILD");
    let _ = (c, offen);
}

#[test]
fn das_profil_nimmt_nur_erlaubtes() {
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, "welt/rose"));
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    let fremd = w.lege(figur("Fremde", B, ""));
    let profil = vec![
        p("bild", "welt/nichtinderliste"),
        p("aktuell", fremd.id.als_str()),
        p("besonders1", "liebling"),
        p("besonderer1", b.id.als_str()),
        p("besonders2", "erfunden"),
        p("besonderer2", b.id.als_str()),
        p("besonders3", "erster_tod"),
        p("besonderer3", fremd.id.als_str()),
        p("bloecke", "zitat,-notiz"),
    ];
    let id = w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil, ..Bogen::neu("") }).id;
    let s = w.sicht(B, &alles);
    let er = &seine(&s, A).profil;
    assert!(er.bild.is_empty(), "nur aus der Liste der Spielleitung");
    assert!(er.aktuell.is_none(), "kein fremder Charakter");
    assert_eq!(er.besondere.iter().map(|b| (b.art.as_str(), b.person.name.as_str())).collect::<Vec<_>>(), [("liebling", "Alva")]);
    assert_eq!(er.bloecke, ["zitat", "-notiz"]);
    w.aendere(&id, |x| x.profil.iter_mut().find(|p| p.id == "aktuell").unwrap().wert = b.id.to_string());
    assert_eq!(seine(&w.sicht(B, &alles), A).profil.aktuell.as_ref().unwrap().person.name, "Alva");
    assert_eq!(seine(&w.sicht(B, &alles), A).lebende.len(), 1, "das Profil selbst ist kein Charakter");
}

/// 0.6.18: Ausgeblendete Blöcke reisen gar nicht erst zu den Mitspielern.
#[test]
fn ausgeblendete_bloecke_bleiben_beim_besitzer() {
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, "welt/rose"));
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    let profil = vec![p("notiz", "NUR FUER MICH"), p("pin1", "welt/rose"), p("besonders1", "liebling"), p("besonderer1", b.id.als_str()), p("bloecke", "-notiz,-angepinnt,besondere")];
    let id = w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil, ..Bogen::neu("") }).id;
    let bei = |wer: &str| seine(&w.sicht(wer, &alles), A).profil.clone();
    assert_eq!((bei(A).notiz.as_str(), bei(A).angepinnt.len()), ("NUR FUER MICH", 1), "er selbst behält alles");
    assert!(bei(B).notiz.is_empty() && bei(B).angepinnt.is_empty());
    assert_eq!(bei(B).besondere.len(), 1);
    w.aendere(&id, |x| x.profil.iter_mut().find(|p| p.id == "bloecke").unwrap().wert = "notiz".into());
    assert_eq!(bei(B).notiz, "NUR FUER MICH");
}

/// Banner und Hintergründe (0.6.15): Benutzen kann er nur, was für ihn oder
/// für alle frei ist, und nur er erfährt, was er alles zur Wahl hat.
#[test]
fn banner_nur_mit_freigabe_und_ohne_verrat() {
    let w = Welt::neu();
    let bild = |n: u8| w.ordner().lege_bild(&[0xFF, 0xD8, 0xFF, n]).unwrap();
    let f = |id: &str, art: &str, bild: String, fuer: &[&str]| Freigabe { id: id.into(), art: art.into(), name: format!("NAME {id}"), bild, fuer: fuer.iter().map(|k| Verweis { id: (*k).into(), ..Default::default() }).collect(), ..Default::default() };
    let leer = w.ordner().lies().unwrap();
    let freigaben = vec![f("wald", BANNER, bild(1), &[A]), Freigabe { alle: true, ..f("hafen", HINTERGRUND, bild(2), &[]) }, f("GEHEIM", BANNER, bild(3), &[B])];
    let mit = w.ordner().speichere_akten(&leer, &Spielerwelt { freigaben, ..leer.clone() }, S).unwrap();
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    let id = w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil: vec![p("hintergrund", "wald"), p("seitenbild", "hafen")], ..Bogen::neu("") }).id;
    let reise = |konto: &str| w.ordner().sicht_mit_dateien(&Blick { konto, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap();
    let (bei_a, dateien) = reise(A);
    let eigener = seine(&bei_a, A);
    assert_eq!(eigener.auswahl.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["wald", "hafen"]);
    assert_eq!(dateien[&eigener.profil.banner], [0xFF, 0xD8, 0xFF, 1]);
    assert_eq!(dateien[&eigener.profil.seitenbild], [0xFF, 0xD8, 0xFF, 2]);
    // Der andere sieht das Banner, aber weder den Namen noch die Auswahl.
    let (bei_b, dateien_b) = reise(B);
    assert_eq!(dateien_b[&seine(&bei_b, A).profil.banner], [0xFF, 0xD8, 0xFF, 1]);
    assert!(seine(&bei_b, A).auswahl.is_empty());
    assert!(!serde_json::to_string(&bei_b).unwrap().contains("NAME wald") && !serde_json::to_string(&bei_a).unwrap().contains("GEHEIM"));
    // Beim Spieler rechnet die App mit dem, was ankam, und kommt aufs Gleiche.
    let mut hier = bei_a.clone();
    mit_eigenem(&mut hier, A, &w.alle(), &alles);
    assert_eq!(seine(&hier, A).profil, eigener.profil);
    // Ein selbst eingetragenes fremdes Banner bleibt leer, ebenso ein entzogenes.
    w.aendere(&id, |b| b.profil[0].wert = "GEHEIM".into());
    assert!(seine(&reise(B).0, A).profil.banner.is_empty());
    w.aendere(&id, |b| b.profil[0].wert = "wald".into());
    let mut ohne = mit.clone();
    ohne.freigaben[0].fuer.clear();
    w.ordner().speichere_akten(&mit, &ohne, S).unwrap();
    let (danach, dateien) = reise(B);
    assert!(seine(&danach, A).profil.banner.is_empty() && !dateien.values().any(|d| d[3] == 1));
    assert!(!seine(&danach, A).profil.seitenbild.is_empty());
}

/// Ein eigenes Profilbild (0.6.16) sehen alle am Profil, wählen kann es nur,
/// wer es freigegeben bekam. Ohne Bild oder mit zweien wird nichts gespeichert.
#[test]
fn eigenes_profilbild_nur_mit_freigabe() {
    let w = Welt::neu();
    let leer = w.ordner().lies().unwrap();
    let bild = w.ordner().lege_bild(&[0xFF, 0xD8, 0xFF, 7]).unwrap();
    let f = Freigabe { id: "ritter".into(), art: PROFILBILD.into(), name: "NAME ritter".into(), bild, fuer: vec![Verweis { id: A.into(), ..Default::default() }], ..Default::default() };
    for falsch in [Freigabe { bild: String::new(), ..f.clone() }, Freigabe { artikel: "welt/rose".into(), ..f.clone() }] {
        assert!(w.ordner().speichere_akten(&leer, &Spielerwelt { freigaben: vec![falsch], ..leer.clone() }, S).is_err());
    }
    let mit = w.ordner().speichere_akten(&leer, &Spielerwelt { freigaben: vec![f], ..leer.clone() }, S).unwrap();
    let profil = |konto: &str| Bogen { art: PROFIL.into(), besitzer: konto.into(), profil: vec![Profilangabe { id: "bild".into(), wert: "ritter".into(), ..Default::default() }], ..Bogen::neu("") };
    w.lege(profil(A));
    w.lege(profil(B));
    let reise = |konto: &str| w.ordner().sicht_mit_dateien(&Blick { konto, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap();
    let (bei_b, dateien) = reise(B);
    assert_eq!(dateien[&seine(&bei_b, A).profil.bilddatei], [0xFF, 0xD8, 0xFF, 7]);
    // Wer es ohne Freigabe einträgt, bekommt es nicht, und niemand liest den Namen.
    assert!(seine(&bei_b, B).profil.bilddatei.is_empty() && seine(&bei_b, B).auswahl.is_empty());
    assert!(!serde_json::to_string(&bei_b).unwrap().contains("NAME ritter"));
    let bei_a = reise(A).0;
    assert_eq!(seine(&bei_a, A).auswahl.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["ritter"]);
    assert!(seine(&bei_a, A).bilderliste.is_empty());
    let mut ohne = mit.clone();
    ohne.freigaben.clear();
    w.ordner().speichere_akten(&mit, &ohne, S).unwrap();
    assert!(seine(&reise(B).0, A).profil.bilddatei.is_empty());
}

/// Bilder eigener Charaktere (0.6.20) von Tafel und Friedhof sind ohne Freigabe
/// wählbar, fremde nie. Verschwindet eines, bleibt das Profil ohne Bild.
#[test]
fn eigene_charaktere_als_profilbild() {
    let w = Welt::neu();
    let lebt = w.lege(figur("Alva", A, ""));
    let fremd = w.lege(figur("Bodo", B, ""));
    for (b, nr) in [(&lebt, 1), (&fremd, 2)] {
        let bild = w.boegen().lege_bild(&b.id, &[0xFF, 0xD8, 0xFF, nr]).unwrap();
        w.aendere(&b.id, |b| b.bild = bild);
    }
    let leer = w.ordner().lies().unwrap();
    let grab = Akte { id: "grab00000001".into(), spieler: A.into(), stand: GEFALLEN.into(), name: "Curt".into(), bild: w.ordner().lege_bild(&[0xFF, 0xD8, 0xFF, 3]).unwrap(), nr: 1, ..Default::default() };
    let mit = w.ordner().speichere_akten(&leer, &Spielerwelt { akten: vec![grab], ..leer.clone() }, S).unwrap();
    let profil = w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil: vec![Profilangabe { id: "bild".into(), wert: "eigen-grab00000001".into(), ..Default::default() }], ..Bogen::neu("") }).id;
    let reise = |konto: &str| w.ordner().sicht_mit_dateien(&Blick { konto, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap();
    let (bei_a, dateien) = reise(A);
    let ich = seine(&bei_a, A);
    assert_eq!(ich.auswahl.iter().map(|x| (x.name.as_str(), dateien[&x.bild][3])).collect::<Vec<_>>(), [("Alva", 1), ("Curt", 3)]);
    assert_eq!(dateien[&ich.profil.bilddatei][3], 3);
    // Andere sehen das gewählte Bild, aber weder die Auswahl noch, woher es kommt.
    let (bei_b, dateien) = reise(B);
    assert_eq!(dateien[&seine(&bei_b, A).profil.bilddatei][3], 3);
    assert!(seine(&bei_b, A).auswahl.is_empty());
    assert!(!serde_json::to_string(&bei_b).unwrap().contains("bildwer") && !serde_json::to_string(&bei_a).unwrap().contains("\"wer\""));
    // Auch das eines Lebenden, sofort nach der Wahl. Ein fremdes geht nicht.
    w.aendere(&profil, |b| b.profil[0].wert = format!("eigen-{}", lebt.id));
    let mut hier = bei_a.clone();
    mit_eigenem(&mut hier, A, &w.alle(), &alles);
    let (danach, dateien) = reise(A);
    assert_eq!(dateien[&seine(&danach, A).profil.bilddatei][3], 1);
    assert_eq!(seine(&hier, A).profil.bilddatei, seine(&danach, A).profil.bilddatei);
    w.aendere(&profil, |b| b.profil[0].wert = format!("eigen-{}", fremd.id));
    assert!(seine(&reise(B).0, A).profil.bilddatei.is_empty());
    // Verschwindet das Grab, steht dort wieder nichts, ohne Fehler.
    w.aendere(&profil, |b| b.profil[0].wert = "eigen-grab00000001".into());
    w.ordner().speichere_akten(&mit, &Spielerwelt { akten: vec![], ..mit.clone() }, S).unwrap();
    let (ohne, _) = reise(A);
    assert!(seine(&ohne, A).profil.bilddatei.is_empty() && seine(&ohne, A).auswahl.len() == 1);
}

/// Sehr viele Freigaben nehmen weder Gräbern noch eigenen Porträts den Platz,
/// und das gewählte Banner bleibt auch jenseits der Grenze wählbar.
#[test]
fn viele_freigaben_verdraengen_nichts_eigenes() {
    let w = Welt::neu();
    let leer = w.ordner().lies().unwrap();
    let freigaben = (0..HOECHSTENS_DATEIEN).map(|i| Freigabe { id: format!("f{i}"), art: BANNER.into(), alle: true, bild: w.ordner().lege_bild(&[0xFF, 0xD8, 0xFF, 1, i as u8]).unwrap(), ..Default::default() }).collect();
    w.ordner().speichere_akten(&leer, &Spielerwelt { freigaben, ..leer.clone() }, S).unwrap();
    let letztes = format!("f{}", HOECHSTENS_DATEIEN - 1);
    w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil: vec![Profilangabe { id: "hintergrund".into(), wert: letztes.clone(), ..Default::default() }], ..Bogen::neu("") });
    let b = w.lege(figur("Alva", A, ""));
    let bild = w.boegen().lege_bild(&b.id, &[0xFF, 0xD8, 0xFF, 7]).unwrap();
    w.aendere(&b.id, |b| b.bild = bild);
    let (s, d) = w.ordner().sicht_mit_dateien(&Blick { konto: A, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap();
    let ich = seine(&s, A);
    assert_eq!(d[&ich.lebende[0].person.bild], [0xFF, 0xD8, 0xFF, 7]);
    assert_eq!(ich.auswahl.iter().filter(|x| x.art == BANNER).count(), HOECHSTENS_AUSWAHL + 1);
    assert!(ich.auswahl.iter().any(|x| x.name == "Alva"), "das eigene Bild bleibt trotzdem wählbar");
    assert!(ich.auswahl.iter().any(|x| x.id == letztes && x.bild == ich.profil.banner));
}

/// Die Listen aus 0.6.14 werden zu Freigaben, auf zwei Geräten zu denselben,
/// und stehen für den Rückweg weiter in der Datei.
#[test]
fn alte_bilderlisten_werden_zu_freigaben_und_bleiben_lesbar() {
    let alt = r#"{ "formatversion": 1, "id": "spielerwelt01", "spieler": [
        { "id": "konto00000001", "bilder": [{ "id": "welt/rose" }, { "id": "welt/turm" }] },
        { "id": "konto00000002", "bilder": [{ "id": "welt/rose" }] }, { "id": "frueher", "name": "Wendel" }] }"#;
    let pfad = std::path::Path::new("x");
    let neu = Spielerwelt::aus_bytes(alt.as_bytes(), pfad).unwrap();
    let wer = |w: &Spielerwelt, konto: &str| w.freigaben.iter().filter(|f| f.gilt(konto)).map(|f| f.artikel.clone()).collect::<Vec<_>>();
    assert_eq!((neu.freigaben.len(), wer(&neu, "konto00000001"), wer(&neu, "konto00000002")), (2, vec!["welt/rose".into(), "welt/turm".into()], vec!["welt/rose".to_string()]));
    assert_eq!(neu.spieler.len(), 1);
    // 0.6.14 kennt nur `spieler`.
    let datei: Value = serde_json::from_str(&neu.text()).unwrap();
    let altes = |i: usize| datei["spieler"].as_array().unwrap().iter().find(|s| s["id"] == format!("konto0000000{i}")).unwrap()["bilder"].as_array().unwrap().len();
    assert_eq!((altes(1), altes(2)), (2, 1));
    // Wieder gelesen ist es dasselbe, und Entzogenes kehrt nicht aus der alten Liste zurück.
    assert_eq!(Spielerwelt::aus_bytes(neu.text().as_bytes(), pfad).unwrap(), neu);
    let mut weniger = neu.clone();
    weniger.freigaben.retain(|f| f.artikel != "welt/turm");
    assert_eq!(Spielerwelt::aus_bytes(weniger.text().as_bytes(), pfad).unwrap(), weniger);
    // Auch die letzte: Ein Gerät mit 0.6.14 schreibt die alte Liste womöglich wieder hinein.
    let w = Welt::neu();
    w.ordner().speichere(&w.ordner().lies().unwrap(), &neu, S).unwrap();
    let da = w.ordner().lies().unwrap();
    let leer = w.ordner().speichere(&da, &Spielerwelt { freigaben: vec![], ..da.clone() }, S).unwrap();
    let mut datei: Value = serde_json::from_str(&leer.text()).unwrap();
    datei["spieler"] = serde_json::json!([{ "id": "konto00000001", "bilder": [{ "id": "welt/rose" }] }]);
    assert!(Spielerwelt::aus_bytes(datei.to_string().as_bytes(), pfad).unwrap().freigaben.is_empty());
    assert_eq!(vereine(&neu, &Spielerwelt::aus_bytes(alt.as_bytes(), pfad).unwrap()).unwrap(), neu);
}

#[test]
fn zwei_geraete_der_spielleitung_vereinen_ihre_akten() {
    let w = Welt::neu();
    let leer = w.ordner().lies().unwrap();
    let akte = |id: &str| Akte { id: id.into(), spieler: A.into(), stand: LEBT.into(), name: id.into(), ..Default::default() };
    let eins = w.ordner().speichere(&leer, &Spielerwelt { akten: vec![akte("a1")], ..leer.clone() }, S).unwrap();
    // Das zweite Gerät kannte die erste Akte noch nicht.
    w.ordner().speichere(&leer, &Spielerwelt { akten: vec![akte("a2")], ..leer.clone() }, Schreiber { geraet: "geraetsl2", ..S }).unwrap();
    let ids: BTreeSet<String> = w.ordner().lies().unwrap().akten.iter().map(|a| a.id.clone()).collect();
    assert_eq!(ids, ["a1".to_string(), "a2".into()].into());
    assert_eq!(eins.akten.len(), 1);
    assert!(ist_spielerwelt("spielerwelt/spielerwelt.json") && crate::geraete::gehoert_dazu("charakterarchiv/x/y.json"));
}

/// Ein Datum am Grab geht vor, sonst gilt das aus dem Artikel, und nur für
/// den, der ihn sehen darf.
#[test]
fn das_todesdatum_kommt_vom_grab_oder_aus_dem_artikel() {
    let w = Welt::neu();
    let (a, b, c) = (w.lege(figur("Alva", A, "welt/rose")), w.lege(figur("Bero", A, "welt/rose")), w.lege(figur("Cora", A, "")));
    w.faellt(&a, "1240");
    w.faellt(&b, "");
    w.faellt(&c, "");
    let tage = |sieht: &dyn Fn(&str) -> bool| seine(&w.sicht(B, sieht), A).graeber.iter().map(|g| g.todestag.clone()).collect::<Vec<_>>();
    assert_eq!(tage(&alles), ["1240", "Tag aus welt/rose", ""]);
    assert_eq!(tage(&|_| false), ["1240", "", ""]);
}

/// Von Hand angelegte Akten: Den Platz vergibt nur die App.
#[test]
fn akten_ohne_bogen_bekommen_feste_plaetze() {
    let w = Welt::neu();
    let o = w.ordner();
    let leer = o.lies().unwrap();
    let akte = |name: &str, stand: &str| Akte { spieler: A.into(), stand: stand.into(), name: name.into(), nr: 77, ..Default::default() };
    let eins = o.speichere_akten(&leer, &Spielerwelt { akten: vec![akte("Alva", GEFALLEN), akte("Bero", LEBT), akte("Cora", GEFALLEN)], ..leer.clone() }, S).unwrap();
    let nr = |w: &Spielerwelt| w.akten.iter().map(|a| (a.name.clone(), a.nr)).collect::<BTreeMap<_, _>>();
    assert_eq!(nr(&eins), [("Alva".to_string(), 1), ("Bero".into(), 0), ("Cora".into(), 2)].into());
    let mut zwei = eins.clone();
    zwei.akten.iter_mut().for_each(|a| (a.nr, a.stand) = (9, GEFALLEN.into()));
    let zwei = o.speichere_akten(&eins, &zwei, S).unwrap();
    assert_eq!(nr(&zwei), [("Alva".to_string(), 1), ("Bero".into(), 3), ("Cora".into(), 2)].into(), "wer schon liegt, rückt nicht");
    assert!(o.speichere_akten(&leer, &Spielerwelt { akten: vec![akte("x", "erfunden")], ..leer.clone() }, S).is_err());
    let blumen = seine(&w.sicht(A, &alles), A).graeber.iter().filter(|g| g.blume || !g.fassung.is_empty()).count();
    assert_eq!(blumen, 0, "ohne Bogen nie eine Blume");
}

/// Von einem Tod erfahren nur Mitspieler derselben Kampagne, und nur, wenn
/// die Spielleitung es will.
#[test]
fn ein_nachruf_geht_nur_an_mitspieler_und_nur_mit_haken() {
    let w = Welt::neu();
    // Einen Platz hat, wen die Kampagne nennt. Die Bitte am Bogen genügt nicht.
    let mit = |name: &str, wem: &str, kampagne: &str| {
        use crate::kampagne::{Kampagne, Platz};
        let b = w.lege(Bogen { kampagnen: vec![format!("{kampagne}/p1")], ..figur(name, wem, "") });
        let ordner = Kampagnenordner::neu(&w.daten).unwrap();
        let da = ordner.lies(&Kennung::parse(kampagne).unwrap()).ok();
        let mut neu = da.clone().unwrap_or_else(|| Kampagne { id: Kennung::parse(kampagne).unwrap(), ..Kampagne::neu(kampagne) });
        neu.plaetze.push(Platz { id: format!("p{}", neu.plaetze.len()), bogen: b.id.to_string(), ..Default::default() });
        ordner.speichere(da.as_ref(), &neu, S).unwrap();
        b
    };
    let (laut, still) = (mit("Alva", A, "honigfest"), mit("Bero", A, "honigfest"));
    let faellt = |b: &Bogen, melden: bool| w.ordner().setze_stand(&garten(), &b.id, GEFALLEN, &Abschied { melden, ..Default::default() }, &alles, S).unwrap();
    faellt(&laut, true);
    faellt(&still, false);
    let namen = |konto: &str| w.sicht(konto, &alles).nachrufe.iter().map(|n| n.name.clone()).collect::<Vec<_>>();
    assert!(namen(B).is_empty(), "er spielt dort nicht mit");
    mit("Cora", B, "hochbeet");
    assert!(namen(B).is_empty(), "eine andere Kampagne");
    mit("Dora", B, "honigfest");
    assert_eq!(namen(B), ["Alva"]);
    assert!(namen(A).is_empty(), "der Besitzer weiß es schon");
}

/// Frühere Spieler ohne Konto sieht die Spielleitung, sonst niemand.
#[test]
fn ohne_konto_sieht_ihn_nur_die_spielleitung() {
    let w = Welt::neu();
    let da = w.ordner().lies().unwrap();
    let mut neu = da.clone();
    neu.spieler.push(Spielerangabe { id: "frueher1".into(), name: "Wendel".into(), ..Default::default() });
    neu.akten.push(Akte { id: "g1".into(), spieler: "frueher1".into(), stand: GEFALLEN.into(), name: "Mooshut".into(), ..Default::default() });
    w.ordner().speichere_akten(&da, &neu, S).unwrap();
    let stand = w.ordner().lies().unwrap();
    let leitung = sicht_der_leitung(&stand, &konten(), &w.alle(), &garten(), &Blick { konto: "", sieht: &alles, todestag: &aus_artikel, figur: &|_| None });
    let wendel = leitung.spieler.last().unwrap();
    assert!(wendel.ohne_konto && wendel.graeber[0].name == "Mooshut");
    assert_eq!(leitung.spieler.iter().filter(|s| s.ohne_konto).count(), 1);
    for konto in [A, B] {
        let text = serde_json::to_string(&w.sicht(konto, &alles)).unwrap();
        assert!(!text.contains("Wendel") && !text.contains("Mooshut") && !text.contains("frueher1"));
    }
}

/// Jedes Grab hat eine eigene Kennung, und sie verrät den Bogen nicht.
#[test]
fn jedes_grab_hat_eine_eigene_kennung() {
    let w = Welt::neu();
    let (a, b) = (w.lege(figur("Alva", A, "")), w.lege(figur("Bero", A, "")));
    w.faellt(&a, "");
    w.faellt(&b, "");
    let ids: Vec<String> = w.sicht(B, &alles).spieler.iter().find(|s| s.konto == A).unwrap().graeber.iter().map(|g| g.id.clone()).collect();
    assert_eq!(ids.len(), 2);
    assert!(ids[0] != ids[1] && ids.iter().all(|i| !i.is_empty() && *i != a.id.to_string() && *i != b.id.to_string()));
}

/// Ein eingefrorener Bogen hält die Werkzeuge fest, die als Baustein an ihm
/// standen: für den Spieler, was er sah, und für Besucher nichts davon.
#[test]
fn werkzeuge_am_bogen_frieren_mit_ein_und_bleiben_unter_sich() {
    use crate::bogen::{Baustein, Beitrag, Bucheintrag};
    use crate::kampagne::{Kampagne, Platz, Werkzeugzeile};
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, ""));
    let zeile = |id: &str, name: &str, verdeckt| Werkzeugzeile { id: id.into(), name: name.into(), verdeckt, ..Default::default() };
    let werkzeug = |id: &str, art: &str| Werkzeug { id: id.into(), art: art.into(), name: format!("Werkzeug {id}"), sicht: "alle".into(), ..Default::default() };
    let mut k = Kampagne::neu("Honigfest");
    k.plaetze = vec![Platz { id: "p1".into(), bogen: b.id.to_string(), ..Default::default() }];
    k.werkzeuge = vec![
        Werkzeug { zeilen: vec![zeile("z1", "Gießkanne", false), zeile("z2", "GEHEIMDING", true)], ..werkzeug("w1", "faecher") },
        Werkzeug { verdeckt: true, ..werkzeug("GEHEIMTAFEL", "tabelle") },
        Werkzeug { sicht: "zugeordnet".into(), bogen: "fremder000001".into(), ..werkzeug("GEHEIMFREMD", "siegel") },
        werkzeug("nichtgewaehlt", "buch"),
    ];
    k.stand = "laeuft".into();
    let ordner = Kampagnenordner::neu(&w.daten).unwrap();
    let k = ordner.speichere(None, &k, S).unwrap();
    let b = w.aendere(&b.id, |b| {
        b.kampagnen = vec![format!("{}/p1", k.id)];
        b.bausteine = ["w1", "GEHEIMTAFEL", "GEHEIMFREMD"].iter().map(|x| Baustein { id: format!("werkzeug:{}/{x}", k.id), ort: "tab".into(), ..Default::default() }).collect();
        b.bucheintraege = vec![Bucheintrag { id: "e1".into(), buch: format!("{}/w1", k.id), name: "PRIVATEINTRAG".into(), ..Default::default() }];
        b.blattnotizen = vec![crate::bogen::Blattnotiz { id: "n1".into(), blatt: format!("{}/d1", k.id), text: "PRIVATEINTRAG".into(), ..Default::default() }];
        b.blog = vec![Beitrag { id: "bl1".into(), titel: "PRIVATBLOG".into(), ..Default::default() }];
    });
    let f = w.ordner().friere(&garten(), &b, "", &alles, 0).unwrap();
    let ids = |t: &Festteil| t.werkzeuge.iter().map(|x| x.werkzeug.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&f.leitung), ["w1", "GEHEIMTAFEL"]);
    assert_eq!(ids(&f.spieler), ["w1"]);
    let text = |t: &Festteil| serde_json::to_string(&t.werkzeuge).unwrap();
    assert!(text(&f.leitung).contains("GEHEIMDING"));
    assert!(text(&f.spieler).contains("Gießkanne") && !text(&f.spieler).contains("GEHEIM"));
    let eigener = serde_json::to_string(&fuer_besucher(&f.spieler, true, &alles)).unwrap();
    assert!(eigener.contains("Gießkanne") && eigener.contains("PRIVATEINTRAG"));
    let besucher = serde_json::to_string(&fuer_besucher(&f.spieler, false, &alles)).unwrap();
    for nicht in ["Gießkanne", "PRIVATEINTRAG", "PRIVATBLOG"] {
        assert!(!besucher.contains(nicht), "{nicht}");
    }
    // Ohne Platz in der Kampagne gehört auch das Werkzeug nicht mehr dazu.
    let mut leer = k.clone();
    leer.plaetze[0].bogen.clear();
    ordner.speichere(Some(&k), &leer, S).unwrap();
    let f = w.ordner().friere(&garten(), &b, "", &alles, 0).unwrap();
    assert!(f.leitung.werkzeuge.is_empty() && f.spieler.werkzeuge.is_empty());
}

// ---------- Versuche, den Schutz zu brechen (Gegenlesen 0.6.13) ----------

const C: &str = "konto00000003";

fn drei() -> Vec<(String, String)> {
    [konten(), vec![(C.into(), "Wanda".into())]].concat()
}

/// A nennt an seinem Bogen ein Bild, das so heißt wie das am Grab von B.
#[test]
fn angriff_fremdes_grabbild_austauschen() {
    let w = Welt::neu();
    let opfer = w.lege(figur("Bero", B, ""));
    let echt = vec![0xFF, 0xD8, 0xFF, 1];
    let name = w.boegen().lege_bild(&opfer.id, &echt).unwrap();
    let opfer = w.aendere(&opfer.id, |b| b.bild = name.clone());
    w.faellt(&opfer, "");
    let boese = w.lege(Bogen { bild: name.clone(), ..figur("Alva", A, "") });
    w.boegen().schreibe_bild(&boese.id, &name, &[0xFF, 0xD8, 0xFF, 66]).unwrap();
    let (s, d) = w.ordner().sicht_mit_dateien(&Blick { konto: C, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &drei(), &w.alle(), &garten()).unwrap();
    assert_eq!(d[&seine(&s, B).graeber[0].bild], echt, "am Grab von B hängt bei C das Bild von A");
}

/// Eine Akte stand auf „lebt“, der Spieler merkte sich ihre Kennung, dann
/// stellte die Spielleitung sie auf „offen“.
#[test]
fn angriff_offene_akte_ueber_besondere_charaktere() {
    let w = Welt::neu();
    let da = w.ordner().lies().unwrap();
    let akte = Akte { id: "akte1".into(), spieler: A.into(), stand: OFFEN.into(), name: "GEHEIMOFFEN".into(), volk: "GEHEIMVOLK".into(), ..Default::default() };
    w.ordner().speichere_akten(&da, &Spielerwelt { akten: vec![akte], ..da.clone() }, S).unwrap();
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil: vec![p("besonders1", "liebling"), p("besonderer1", "akte1")], ..Bogen::neu("") });
    let text = serde_json::to_string(&w.sicht(B, &alles)).unwrap();
    assert!(!text.contains("GEHEIM"), "{text}");
}

/// B hat keinen Platz, schreibt die Kampagne aber an seinen Bogen.
#[test]
fn angriff_nachruf_ohne_platz() {
    use crate::kampagne::{Kampagne, Platz};
    let w = Welt::neu();
    let a = w.lege(figur("Alva", A, ""));
    let mut k = Kampagne { stand: "laeuft".into(), ..Kampagne::neu("Honigfest") };
    k.plaetze = vec![Platz { id: "p1".into(), bogen: a.id.to_string(), ..Default::default() }];
    let k = Kampagnenordner::neu(&w.daten).unwrap().speichere(None, &k, S).unwrap();
    let a = w.aendere(&a.id, |b| b.kampagnen = vec![format!("{}/p1", k.id)]);
    w.ordner().setze_stand(&garten(), &a.id, GEFALLEN, &Abschied { melden: true, ..Default::default() }, &alles, S).unwrap();
    // Die erste Bitte nennt eine Kampagne, die es nicht gibt: So räumt das Ordnen auch die zweite nicht weg.
    w.lege(Bogen { kampagnen: vec!["gibtesnicht01/x".into(), format!("{}/erfunden", k.id)], ..figur("Bero", B, "") });
    w.daten.ordne_plaetze(&|_, _| true, S).unwrap();
    let (s, _) = w.ordner().sicht_mit_dateien(&Blick { konto: B, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap();
    assert!(s.nachrufe.is_empty(), "{:?}", s.nachrufe);
}

fn honigfest(w: &Welt, bogen: &str) -> crate::kampagne::Kampagne {
    use crate::kampagne::{Kampagne, Platz};
    let e = |id: &str, liste: &str, text: &str| Eintrag { id: id.into(), liste: liste.into(), name: format!("Name {id}"), text: text.into(), ..Default::default() };
    let mut k = Kampagne { stand: "laeuft".into(), level_bis: 5, ..Kampagne::neu("Honigfest") };
    k.plaetze = vec![Platz { id: "p1".into(), bogen: bogen.into(), ..Default::default() }];
    k.regeln = vec![e("stufe-9", "stufe", "GEHEIMSTUFE"), e("honigwert", "wert", "NURKAMPAGNE")];
    Kampagnenordner::neu(&w.daten).unwrap().speichere(None, &k, S).unwrap()
}

/// Die Leveltabelle hinter der Grenze reist auf der Seite der Kampagne nicht.
/// Der Spieler nennt die Zeile an seinem Bogen, dann friert er ein.
#[test]
fn angriff_spaetere_level_ueber_den_festen_bogen() {
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, ""));
    let k = honigfest(&w, b.id.als_str());
    let b = w.aendere(&b.id, |b| {
        b.kampagnen = vec![format!("{}/p1", k.id)];
        b.wahl.push(Wahl { id: "w9".into(), art: "x".into(), vorlage: "stufe-9".into(), ..Default::default() });
    });
    let sichten = Kampagnenordner::neu(&w.daten).unwrap().sichten(A, &garten(), &alles).unwrap();
    assert!(!serde_json::to_string(&sichten).unwrap().contains("GEHEIMSTUFE"), "auf der Seite der Kampagne steht es nicht");
    let f = w.ordner().friere(&garten(), &b, "", &alles, 0).unwrap();
    assert!(!serde_json::to_string(&fuer_besucher(&f.spieler, true, &alles)).unwrap().contains("GEHEIMSTUFE"), "im festen Bogen steht es");
    let hat = |t: &Festteil, was: &str| serde_json::to_string(&t.regeln).unwrap().contains(was);
    assert!(hat(&f.leitung, "GEHEIMSTUFE") && hat(&f.leitung, "NURKAMPAGNE"));
    assert!(hat(&f.spieler, "NURKAMPAGNE"), "was ihm die Kampagne zeigt, friert mit ein");
}

/// Ohne Platz bekommt niemand die eigenen Regeln einer Kampagne. Rechnet die
/// App wie in `bogenbefehle::regeln_fuer`, genügt die Bitte am Bogen.
#[test]
fn angriff_regeln_einer_kampagne_ohne_platz() {
    let w = Welt::neu();
    let k = honigfest(&w, "");
    let b = w.lege(Bogen { kampagnen: vec!["gibtesnicht01/x".into(), format!("{}/erfunden", k.id)], ..figur("Alva", A, "") });
    w.daten.ordne_plaetze(&|_, _| true, S).unwrap();
    let b = w.boegen().lies(&b.id).unwrap();
    let sichten = Kampagnenordner::neu(&w.daten).unwrap().sichten(A, &garten(), &alles).unwrap();
    assert!(!serde_json::to_string(&sichten).unwrap().contains("NURKAMPAGNE"));
    let f = w.ordner().friere(&garten(), &b, "", &alles, 0).unwrap();
    assert!(!serde_json::to_string(&f).unwrap().contains("NURKAMPAGNE"));
}

/// Ein Besucher ohne Platz bekommt mit der Blume nichts aus der Kampagne.
#[test]
fn angriff_besucher_bekommt_kampagneninhalte() {
    use crate::bogen::{Baustein, Kampagnenwert};
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, ""));
    let k = honigfest(&w, b.id.als_str());
    let b = w.aendere(&b.id, |b| {
        b.kampagnen = vec![format!("{}/p1", k.id)];
        b.bausteine = vec![Baustein { id: format!("werkzeug:{}/w1", k.id), ..Default::default() }];
        b.kampagnenwerte = vec![Kampagnenwert { id: "kw".into(), kampagne: k.id.to_string(), text: "WERTDERKAMPAGNE".into(), ..Default::default() }];
    });
    let f = w.ordner().friere(&garten(), &b, "", &alles, 0).unwrap();
    let text = serde_json::to_string(&fuer_besucher(&f.spieler, false, &alles)).unwrap();
    let da: Vec<&str> = [k.id.als_str(), "NURKAMPAGNE", "WERTDERKAMPAGNE", "werkzeug:"].into_iter().filter(|x| text.contains(x)).collect();
    assert!(da.is_empty(), "beim Besucher steht {da:?}");
    assert!(text.contains("Name honigwert"), "der Name bleibt, sonst fehlte am Bogen eine Zeile");
}

/// Zauber, die nur der Besitzer bekommen hat, zeigen Besuchern den Namen, mehr
/// nicht (E-403). Zauber aus der offenen Liste bleiben, wie sie sind.
#[test]
fn angriff_zauber_nur_fuer_den_besitzer() {
    use crate::bogen::{Begleiter, Begrenzung, Faehigkeit, Freigabe, Kosten};
    let w = Welt::neu();
    let regel = |id: &str, name: &str, text: &str, oeffentlich| Eintrag {
        id: id.into(),
        liste: "zauber".into(),
        name: name.into(),
        text: text.into(),
        oeffentlich,
        felder: [("Schaden".to_string(), format!("FELD{id}"))].into(),
        ..Default::default()
    };
    let mut r = garten();
    r.eintraege.push(regel("z-offen", "Gießregen", "Es regnet leise.", true));
    r.eintraege.push(regel("z-geheim", "Dornenkleid", "NURFUERALVA", false));
    let von = |id: &str, vorlage: &str| Faehigkeit { id: id.into(), art: "zauber".into(), vorlage: vorlage.into(), ..Default::default() };
    let eigener = |id: &str, name: &str| Faehigkeit {
        name: name.into(),
        text: "SELBSTGESCHRIEBEN".into(),
        element: "EIGENELEMENT".into(),
        aktionsarten: vec!["haupt".into()],
        begrenzungen: vec![Begrenzung { je: "kampf".into(), anzahl: 3, ..Default::default() }],
        kosten: vec![Kosten { vorrat: "leben".into(), menge: crate::bruch::Bruch::neu(77, 1).unwrap(), ..Default::default() }],
        felder: [("Dauer".to_string(), "EIGENFELD".to_string())].into(),
        ..von(id, "")
    };
    let b = w.lege(Bogen {
        faehigkeiten: vec![von("f1", "z-offen"), von("f2", "z-geheim"), eigener("f3", "Laubsturm"), Faehigkeit { art: "eigen".into(), text: "KEINZAUBER".into(), name: "Pfeifen".into(), ..von("f4", "") }],
        begleiter: vec![Begleiter { id: "t1".into(), name: "Igel".into(), faehigkeiten: vec![eigener("f5", "Stachelwind")], ..Default::default() }],
        freigaben: vec![Freigabe { id: "z-geheim".into(), ..Default::default() }],
        verbraucht: vec![crate::bogen::Verbrauch { id: "f3@kampf".into(), faehigkeit: "f3".into(), anzahl: 2, je: "kampf".into(), ..Default::default() }],
        ..figur("Alva", A, "")
    });
    let f = w.ordner().friere(&r, &b, "", &alles, 0).unwrap();
    let geheim = ["NURFUERALVA", "FELDz-geheim", "SELBSTGESCHRIEBEN", "EIGENELEMENT", "EIGENFELD", "77", "f3@"];
    let seiner = serde_json::to_string(&fuer_besucher(&f.spieler, true, &alles)).unwrap();
    for x in geheim {
        assert!(seiner.contains(x), "{x} fehlt dem Besitzer");
    }
    let fremder = serde_json::to_string(&fuer_besucher(&f.spieler, false, &alles)).unwrap();
    for x in geheim {
        assert!(!fremder.contains(x), "{x} steht beim Besucher");
    }
    for x in ["Dornenkleid", "Laubsturm", "Stachelwind", "Gießregen", "Es regnet leise.", "FELDz-offen", "KEINZAUBER"] {
        assert!(fremder.contains(x), "{x} fehlt dem Besucher");
    }
}

/// A füllt mit eigenen Bildern alle Plätze. Das Grab von B verliert bei C
/// die Blume.
#[test]
fn angriff_viele_bilder_verdraengen_fremde_graeber() {
    let w = Welt::neu();
    let opfer = w.lege(Bogen { blume: true, ..figur("Bero", B, "") });
    w.faellt(&opfer, "");
    let blume = |w: &Welt| {
        let (s, _) = w.ordner().sicht_mit_dateien(&Blick { konto: C, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &drei(), &w.alle(), &garten()).unwrap();
        seine(&s, B).graeber[0].blume
    };
    assert!(blume(&w));
    for i in 0..HOECHSTENS_DATEIEN {
        let b = w.lege(figur(&format!("Figur {i}"), A, ""));
        let bild = w.boegen().lege_bild(&b.id, &[0xFF, 0xD8, 0xFF, i as u8]).unwrap();
        w.aendere(&b.id, |b| b.bild = bild);
    }
    assert!(blume(&w), "das Grab von B ist bei C nicht mehr zu öffnen");
}

/// Ein Begleiter verweist auf einen Artikel, den der Besucher nicht sieht.
#[test]
fn angriff_artikel_des_begleiters() {
    let w = Welt::neu();
    let mut b = figur("Alva", A, "");
    b.begleiter = vec![crate::bogen::Begleiter { id: "t1".into(), name: "Igel".into(), ziel: "welt/GEHEIMTIER".into(), ..Default::default() }];
    let b = w.lege(b);
    let f = w.ordner().friere(&garten(), &b, "", &alles, 0).unwrap();
    assert!(!serde_json::to_string(&fuer_besucher(&f.spieler, false, &|_| false)).unwrap().contains("GEHEIMTIER"));
}

/// Wie oben, aber erst nachdem die Spielleitung die Plätze geordnet hat.
#[test]
fn angriff_bitte_ueberlebt_das_ordnen() {
    let w = Welt::neu();
    let k = honigfest(&w, "");
    let k = { let o = Kampagnenordner::neu(&w.daten).unwrap(); let mut n = k.clone(); n.plaetze[0].konto = B.into(); o.speichere(Some(&k), &n, S).unwrap() };
    for wunsch in ["p1", "erfunden"] {
        let b = w.lege(Bogen { kampagnen: vec![format!("{}/{wunsch}", k.id)], ..figur("Alva", A, "") });
        w.daten.ordne_plaetze(&|_, _| true, S).unwrap();
        assert!(w.boegen().lies(&b.id).unwrap().kampagnen.is_empty(), "die Bitte um „{wunsch}“ bleibt am Bogen stehen");
    }
}
/// Zwei Bitten zugleich: Zählt nur die erste, bleibt die zweite unbemerkt stehen?
#[test]
fn angriff_zweite_bitte_ueberlebt_das_ordnen() {
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, ""));
    let k = honigfest(&w, b.id.als_str());
    let b = w.aendere(&b.id, |b| b.kampagnen = vec![format!("{}/p1", k.id), "fremdekampagne/x".into()]);
    w.daten.ordne_plaetze(&|_, _| true, S).unwrap();
    assert_eq!(w.boegen().lies(&b.id).unwrap().kampagnen.len(), 1, "{:?}", w.boegen().lies(&b.id).unwrap().kampagnen);
}

/// Ein besonderes Grab (0.6.17): Vor der Freigabe erfährt kein Spieler davon,
/// auch der Besitzer nicht, und danach nichts über Artikel, die er nicht sieht.
#[test]
fn ein_besonderes_grab_zeigt_sich_erst_nach_der_freigabe() {
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, "welt/rose"));
    w.faellt(&b, "3. Mai");
    let bild = |n: u8| w.ordner().lege_bild(&[0xFF, 0xD8, 0xFF, n]).unwrap();
    let da = w.ordner().lies().unwrap();
    let mut neu = da.clone();
    let ding = |id: &str, artikel: &str| Ding { id: id.into(), name: format!("DING {id}"), text: "Sie goss ihn täglich.".into(), artikel: artikel.into(), ..Default::default() };
    neu.akten[0].besonders = true;
    neu.akten[0].gedenken = Gedenken { stein: bild(7), szene: bild(8), mitte: 480, zitate: vec![Zitat { id: "z1".into(), text: "ZITAT Erst gießen.".into(), quelle: "Alva".into(), ..Default::default() }], dinge: vec![ding("d1", "welt/rose"), ding("d2", "welt/GEHEIM")], ..Default::default() };
    let zu = w.ordner().speichere_akten(&da, &neu, S).unwrap();
    let reise = |konto: &str| w.ordner().sicht_mit_dateien(&Blick { konto, sieht: &|a| a == "welt/rose", todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap();
    for konto in [A, B] {
        let (s, dateien) = reise(konto);
        let text = serde_json::to_string(&s).unwrap();
        assert!(!text.contains("DING") && !text.contains("ZITAT") && !text.contains("gedenken") && !seine(&s, A).graeber[0].besonders, "{konto}");
        assert!(!dateien.values().any(|d| d.len() == 4), "{konto}");
    }
    let leitung = w.sicht("", &alles);
    assert_eq!(seine(&leitung, A).graeber[0].gedenken.as_ref().unwrap().dinge.len(), 2, "die Spielleitung sieht es schon");
    let mut offen = zu.clone();
    offen.akten[0].gedenken.frei = true;
    let offen = w.ordner().speichere_akten(&zu, &offen, S).unwrap();
    for konto in [A, B] {
        let (s, dateien) = reise(konto);
        let g = seine(&s, A).graeber[0].gedenken.clone().unwrap();
        assert_eq!((dateien[&g.stein][3], dateien[&g.szene][3], g.mitte), (7, 8, 480));
        assert_eq!(g.dinge.iter().map(|d| d.artikel.as_str()).collect::<Vec<_>>(), ["welt/rose", ""]);
        assert!(!serde_json::to_string(&s).unwrap().contains("GEHEIM"));
    }
    // Nicht mehr besonders: beim Spieler ist es weg, die Mühe bleibt gespeichert.
    let mut aus = offen.clone();
    aus.akten[0].besonders = false;
    let aus = w.ordner().speichere_akten(&offen, &aus, S).unwrap();
    assert!(seine(&reise(B).0, A).graeber[0].gedenken.is_none() && aus.akten[0].gedenken.dinge.len() == 2);
    // Ein Bild, das keines der App ist, nimmt sie nicht an.
    let mut fremd = aus.clone();
    fremd.akten[0].gedenken.szene = "../kaiserreich.toml".into();
    assert!(w.ordner().speichere_akten(&aus, &fremd, S).is_err());
}

/// 0.6.19, nach dem Gegenlesen: Ein vergebenes Volk zeigt Besuchern am Grab nur den Namen.
#[test]
fn angriff_vergebenes_volk_am_grab() {
    let w = Welt::neu();
    let mut r = garten();
    r.eintraege.push(Eintrag { id: "volk-x".into(), liste: "volk".into(), name: "Schattenvolk".into(), text: "NURFUERALVA".into(), nicht_waehlbar: true, felder: [("Herkunft".to_string(), "GEHEIMORT".to_string())].into(), schutz: serde_json::from_str(r#"[{ "art": "immunitaet", "name": "GEHEIMSCHUTZ" }]"#).unwrap(), bedingt: serde_json::from_str(r#"[{ "bei": "immer", "wirkungen": [{ "ziel": "wahl:kampfkunst", "art": "plus", "wert": 1, "nur": ["k1"] }] }, { "bei": "kampf", "wirkungen": [{ "ziel": "kampf:bonusschaden", "art": "plus", "wert": 4711 }] }]"#).unwrap(),
        wirkungen: serde_json::from_str(r#"[{ "ziel": "merkmal:GEHEIMMERKMAL", "art": "hat" }, { "ziel": "g1", "art": "plus", "wert": 2 }]"#).unwrap(), ..Default::default() });
    let b = w.lege(figur("Alva", A, ""));
    let b = w.aendere(&b.id, |b| {
        b.wahl = vec![crate::bogen::Wahl { id: "volk-volk-x".into(), art: "volk".into(), vorlage: "volk-x".into(), von_hand: true, ..Default::default() }];
        b.freigaben = vec![crate::bogen::Freigabe { id: "volk-x".into(), ..Default::default() }];
    });
    let f = w.ordner().friere(&r, &b, "", &alles, 0).unwrap();
    let text = |eigener| serde_json::to_string(&fuer_besucher(&f.spieler, eigener, &alles)).unwrap();
    assert!(text(true).contains("NURFUERALVA") && text(true).contains("GEHEIMORT"));
    assert!(text(false).contains("Schattenvolk"));
    assert!(text(true).contains("GEHEIMMERKMAL") && !text(false).contains("GEHEIMMERKMAL"), "LECK");
    let herkunft = |eigener| fuer_besucher(&f.spieler, eigener, &alles).rechnung["werte"].as_array().unwrap().iter().find(|w| w["id"] == "g1").map(|w| (w["zahl"].clone(), w["teile"].to_string())).unwrap();
    assert!(herkunft(true).1.contains("Schattenvolk"));
    assert_eq!(herkunft(false), (herkunft(true).0, "[]".into()), "nur die Zahl");
    assert!(text(true).contains("GEHEIMSCHUTZ") && text(true).contains("4711"));
    assert!(!text(false).contains("GEHEIMSCHUTZ") && !text(false).contains("4711"), "LECK");
    assert_eq!(f.spieler.rechnung["fremde"], serde_json::json!([]), "Kampfkünste, die er nie hatte");
    assert!(!text(false).contains("NURFUERALVA") && !text(false).contains("GEHEIMORT"), "LECK");
}

/// K3 (0.6.22): Einen Spieltermin sehen die Spielleitung und wer dazugehört.
/// Zu allen anderen reist davon nichts.
#[test]
fn ein_spieltermin_geht_nur_an_seine_spieler() {
    let w = Welt::neu();
    let o = w.ordner();
    let leer = o.lies().unwrap();
    let termin = |id: &str, wem: &[&str]| Spieltermin {
        id: id.into(),
        datum: "2027-03-28".into(),
        zeit: "19:00".into(),
        text: format!("GEHEIM {id}"),
        kampagne: "honigfest".into(),
        fuer: wem.iter().map(|k| Verweis { id: k.to_string(), name: "GEHEIMNAME".into(), ..Default::default() }).collect(),
        ..Default::default()
    };
    let neu = Spielerwelt { termine: vec![termin("t1", &[A]), termin("t2", &[A, B]), termin("t3", &[])], ..leer.clone() };
    let da = o.speichere_akten(&leer, &neu, S).unwrap();
    assert_eq!(da.termine, neu.termine);
    let reist = |konto: &str| {
        let mut r = Regelwerk::leer("test");
        lege_bei(&mut r, &w.sicht(konto, &alles));
        (beigelegt(&r).termine.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), r.text())
    };
    assert_eq!(reist("").0, ["t1", "t2", "t3"], "die Spielleitung sieht alle");
    let (ihre, text) = reist(A);
    assert_eq!(ihre, ["t1", "t2"]);
    assert!(!text.contains("GEHEIM t3") && !text.contains("GEHEIMNAME"));
    let (ihre, text) = reist(B);
    assert_eq!(ihre, ["t2"]);
    assert!(!text.contains("GEHEIM t1") && !text.contains("GEHEIM t3"));
    assert_eq!(w.sicht(B, &alles).termine[0].zeit, "19:00", "die deutsche Uhrzeit reist unverändert");
    // Ohne Termine sieht alles aus wie vorher.
    let ohne = o.speichere_akten(&da, &Spielerwelt { termine: vec![], ..da.clone() }, S).unwrap();
    assert!(!ohne.text().contains("\"termine\"") && !reist(A).1.contains("termine"));
    for (datum, zeit, gilt) in [("", "", true), ("2028-02-29", "00:00", true), ("2027-02-29", "19:00", false), ("4.1.2027", "19:00", false), ("2027-01-04", "24:00", false), ("2027-01-04", "7:00", false), ("2027-01-04", "19 Uhr", false)] {
        let falsch = Spieltermin { datum: datum.into(), zeit: zeit.into(), ..termin("t9", &[A]) };
        assert_eq!(o.speichere_akten(&ohne, &Spielerwelt { termine: vec![falsch], ..ohne.clone() }, S).is_ok(), gilt, "{datum} {zeit}");
        if gilt {
            o.speichere(&o.lies().unwrap(), &ohne, S).unwrap();
        }
    }
}

/// M8, M9 (0.6.27): Von einer Serie reisen fertige Abende, und nur zu denen,
/// die dazugehören. Ausgefallene stehen dort, wo eine ältere App nicht liest.
#[test]
fn eine_serie_reist_als_fertige_abende() {
    use crate::spielserie::{Abend, Spielserie};
    let w = Welt::neu();
    let o = w.ordner();
    let leer = o.lies().unwrap();
    let heute = jiff::tz::TimeZone::UTC.to_datetime(jiff::Timestamp::now()).date();
    let tag = |n: i64| heute.saturating_add(jiff::ToSpan::days(n * 7)).to_string();
    let wem = |k: &[&str]| k.iter().map(|k| Verweis { id: k.to_string(), name: "GEHEIMNAME".into(), ..Default::default() }).collect::<Vec<_>>();
    let serie = Spielserie {
        id: "s1".into(),
        beginn: tag(0),
        takt: 1,
        zeit: "19:00".into(),
        text: "GEHEIM Runde".into(),
        fuer: wem(&[A]),
        abende: vec![Abend { id: tag(1), aus: true, ..Default::default() }, Abend { id: tag(2), eigen: true, datum: tag(2), zeit: "18:00".into(), text: "Mit Gast".into(), fuer: wem(&[A, B]), ..Default::default() }],
        ..Default::default()
    };
    let neu = Spielerwelt { serien: vec![serie.clone()], ..leer.clone() };
    let da = o.speichere_akten(&leer, &neu, S).unwrap();
    assert_eq!(da.serien, neu.serien, "gespeichert ist die Regel, nicht jeder Abend");
    let reist = |konto: &str| {
        let mut r = Regelwerk::leer("test");
        lege_bei(&mut r, &w.sicht(konto, &alles));
        (beigelegt(&r), r.text())
    };
    let (ihre, text) = reist(A);
    assert!(ihre.termine.len() > 20 && ihre.termine.iter().all(|t| t.datum != tag(1)), "M9");
    assert_eq!(ihre.ausgefallen.iter().map(|t| t.datum.clone()).collect::<Vec<_>>(), [tag(1)]);
    assert!(!text.contains("GEHEIMNAME") && !text.contains("\"serien\""));
    let (ihre, text) = reist(B);
    assert_eq!(ihre.termine.iter().map(|t| (t.datum.clone(), t.zeit.as_str())).collect::<Vec<_>>(), [(tag(2), "18:00")], "nur sein einer Abend");
    assert!(ihre.ausgefallen.is_empty() && !text.contains("GEHEIM"), "LECK");
    let falsch = Spielserie { takt: 0, ..serie };
    assert!(o.speichere_akten(&da, &Spielerwelt { serien: vec![falsch], ..da.clone() }, S).is_err());
}

/// 0.6.27: Eine eigene Kategorie braucht einen Namen, der ins Profil passt.
#[test]
fn eine_eigene_kategorie_hat_einen_namen() {
    let w = Welt::neu();
    let b = w.lege(figur("Alva", A, "welt/rose"));
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    let profil = vec![
        p("besonders1", "eigen"),
        p("besonderer1", b.id.als_str()),
        p("besondername1", "Größter Verräter aller Zeiten."),
        p("besonders2", "eigen"),
        p("besonderer2", b.id.als_str()),
        p("besonders3", "liebling"),
        p("besonderer3", b.id.als_str()),
        p("besondername3", "Übrig geblieben"),
    ];
    let id = w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil, ..Bogen::neu("") }).id;
    let seins = || seine(&w.sicht(B, &alles), A).profil.besondere.iter().map(|b| (b.art.clone(), b.titel.clone())).collect::<Vec<_>>();
    assert_eq!(seins(), [("eigen".into(), "Größter Verräter aller Zeiten.".into()), ("liebling".into(), String::new())], "dreißig Zeichen passen, ohne Namen fehlt der Platz");
    w.aendere(&id, |x| x.profil.iter_mut().find(|p| p.id == "besondername1").unwrap().wert = "x".repeat(31));
    assert_eq!(seins().len(), 1);
}

/// E3, E6, E7 (0.6.27): Vom Profil der Spielleitung reist nur, was sie ausgesucht hat.
#[test]
fn das_profil_der_spielleitung_nennt_nur_ausgesuchtes() {
    let w = Welt::neu();
    let o = w.ordner();
    let da = w.lege(figur("Alva", SPIELLEITUNG, "welt/GEHEIMARTIKEL"));
    w.lege(figur("GEHEIMFIGUR", SPIELLEITUNG, "welt/geheim"));
    let fremd = w.lege(figur("Fremde", B, ""));
    let leer = o.lies().unwrap();
    let sieht = |a: &str| !a.contains("GEHEIM");
    assert!(w.sicht(A, &sieht).leitung.is_none(), "E5: nichts eingerichtet, nichts zu sehen");
    let bild = o.lege_bild(&[0xFF, 0xD8, 0xFF, 1]).unwrap();
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    let neu = Spielerwelt {
        freigaben: vec![Freigabe { id: "f1".into(), art: BANNER.into(), name: "GEHEIMNAME".into(), bild: bild.clone(), ..Default::default() }],
        leitung: vec![p("hintergrund", "f1"), p("zitat", "Würfelt."), p("besonders1", "liebling"), p("besonderer1", da.id.als_str()), p("besonders2", "liebling"), p("besonderer2", fremd.id.als_str()), p("besonders3", "liebling"), p("besonderer3", "welt/gibtesnicht"), p("pin1", "welt/GEHEIMPIN"), p("aktuell", da.id.als_str())],
        ..leer.clone()
    };
    o.speichere_akten(&leer, &neu, S).unwrap();
    let mut r = Regelwerk::leer("test");
    let sicht = w.sicht(A, &sieht);
    lege_bei(&mut r, &sicht);
    let text = r.text();
    assert!(!text.contains("GEHEIM"), "LECK: {text}");
    let sl = sicht.leitung.as_ref().unwrap();
    assert!(!sl.profil.banner.is_empty() && sl.auswahl.is_empty() && sl.typ.is_none() && sl.lebende.is_empty() && !sl.mein);
    assert_eq!(sl.profil.besondere.iter().map(|b| (b.person.name.as_str(), b.person.level)).collect::<Vec<_>>(), [("Alva", 0), ("Fremde", 0)], "nur Name und Bild, und keinen Artikel, den es nicht gibt");
    assert!(sl.profil.aktuell.is_none());
    assert!(sicht.spieler.iter().all(|s| s.konto != SPIELLEITUNG), "sie ist kein Spieler");
    let eigene = w.sicht("", &alles).leitung.unwrap();
    assert!(eigene.mein && eigene.auswahl.len() == 1);
}

/// 0.6.29: Auf ihrem Profil zeigt die Spielleitung jeden Charakter, auch aus
/// einem geheimen Artikel. Zu den Spielern gehen nur Name und Bild.
#[test]
fn die_spielleitung_zeigt_jeden_charakter_ohne_mehr_zu_verraten() {
    let w = Welt::neu();
    let o = w.ordner();
    let fremd = w.lege(Bogen { besitzer: B.into(), ..figur("Bogenname", B, "welt/GEHEIM2") });
    let leer = o.lies().unwrap();
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    let leitung = vec![p("besonders1", "liebling"), p("besonderer1", "welt/GEHEIM1"), p("besonders2", "liebling"), p("besonderer2", fremd.id.als_str()), p("besonders3", "liebling"), p("besonderer3", "welt/ohnebild")];
    o.speichere_akten(&leer, &Spielerwelt { leitung, ..leer.clone() }, S).unwrap();
    let wiki = |a: &str| match a {
        "welt/GEHEIM1" => Some(("Die Uralte".to_string(), vec![0xFF, 0xD8, 0xFF, 7])),
        "welt/GEHEIM2" => Some(("Wikiname".to_string(), vec![0xFF, 0xD8, 0xFF, 8])),
        "welt/ohnebild" => Some(("Karg".to_string(), vec![])),
        _ => None,
    };
    let sieht = |a: &str| !a.contains("GEHEIM");
    let (sicht, dateien) = o.sicht_mit_dateien(&Blick { konto: A, sieht: &sieht, todestag: &aus_artikel, figur: &wiki }, &konten(), &w.alle(), &garten()).unwrap();
    let text = serde_json::to_string(&sicht).unwrap();
    assert!(!text.contains("GEHEIM") && !text.contains("artikel:"), "LECK: {text}");
    let da = &sicht.leitung.as_ref().unwrap().profil.besondere;
    assert_eq!(da.iter().map(|b| (b.person.name.as_str(), b.artikel.as_str(), b.person.bogen.as_str())).collect::<Vec<_>>(), [("Die Uralte", "", ""), ("Wikiname", "", ""), ("Karg", "welt/ohnebild", "")]);
    assert_eq!((dateien[&da[0].person.bild].clone(), dateien[&da[1].person.bild].clone(), da[2].person.bild.as_str()), (vec![0xFF, 0xD8, 0xFF, 7], vec![0xFF, 0xD8, 0xFF, 8], ""));
    // Sie selbst sieht den Artikel dahinter und findet ihre Wahl wieder.
    let eigene = sicht_der_leitung(&o.lies().unwrap(), &konten(), &w.alle(), &garten(), &Blick { konto: "", sieht: &alles, todestag: &aus_artikel, figur: &wiki });
    let da = &eigene.leitung.as_ref().unwrap().profil.besondere;
    assert_eq!((da[0].person.bogen.as_str(), da[0].artikel.as_str(), da[0].person.bild.as_str()), ("welt/GEHEIM1", "welt/GEHEIM1", ""));
    assert_eq!(da[1].person.bogen, fremd.id.als_str());
}

/// P3, P5, P6 (0.6.27): Ein Ausschnitt gehört zu genau einem Bild. R1, R5: Ein
/// Rahmen gilt, solange er frei ist.
#[test]
fn ausschnitt_und_rahmen_reisen_mit_ihrem_bild() {
    let w = Welt::neu();
    let o = w.ordner();
    let leer = o.lies().unwrap();
    let bild = |n: u8| o.lege_bild(&[0xFF, 0xD8, 0xFF, n]).unwrap();
    let fuer = vec![Verweis { id: A.into(), ..Default::default() }];
    let frei = |id: &str, art: &str, bild: String| Freigabe { id: id.into(), art: art.into(), bild, fuer: fuer.clone(), ..Default::default() };
    let oeffnung = Some(Oeffnung { x: 500, y: 534, weite: 636 });
    let rahmen = Freigabe { set: "Standard".into(), oeffnung, ..frei("r1", RAHMEN, bild(3)) };
    let neu = Spielerwelt { freigaben: vec![frei("f1", PROFILBILD, bild(1)), frei("f2", PROFILBILD, bild(2)), rahmen], ..leer.clone() };
    let stand = o.speichere_akten(&leer, &neu, S).unwrap();
    let p = |id: &str, wert: &str| Profilangabe { id: id.into(), wert: wert.into(), ..Default::default() };
    let id = w.lege(Bogen { art: PROFIL.into(), besitzer: A.into(), profil: vec![p("bild", "f1"), p("rahmen", "r1")], ..Bogen::neu("") }).id;
    let blick = |konto: &str| seine(&o.sicht_mit_dateien(&Blick { konto, sieht: &alles, todestag: &aus_artikel, figur: &|_| None }, &konten(), &w.alle(), &garten()).unwrap().0, A).profil.clone();
    assert!(blick(B).ausschnitt.is_none(), "P5: ohne Angabe bleibt alles beim Alten");
    assert!(!blick(B).rahmen.is_empty() && blick(B).oeffnung == oeffnung, "R4");
    assert!(seine(&w.sicht(B, &alles), A).auswahl.is_empty());
    // Er speichert den Namen, unter dem das Bild bei ihm liegt.
    let name = blick(A).bilddatei;
    w.aendere(&id, |x| x.profil.push(p("ausschnitt", &format!("{name} 30 62.5 2"))));
    let a = blick(B).ausschnitt.unwrap();
    assert_eq!((a.x, a.y, a.zoom, a.datei.as_str()), (30.0, 62.5, 2.0, ""));
    // Auch die Spielleitung sieht ihn, obwohl die Datei bei ihr anders heißt.
    let mut leitung = w.sicht("", &alles);
    o.pruefe_ausschnitte(&mut leitung).unwrap();
    assert_eq!(seine(&leitung, A).profil.ausschnitt.as_ref().unwrap().zoom, 2.0);
    w.aendere(&id, |x| x.profil.iter_mut().find(|p| p.id == "bild").unwrap().wert = "f2".into());
    assert!(blick(B).ausschnitt.is_none() && blick(A).ausschnitt.is_none(), "P6");
    for falsch in ["30 30 2", "x 30 30 5", "x 30 -1 2", "x 30 30 NaN", "x 1 1 1 1"] {
        assert!(Ausschnitt::lies(falsch).is_none(), "{falsch}");
    }
    let mut ohne = stand.clone();
    ohne.freigaben[2].fuer.clear();
    o.speichere_akten(&stand, &ohne, S).unwrap();
    assert!(blick(B).rahmen.is_empty() && !blick(B).bilddatei.is_empty(), "R5: das Bild bleibt");
    let kaputt = Freigabe { oeffnung: None, ..ohne.freigaben[2].clone() };
    assert!(o.speichere_akten(&ohne, &Spielerwelt { freigaben: vec![kaputt], ..ohne.clone() }, S).is_err());
}

/// K7 (0.6.22): Eine Akte wechselt den Spieler. Es bleibt dieselbe Akte mit
/// Bild und Grab, nur ihr Platz ist einer auf seinem Friedhof.
#[test]
fn eine_akte_zieht_zu_einem_konto_um() {
    let w = Welt::neu();
    let o = w.ordner();
    let leer = o.lies().unwrap();
    let akte = |name: &str, wem: &str| Akte { spieler: wem.into(), stand: GEFALLEN.into(), name: name.into(), ..Default::default() };
    let mut alva = Akte { notiz: "GEHEIM".into(), bild: "bild-alva.jpg".into(), todestag: "1240".into(), besonders: true, ..akte("Alva", "frueher") };
    alva.gedenken = Gedenken { frei: true, stein: format!("bild-{}.jpg", Kennung::neu()), zitate: vec![Zitat { id: "z1".into(), text: "Bis morgen.".into(), ..Default::default() }], ..Default::default() };
    let eins = o.speichere_akten(&leer, &Spielerwelt { akten: vec![alva, akte("Bero", A)], ..leer.clone() }, S).unwrap();
    let vorher = eins.akten.iter().find(|a| a.name == "Alva").unwrap().clone();
    let mut zwei = eins.clone();
    zwei.akten.iter_mut().find(|a| a.name == "Alva").unwrap().spieler = A.into();
    let zwei = o.speichere_akten(&eins, &zwei, S).unwrap();
    assert_eq!(zwei.akten.len(), 2, "keine zweite Akte");
    let nachher = zwei.akten.iter().find(|a| a.name == "Alva").unwrap();
    assert_eq!(*nachher, Akte { spieler: A.into(), nr: 2, ..vorher });
    let sicht = w.sicht(A, &alles);
    let grab = seine(&sicht, A).graeber.iter().find(|g| g.name == "Alva").unwrap();
    assert_eq!((grab.nr, grab.bild.as_str(), grab.todestag.as_str(), grab.gedenken.as_ref().unwrap().zitate.len()), (2, "bild-alva.jpg", "1240", 1));
}

/// 0.6.28: Ein früherer Spieler geht nur ohne Akten, und er kommt von einem
/// PC, der ihn noch kennt, nicht zurück.
#[test]
fn ein_spieler_ohne_konto_geht_nur_leer_und_bleibt_fort() {
    let t = tempfile::tempdir().unwrap();
    let o = Weltordner::neu(&crate::datenordner::Datenordner::neu(t.path().join("Daten"))).unwrap();
    let s = |geraet: &'static str| Schreiber { wer: "spielleitung", geraet };
    let wer = |id: &str, name: &str| Spielerangabe { id: id.into(), name: name.into(), ..Default::default() };
    let akte = Akte { id: "akte000001".into(), spieler: "wendel0001".into(), stand: LEBT.into(), name: "Mooshut".into(), ..Default::default() };
    let erst = Spielerwelt { spieler: vec![wer("wendel0001", "Wendel"), wer("ottilie001", "Ottilie")], akten: vec![akte], ..Default::default() };
    let da = o.speichere_akten(&Spielerwelt::default(), &erst, s("eins")).unwrap();
    let ohne = |w: &Spielerwelt| { let mut w = w.clone(); w.spieler.retain(|x| x.id != "wendel0001"); w };
    assert!(o.speichere_akten(&da, &ohne(&da), s("eins")).is_err());
    let leer = o.speichere_akten(&da, &Spielerwelt { akten: vec![], ..da.clone() }, s("eins")).unwrap();
    let fort = o.speichere_akten(&leer, &ohne(&leer), s("eins")).unwrap();
    assert_eq!(fort.spieler.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Ottilie"]);
    // Ein anderer PC kannte ihn noch und änderte etwas anderes.
    let mut dort = leer.clone();
    dort.spieler[1].name = "Ottilie B.".into();
    vermerke(Some(&leer), &mut dort, s("zwei"), Timestamp::now().as_millisecond() + 5);
    for (a, b) in [(&fort, &dort), (&dort, &fort)] {
        assert_eq!(vereine(a, b).unwrap().spieler.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Ottilie B."]);
    }
}
