//! Beute mit erfundenen Charakteren: jede Verteilung zählt genau einmal.

use super::*;
use crate::bogen::{vereine, Abweichung};
use crate::regelwerk::tests::garten;

const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "pc1" };
const S2: Schreiber = Schreiber { wer: "spielleitung", geraet: "pc2" };
const SPIELER: Schreiber = Schreiber { wer: "konto00000001", geraet: "pc3" };

struct Welt {
    _tmp: tempfile::TempDir,
    daten: Datenordner,
    r: Regelwerk,
    k: Kampagne,
    v: Verteilung,
}

fn ding(id: &str, name: &str, n: i32) -> Gegenstand {
    Gegenstand { id: id.into(), art: "gegenstand".into(), name: name.into(), anzahl: Bruch::ganz(n), text: "Riecht nach Honig.".into(), angelegt: true, ..Default::default() }
}

fn welt() -> Welt {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let (kampagnen, boegen) = (Kampagnenordner::neu(&daten).unwrap(), Bogenordner::neu(&daten).unwrap());
    let k = kampagnen.speichere(None, &Kampagne::neu("Honigfest"), S).unwrap();
    let bild = kampagnen.lege_datei(&k.id, b"\xff\xd8\xffBild").unwrap();
    let [a, b] = ["Rosa", "Emil"].map(|n| {
        let mut x = Bogen::neu(n);
        x.besitzer = "konto00000001".into();
        x.setze_muenzen("knopf", Bruch::ganz(10));
        boegen.speichere(None, &x, S).unwrap().id.to_string()
    });
    let v = Verteilung {
        id: "beute0000001".into(),
        am: 5,
        von: "Vom Imker".into(),
        anteile: vec![
            Anteil {
                bogen: a,
                dinge: vec![Gegenstand { bild, ..ding("ding1", "Honigkeks", 3) }, Gegenstand { art: "waffe".into(), ..ding("ding2", "Schöpfkelle", 1) }],
                abweichungen: vec![Abweichung { id: "abw1".into(), ziel: "waffe:ding2".into(), art: "setzt".into(), wert: Bruch::ganz(7), ..Default::default() }],
                geld: [("knopf".to_string(), 5)].into(),
                ..Default::default()
            },
            Anteil { bogen: b, geld: [("knopf".to_string(), 4)].into(), ..Default::default() },
        ],
        ..Default::default()
    };
    Welt { _tmp: tmp, daten, r: garten(), k, v }
}

impl Welt {
    fn ordner(&self) -> Bogenordner {
        Bogenordner::neu(&self.daten).unwrap()
    }
    fn bogen(&self, i: usize) -> Bogen {
        self.ordner().lies(&Kennung::parse(&self.v.anteile[i].bogen).unwrap()).unwrap()
    }
    fn knoepfe(&self, i: usize) -> i64 {
        self.bogen(i).muenzen("knopf").gerundet()
    }
    fn verteile(&self) -> Kampagne {
        verteile(&self.daten, &self.r, &self.k.id, &self.v, S).unwrap()
    }
    fn aendere(&self, i: usize, tu: impl FnOnce(&mut Bogen)) {
        let da = self.bogen(i);
        let mut neu = da.clone();
        tu(&mut neu);
        self.ordner().speichere(Some(&da), &neu, SPIELER).unwrap();
    }
}

#[test]
fn beute_kommt_genau_einmal_an_und_nichts_ist_angelegt() {
    let w = welt();
    for _ in 0..3 {
        let k = w.verteile();
        assert!(!k.beute[0].offen && k.beute.len() == 1);
    }
    let a = w.bogen(0);
    assert_eq!(a.gegenstaende.iter().map(|g| (g.name.as_str(), g.angelegt, g.text.is_empty())).collect::<Vec<_>>(), [("Honigkeks", false, false), ("Schöpfkelle", false, false)]);
    assert!(w.ordner().bildpfad(&a.id, &a.gegenstaende[0].bild).is_some());
    assert_eq!((a.beute[0].von.as_str(), a.beute[0].was.as_str(), a.abweichungen.len()), ("Vom Imker", "3 × Honigkeks, Schöpfkelle", 1));
    assert_eq!((w.knoepfe(0), w.knoepfe(1), w.bogen(1).gegenstaende.len()), (15, 14, 0));
}

#[test]
fn gleichzeitig_ausgegebenes_geld_stimmt_danach() {
    let w = welt();
    let vorher = w.bogen(0);
    w.verteile();
    let leitung = w.bogen(0);
    // Der Spieler war offline und hat noch den alten Stand.
    let mut spieler = vorher.clone();
    spieler.setze_muenzen("knopf", Bruch::ganz(3));
    crate::bogen::vermerke(Some(&vorher), &mut spieler, SPIELER, 9_999_999_999_999);
    for beide in [vereine(&leitung, &spieler).unwrap(), vereine(&spieler, &leitung).unwrap()] {
        assert_eq!(beide.muenzen("knopf"), Bruch::ganz(8));
        assert_eq!((beide.beute.len(), beide.gegenstaende.len()), (1, 2));
        assert_eq!(vereine(&beide, &leitung).unwrap().muenzen("knopf"), Bruch::ganz(8));
    }
}

#[test]
fn zwei_pcs_verteilen_dasselbe_und_es_zaehlt_einmal() {
    let w = welt();
    let vorher = w.bogen(0);
    w.verteile();
    let eins = w.bogen(0);
    w.ordner().schreibe(&w.ordner().pfad(&vorher.id), &vorher).unwrap();
    let k = Kampagnenordner::neu(&w.daten).unwrap();
    let da = k.lies(&w.k.id).unwrap();
    let mut offen = da.clone();
    offen.beute[0].offen = true;
    k.speichere(Some(&da), &offen, S).unwrap();
    assert!(hole_nach(&w.daten, &w.r, S2).unwrap());
    let zwei = w.bogen(0);
    for b in [vereine(&eins, &zwei).unwrap(), vereine(&zwei, &eins).unwrap()] {
        assert_eq!((b.muenzen("knopf"), b.gegenstaende.len(), b.beute.len(), b.abweichungen.len()), (Bruch::ganz(15), 2, 1, 1));
    }
}

#[test]
fn nach_einem_abbruch_kommt_nur_der_rest_nach() {
    let w = welt();
    let o = Kampagnenordner::neu(&w.daten).unwrap();
    let mut halb = w.k.clone();
    halb.beute = vec![Verteilung { offen: true, ..w.v.clone() }];
    let k = o.speichere(Some(&w.k), &halb, S).unwrap();
    // Nur der erste hatte seinen Anteil schon.
    lage(&w.daten, &w.r, S).unwrap().gib(&k, &k.beute[0], &k.beute[0].anteile[0]).unwrap();
    assert_eq!((w.knoepfe(0), w.knoepfe(1)), (15, 10));
    assert!(hole_nach(&w.daten, &w.r, S).unwrap());
    assert!(!hole_nach(&w.daten, &w.r, S).unwrap());
    assert_eq!((w.knoepfe(0), w.knoepfe(1), w.bogen(0).gegenstaende.len()), (15, 14, 2));
}

#[test]
fn zuruecknehmen_warnt_vorher_und_macht_keine_schulden() {
    let w = welt();
    w.verteile();
    let sorge = |w: &Welt| pruefe(&w.daten, &w.r, &w.k.id, &w.v.id).unwrap();
    assert!(sorge(&w).is_empty());
    w.aendere(0, |b| {
        b.setze_muenzen("knopf", Bruch::ganz(2));
        b.gegenstaende[0].anzahl = Bruch::ganz(1);
        b.gegenstaende[1].angelegt = true;
    });
    let s = sorge(&w).join(" ");
    assert!(s.contains("„Honigkeks“ jetzt 1 statt 3") && s.contains("trägt „Schöpfkelle“") && s.contains("nur noch 2 von 5"), "{s}");
    let k = nimm_zurueck(&w.daten, &w.r, &w.k.id, &w.v.id, S).unwrap();
    assert!(k.beute[0].zurueck && !k.beute[0].offen);
    let a = w.bogen(0);
    assert_eq!((w.knoepfe(0), w.knoepfe(1), a.gegenstaende.len(), a.beute.len(), a.abweichungen.len()), (0, 10, 0, 0, 0));
    // Wiederholen legt alles neu hin, wieder genau einmal.
    w.verteile();
    assert_eq!((w.knoepfe(0), w.knoepfe(1), w.bogen(0).gegenstaende.len()), (5, 14, 2));
}

#[test]
fn eine_falsche_verteilung_aendert_gar_nichts() {
    let mut w = welt();
    let gut = w.v.clone();
    let mut doppelt = gut.clone();
    doppelt.anteile[1].dinge = vec![ding("ding1", "Honigkeks", 1)];
    let mut minus = gut.clone();
    minus.anteile[1].geld.insert("knopf".into(), -1);
    let mut fremd = gut.clone();
    fremd.anteile[1].bogen = Kennung::neu().to_string();
    for v in [doppelt, minus, fremd, Verteilung { anteile: vec![], ..gut.clone() }] {
        assert!(verteile(&w.daten, &w.r, &w.k.id, &v, S).is_err());
    }
    w.v = gut;
    assert_eq!((w.knoepfe(0), w.bogen(0).beute.len()), (10, 0));
    assert!(Kampagnenordner::neu(&w.daten).unwrap().lies(&w.k.id).unwrap().beute.is_empty());
}

#[test]
fn ein_besucher_sieht_nur_die_summe() {
    let w = welt();
    w.verteile();
    let mut b = w.bogen(0);
    b.ohne_beutebuch();
    assert_eq!((b.muenzen("knopf"), b.beute.len()), (Bruch::ganz(15), 0));
}
