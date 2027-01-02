//! Lebenslauf und Kampagnen im Profil (0.6.26). Alles ist erfunden.

use super::*;
use crate::bogen::{Lebenseintrag, Schreiber};
use crate::kampagne::{Nennung, Platz, Sitzung};
use crate::kennung::Kennung;
use crate::spielerwelt::{Abschied, Blick, Verweis, Weltsicht};

const A: &str = "konto00000001";
const B: &str = "konto00000002";
const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "pc1" };

fn n(id: &str) -> Nennung {
    Nennung { id: id.into(), ..Default::default() }
}
fn stufe(level: u32, am: i64) -> Aufstieg {
    Aufstieg { id: format!("stufe-{level}"), level, am, ..Default::default() }
}
fn dazu(level: u32, am: i64) -> Aenderung {
    Aenderung { am, ort: format!("aufstiege/=stufe-{level}"), neu: Some(serde_json::json!({})), ..Default::default() }
}

#[test]
fn ein_datum_kommt_aus_dem_verlauf_oder_gar_nicht() {
    let auf = [stufe(0, 0), stufe(1, 0), stufe(2, 0), stufe(3, 0), stufe(4, 77), stufe(5, 0)];
    let weg = Aenderung { am: 60, ort: "aufstiege/=stufe-3".into(), alt: Some(serde_json::json!({})), ..Default::default() };
    // 1 und 2 kamen zusammen, also eingelesen. 3 ging und kam wieder. 5 kennt niemand.
    let tage = aufstiegstage(&auf, &[dazu(1, 10), dazu(2, 10), dazu(3, 50), weg, dazu(3, 70), dazu(4, 20)]);
    assert_eq!(tage, BTreeMap::from([(3, 70)]));
}

struct Welt {
    _tmp: tempfile::TempDir,
    daten: Datenordner,
}

impl Welt {
    fn neu() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        crate::bogen::schreibe_verschluesselt(&daten, &Regelordner::neu(&daten).unwrap().pfad(), &serde_json::to_string(&crate::regelwerk::tests::garten()).unwrap()).unwrap();
        Self { _tmp: tmp, daten }
    }
    fn boegen(&self) -> Bogenordner {
        Bogenordner::neu(&self.daten).unwrap()
    }
    fn lege(&self, name: &str, konto: &str) -> Bogen {
        self.boegen().speichere(None, &Bogen { besitzer: konto.into(), ..Bogen::neu(name) }, S).unwrap()
    }
    fn aendere(&self, id: &Kennung, tu: impl FnOnce(&mut Bogen)) -> Bogen {
        let da = self.boegen().lies(id).unwrap();
        let mut neu = da.clone();
        tu(&mut neu);
        self.boegen().speichere(Some(&da), &neu, S).unwrap()
    }
    fn kampagne(&self, name: &str, stand: &str, boegen: &[&Bogen]) -> Kampagne {
        let o = Kampagnenordner::neu(&self.daten).unwrap();
        let mut k = Kampagne::neu(name);
        k.stand = stand.into();
        k.eingeladen = vec![n(A), n(B)];
        k.plaetze = (0..3).map(|i| Platz { id: format!("p{i}"), ..Default::default() }).collect();
        let k = o.speichere(None, &k, S).unwrap();
        for (i, b) in boegen.iter().enumerate() {
            self.daten.setze_platz(&k.id, &format!("p{i}"), Some(&b.id), true, &|_, _| true, S).unwrap();
        }
        o.lies(&k.id).unwrap()
    }
    fn setze(&self, k: &Kampagne, tu: impl FnOnce(&mut Kampagne)) {
        let o = Kampagnenordner::neu(&self.daten).unwrap();
        let da = o.lies(&k.id).unwrap();
        let mut neu = da.clone();
        tu(&mut neu);
        o.speichere(Some(&da), &neu, S).unwrap();
    }
    fn welt(&self) -> Weltordner {
        Weltordner::neu(&self.daten).unwrap()
    }
    fn alle(&self) -> Vec<Bogen> {
        self.boegen().alle().into_iter().filter_map(|g| g.ergebnis.ok()).collect()
    }
    fn sicht(&self, konto: &str) -> Weltsicht {
        let konten = [(A.to_string(), "Tinka".to_string()), (B.to_string(), "Anton".to_string())];
        self.welt().sicht_mit_dateien(&Blick { konto, sieht: &|_| true, todestag: &|_| String::new(), figur: &|_| None }, &konten, &self.alle(), &crate::regelwerk::tests::garten()).unwrap().0
    }
    fn kampagnen(&self, blick: &str, wessen: &str) -> Vec<Profilkampagne> {
        self.sicht(blick).spieler.into_iter().find(|s| s.konto == wessen).unwrap().kampagnen
    }
    /// Baut das Gerät des Spielers auf und liest dort.
    fn beim_spieler(&self, b: &Bogen) -> Vec<Lebenszeile> {
        let tmp = tempfile::tempdir().unwrap();
        let ziel = Datenordner::neu(tmp.path().join("Daten"));
        // `konten` liest echte Konten, darum von Hand, was sonst `baue_ansicht` tut.
        let mut r = crate::regelwerk::tests::garten();
        let k = Kampagnenordner::neu(&self.daten).unwrap().sichten(&b.besitzer, &r, &|_| true).unwrap();
        kampagne::lege_bei(&mut r, &k);
        spielerwelt::lege_bei(&mut r, &self.sicht(&b.besitzer));
        crate::bogen::schreibe_verschluesselt(&ziel, &Regelordner::neu(&ziel).unwrap().pfad(), &serde_json::to_string(&r).unwrap()).unwrap();
        lebenslauf(&ziel, &crate::bogenreise::fuer_spieler(b, None), true).unwrap()
    }
}

fn arten(l: &[Lebenszeile], art: &str) -> usize {
    l.iter().filter(|z| z.art == art).count()
}

#[test]
fn jedes_ereignis_steht_genau_einmal_und_geheimes_gar_nicht() {
    let w = Welt::neu();
    let b = w.lege("Alva", A);
    let k = w.kampagne("Honigfest", "laeuft", &[&b]);
    w.aendere(&b.id, |b| b.aufstiege = vec![stufe(1, 0)]);
    w.aendere(&b.id, |b| b.aufstiege.push(stufe(2, 1_700_000_000_000)));
    w.aendere(&b.id, |b| b.lebenslauf = vec![Lebenseintrag { id: "e1".into(), titel: "Erntezeit".into(), datum: "2019-05-04".into(), ..Default::default() }, Lebenseintrag { id: "e2".into(), titel: "Kindheit".into(), ..Default::default() }]);
    let abend = |id: &str, titel: &str, frei: bool| Sitzung { id: id.into(), titel: titel.into(), datum: "2026-03-01".into(), stand: "beendet".into(), charaktere: vec![n(b.id.als_str())], frei, zusammenfassung: "Text".into(), ..Default::default() };
    w.setze(&k, |k| k.sitzungen = vec![abend("s1", "Offen", true), abend("s2", "VERBORGEN", false)]);
    w.welt().setze_stand(&crate::regelwerk::tests::garten(), &b.id, GEFALLEN, &Abschied { todestag: "3. Mai".into(), ..Default::default() }, &|_| true, S).unwrap();
    geschichte::schliesse_ab(&w.daten, &k.id, false, &|_, _| true, S).unwrap();
    let da = w.boegen().lies(&b.id).unwrap();
    let (leitung, seiner) = (lebenslauf(&w.daten, &da, false).unwrap(), w.beim_spieler(&da));
    for l in [&leitung, &seiner] {
        assert_eq!((arten(l, "aufstieg"), arten(l, "kampagne"), arten(l, "tod"), arten(l, "fassung"), arten(l, "eigen")), (2, 1, 1, 1, 2), "{l:#?}");
        let tod = l.iter().find(|z| z.art == "tod").unwrap();
        assert!(tod.am > 0 && !tod.fassung.is_empty() && tod.wann == "3. Mai");
        assert!(l.iter().filter(|z| z.art == "aufstieg").all(|z| z.am > 0), "{l:#?}");
        let k = l.iter().find(|z| z.art == "kampagne").unwrap();
        assert!(k.titel == "Honigfest" && k.am > 0 && k.bis >= k.am && !k.laeuft);
        assert!(l.windows(2).all(|p| p[0].am >= p[1].am), "das Neueste oben");
        assert_eq!(l.last().unwrap().titel, "Kindheit");
    }
    assert_eq!((arten(&leitung, "sitzung"), arten(&seiner, "sitzung")), (2, 1));
    assert!(!format!("{seiner:?}").contains("VERBORGEN"));
    assert!(seiner.iter().filter(|z| !z.fassung.is_empty()).all(|z| z.datei.starts_with("fest-")));
    // Ein zurückgenommener Aufstieg verschwindet.
    let da = w.aendere(&b.id, |b| drop(b.aufstiege.pop()));
    assert_eq!(arten(&lebenslauf(&w.daten, &da, false).unwrap(), "aufstieg"), 1);
}

#[test]
fn alte_namen_fester_fassungen_bleiben_bei_der_spielleitung() {
    let w = Welt::neu();
    let b = w.lege("Alva", A);
    let k = w.kampagne("GEHEIMPLAN", "vorbereitung", &[&b]);
    let r = crate::regelwerk::tests::garten();
    let b = w.boegen().lies(&b.id).unwrap();
    let mut alt = w.welt().friere(&r, &b, "VOR DEM VERRAT", &|_| true, 5).unwrap();
    alt.name_offen = false;
    w.welt().lege_fest_ab(&alt).unwrap();
    w.welt().lege_fest_ab(&w.welt().friere(&r, &b, "Level 5", &|_| true, 6).unwrap()).unwrap();
    let text = || serde_json::to_string(&w.sicht(A)).unwrap();
    assert!(!text().contains("VERRAT") && !text().contains("GEHEIMPLAN"), "{}", text());
    w.setze(&k, |k| (k.stand, k.name) = ("laeuft".into(), "Glockenjagd".into()));
    assert!(text().contains("Level 5") && !text().contains("VERRAT"));
    // Andere erfahren von keiner Fassung, und ein neuer Besitzer nicht von alten.
    assert!(!serde_json::to_string(&w.sicht(B)).unwrap().contains("Level 5"));
    w.aendere(&b.id, |b| b.besitzer = B.into());
    assert!(w.sicht(B).spieler.iter().all(|s| s.feste.is_empty()));
}

#[test]
fn kampagnen_im_profil_jede_einmal_und_laufende_nur_fuer_mitspieler() {
    let w = Welt::neu();
    let (a1, a2, b1) = (w.lege("Alva", A), w.lege("Aro", A), w.lege("Bero", B));
    let laeuft = w.kampagne("Glockenjagd", "laeuft", &[&a1]);
    w.kampagne("GEHEIMPLAN", "vorbereitung", &[&a2]);
    let da = w.welt().lies().unwrap();
    let mut neu = da.clone();
    let akte = |id: &str, name: &str, k: &str| Akte { id: id.into(), spieler: A.into(), stand: "ruhestand".into(), name: name.into(), kampagnen: vec![Verweis { name: k.into(), ..Default::default() }], ..Default::default() };
    neu.akten = vec![akte("x1", "Ulf", "Alte Zeit"), akte("x2", "Ole", " alte zeit"), akte("x3", "Ida", "glockenjagd")];
    w.welt().speichere_akten(&da, &neu, S).unwrap();
    let namen = |l: Vec<Profilkampagne>| l.into_iter().map(|k| (k.name, k.charaktere)).collect::<Vec<_>>();
    let alt = || ("Alte Zeit".to_string(), vec!["Ulf".to_string(), "Ole".into()]);
    let jagd = || ("Glockenjagd".to_string(), vec!["Alva".to_string(), "Ida".into()]);
    assert_eq!(namen(w.kampagnen(A, A)), [jagd(), alt()]);
    assert_eq!(namen(w.kampagnen(B, A)), [alt()]);
    // Sitzt er selbst darin, sieht er sie.
    w.daten.setze_platz(&laeuft.id, "p1", Some(&b1.id), true, &|_, _| true, S).unwrap();
    assert_eq!(namen(w.kampagnen(B, A)), [jagd(), alt()]);
    w.daten.setze_platz(&laeuft.id, "p1", None, true, &|_, _| true, S).unwrap();
    assert_eq!(namen(w.kampagnen(B, A)), [alt()]);
    geschichte::schliesse_ab(&w.daten, &laeuft.id, false, &|_, _| true, S).unwrap();
    assert_eq!(namen(w.kampagnen(B, A)), [jagd(), alt()]);
    assert!(!serde_json::to_string(&w.sicht(B)).unwrap().contains("GEHEIMPLAN"));
    // Ausgeblendet sehen andere nichts davon, er selbst schon.
    let mut p = Bogen { besitzer: A.into(), art: spielerwelt::PROFIL.into(), ..Bogen::neu("") };
    p.profil = vec![crate::bogen::Profilangabe { id: "bloecke".into(), wert: "tafel,-kampagnen".into(), ..Default::default() }];
    w.boegen().speichere(None, &p, S).unwrap();
    assert!(w.kampagnen(B, A).is_empty() && w.kampagnen(A, A).len() == 2);
}

fn profil(konto: &str, angaben: &[(&str, &str)]) -> Bogen {
    let mut p = Bogen { besitzer: konto.into(), art: spielerwelt::PROFIL.into(), ..Bogen::neu("") };
    p.profil = angaben.iter().map(|(id, wert)| crate::bogen::Profilangabe { id: (*id).into(), wert: (*wert).into(), ..Default::default() }).collect();
    p
}

#[test]
fn ein_siegel_gehoert_dem_der_es_zuerst_hatte() {
    let w = Welt::neu();
    let siegel = |blick: &str, wessen: &str| w.sicht(blick).spieler.into_iter().find(|s| s.konto == wessen).map(|s| (s.profil.siegel, s.profil.siegelstreit, s.siegelvergeben)).unwrap();
    w.boegen().speichere(None, &profil(B, &[("siegel", "wolf:rot")]), S).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let a = w.boegen().speichere(None, &profil(A, &[("siegel", "wolf:rot")]), S).unwrap();
    assert_eq!(siegel(A, B), ("wolf:rot".into(), false, vec![]));
    assert_eq!(siegel(A, A), ("wolf:rot".into(), true, vec!["wolf:rot".into()]));
    assert_eq!(siegel(B, A), (String::new(), false, vec![]), "zweimal dasselbe sieht niemand");
    assert_eq!(siegel(B, B), ("wolf:rot".into(), false, vec![]));
    // Dasselbe Zeichen in einer anderen Farbe geht, ausgeblendet sehen es andere nirgends.
    w.aendere(&a.id, |b| b.profil = profil(A, &[("siegel", "wolf:blau")]).profil);
    assert_eq!(siegel(B, A).0, "wolf:blau");
    w.aendere(&a.id, |b| b.profil = profil(A, &[("siegel", "wolf:blau"), ("bloecke", "-siegel,-typ")]).profil);
    assert_eq!((siegel(B, A).0.as_str(), siegel(A, A).0.as_str()), ("", "wolf:blau"));
    w.aendere(&a.id, |b| b.profil = profil(A, &[("siegel", "maus:karo")]).profil);
    assert_eq!(siegel(A, A).0, "");
}

#[test]
fn der_spielertyp_zaehlt_boegen_und_akten_und_verraet_kein_vergebenes_volk() {
    let w = Welt::neu();
    let wahl = |art: &str, id: &str| crate::bogen::Wahl { id: format!("{art}1"), art: art.into(), vorlage: id.into(), ..Default::default() };
    let typ = |blick: &str| w.sicht(blick).spieler.into_iter().find(|s| s.konto == A).unwrap().typ;
    assert_eq!(typ(A), None, "wer noch niemanden hat, hat keine Karte");
    let eins = w.lege("Alva", A);
    w.aendere(&eins.id, |b| (b.wahl, b.aufstiege) = (vec![wahl("volk", "v1"), wahl("unterklasse", "u1")], vec![stufe(0, 0), stufe(3, 0)]));
    let zwei = w.lege("Aro", A);
    w.aendere(&zwei.id, |b| (b.wahl, b.aufstiege, b.zustand) = (vec![wahl("volk", "v2"), wahl("unterklasse", "u3")], vec![stufe(7, 0)], "gefallen".into()));
    let kopie = w.lege("Aro (Kopie)", A);
    w.aendere(&kopie.id, |b| (b.wahl, b.aufstiege, b.art) = (vec![wahl("volk", "v2")], vec![stufe(9, 0)], "baukasten".into()));
    let da = w.welt().lies().unwrap();
    let mut neu = da.clone();
    let akte = |id: &str, stand: &str, volk: &str, bogen: &str| Akte { id: id.into(), spieler: A.into(), stand: stand.into(), name: id.into(), volk: volk.into(), bogen: bogen.into(), ..Default::default() };
    neu.akten = vec![akte("x1", "gefallen", "", zwei.id.als_str()), akte("x2", "gefallen", "Windvolk", ""), akte("x3", "lebt", "", "")];
    w.welt().speichere_akten(&da, &neu, S).unwrap();
    let t = typ(A).unwrap();
    assert_eq!((t.voelker, t.klassen, t.level, t.tode), (vec!["Windvolk".to_string()], vec!["Gärtner".to_string()], 7, 2));
    assert_eq!(typ(B).unwrap().voelker, ["Windvolk"]);
    // Bei Gleichstand beide.
    w.aendere(&kopie.id, |b| (b.wahl, b.art) = (vec![wahl("volk", "v1")], "charakter".into()));
    assert_eq!(typ(B).unwrap().voelker, ["Windvolk", "Wurzelvolk"]);
    // Ein vergebenes Volk, das kein lebender Charakter zeigt, nennt die Karte nur ihm selbst.
    let konten = [(A.to_string(), "Tinka".to_string()), (B.to_string(), "Anton".to_string())];
    let mut r = crate::regelwerk::tests::garten();
    r.eintraege.iter_mut().find(|e| e.id == "v2").unwrap().nicht_waehlbar = true;
    let mit = |konto: &str| w.welt().sicht_mit_dateien(&Blick { konto, sieht: &|_| true, todestag: &|_| String::new(), figur: &|_| None }, &konten, &w.alle(), &r).unwrap().0.spieler.into_iter().find(|s| s.konto == A).unwrap().typ.unwrap().voelker;
    assert_eq!((mit(A).len(), mit(B).len()), (2, 0));
    w.boegen().speichere(None, &profil(A, &[("bloecke", "-typ")]), S).unwrap();
    assert!(typ(B).is_none() && typ(A).is_some());
}
