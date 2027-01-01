//! Wechsel, Abschluss und Friedhof einer Kampagne (0.6.26). Alles ist erfunden.

use super::*;
use crate::bogen::{Aufstieg, Bogenordner, Vermerk, Wahl};
use crate::kampagne::{Blogsicht, Ereignis, Kampagnenordner, Nennung, Platz, Quest, Sitzung};
use crate::regelwerk::{Eintrag, Wirkung};
use crate::spielerwelt::{Abschied, Verweis};

const A: &str = "konto00000001";
const B: &str = "konto00000002";
const X: &str = "figur00000001";
const Y: &str = "figur00000002";
const ALT: &str = "kampagne00001";
const NEU: &str = "kampagne00002";
const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "pc1" };
const ALLES: &dyn Fn(&str, &str) -> bool = &|_, _| true;

fn id(t: &str) -> Kennung {
    Kennung::parse(t).unwrap()
}
fn n(t: &str) -> Nennung {
    Nennung { id: t.into(), ..Default::default() }
}

struct Welt {
    _tmp: tempfile::TempDir,
    daten: Datenordner,
}

impl Welt {
    /// Zwei Kampagnen, in der ersten sitzen Alva und Bero. Die zweite hat eine eigene Regel.
    fn neu() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let w = Self { _tmp: tmp, daten };
        let r = crate::regelwerk::tests::garten();
        crate::bogen::schreibe_verschluesselt(&w.daten, &Regelordner::neu(&w.daten).unwrap().pfad(), &serde_json::to_string(&r).unwrap()).unwrap();
        for (k, name) in [(ALT, "Honigfest"), (NEU, "Glockenjagd")] {
            let mut neu = Kampagne::neu(name);
            neu.id = id(k);
            neu.stand = "laeuft".into();
            neu.eingeladen = vec![n(A), n(B)];
            neu.plaetze = ["p1", "p2"].map(|p| Platz { id: p.into(), ..Default::default() }).into();
            if k == NEU {
                neu.regeln = vec![Eintrag { id: "v1".into(), liste: "volk".into(), name: "Wurzelvolk".into(), wirkungen: vec![Wirkung { ziel: "g1".into(), art: "plus".into(), wert: 3.into(), ..Default::default() }], ..Default::default() }];
            }
            w.ordner().speichere(None, &neu, S).unwrap();
        }
        for (b, konto, name) in [(X, A, "Alva"), (Y, B, "Bero")] {
            let mut neu = Bogen::neu(name);
            neu.id = id(b);
            neu.besitzer = konto.into();
            neu.art = "charakter".into();
            neu.wahl = vec![Wahl { id: "v".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }];
            neu.aufstiege = vec![Aufstieg { id: "a1".into(), level: 1, ..Default::default() }];
            w.boegen().speichere(None, &neu, Schreiber { wer: konto, geraet: "sp" }).unwrap();
        }
        w.setze(ALT, "p1", Some(X), false).unwrap();
        w.setze(ALT, "p2", Some(Y), false).unwrap();
        w
    }
    fn ordner(&self) -> Kampagnenordner {
        Kampagnenordner::neu(&self.daten).unwrap()
    }
    fn boegen(&self) -> Bogenordner {
        Bogenordner::neu(&self.daten).unwrap()
    }
    fn k(&self, k: &str) -> Kampagne {
        self.ordner().lies(&id(k)).unwrap()
    }
    fn b(&self, b: &str) -> Bogen {
        self.boegen().lies(&id(b)).unwrap()
    }
    fn setze(&self, k: &str, platz: &str, b: Option<&str>, wechsel: bool) -> Ergebnis<crate::kampagne::Ordnung> {
        self.daten.setze_platz(&id(k), platz, b.map(id).as_ref(), wechsel, ALLES, S)
    }
    fn aendere(&self, k: &str, tu: impl FnOnce(&mut Kampagne)) {
        let da = self.k(k);
        let mut neu = da.clone();
        tu(&mut neu);
        self.ordner().speichere(Some(&da), &neu, S).unwrap();
    }
    /// Was ein Spieler an seinem Bogen ändert.
    fn bittet(&self, b: &str, kampagnen: &[&str]) {
        let da = self.b(b);
        let neu = Bogen { kampagnen: kampagnen.iter().map(|k| k.to_string()).collect(), ..da.clone() };
        self.boegen().speichere(Some(&da), &neu, Schreiber { wer: &da.besitzer, geraet: "sp" }).unwrap();
    }
    fn ordne(&self) {
        self.daten.ordne_plaetze(ALLES, S).unwrap();
        assert!(!self.daten.ordne_plaetze(ALLES, S).unwrap().etwas(), "ein zweiter Lauf ändert nichts");
    }
    fn sicht(&self, konto: &str, k: &str) -> Option<Sicht> {
        let r = Regelordner::neu(&self.daten).unwrap().lies().unwrap();
        self.ordner().sichten(konto, &r, &|_| true).unwrap().into_iter().find(|s| s.id == k)
    }
    fn schliesse(&self, k: &str, friedhof: bool) -> Ergebnis<Kampagne> {
        schliesse_ab(&self.daten, &id(k), friedhof, ALLES, S)
    }
    fn feste(&self, b: &str) -> Vec<crate::spielerwelt::Festkopf> {
        Weltordner::neu(&self.daten).unwrap().feste(&id(b))
    }
    fn faellt(&self, b: &str) {
        let r = Regelordner::neu(&self.daten).unwrap().lies().unwrap();
        Weltordner::neu(&self.daten).unwrap().setze_stand(&r, &id(b), GEFALLEN, &Abschied::default(), &|_| true, S).unwrap();
    }
}

#[test]
fn aus_einer_laufenden_kampagne_kommt_niemand_von_selbst() {
    let w = Welt::neu();
    let vorher = w.k(ALT);
    // Eine ältere App schickt „Platz aufgeben“, eine neue einen Wunsch.
    w.bittet(X, &[]);
    w.ordne();
    assert_eq!(w.b(X).kampagnen, [format!("{ALT}/p1")]);
    w.bittet(X, &[&format!("{ALT}/p1"), &format!("{NEU}/p1")]);
    w.ordne();
    assert_eq!((w.b(X).kampagnen, w.k(NEU).plaetze[0].bogen.clone()), (vec![format!("{ALT}/p1")], String::new()));
    assert_eq!(w.k(NEU).absagen[0].grund, "spielt_noch");
    // Auch wer seinen Platz einfach überschreibt, bekommt ihn zurück.
    w.bittet(X, &[&format!("{NEU}/p1")]);
    w.ordne();
    assert_eq!(w.b(X).kampagnen, [format!("{ALT}/p1")]);
    assert_eq!(w.k(ALT).plaetze, vorher.plaetze);
    assert!(w.k(ALT).ehemalige.is_empty());
}

#[test]
fn nach_dem_abschluss_wechselt_der_spieler_selbst_und_die_alte_bleibt_geschichte() {
    let w = Welt::neu();
    w.aendere(ALT, |k| k.quests = vec![Quest { id: "q1".into(), titel: "Glocke suchen".into(), sicht: "alle".into(), stand: "offen".into(), ..Default::default() }]);
    w.schliesse(ALT, false).unwrap();
    assert!(w.sicht(A, ALT).unwrap().plaetze[0].mein, "der Abschluss nimmt keinen Platz");
    // Vor dem Wechsel stehen die Werte da, die sich ändern.
    let neue = w.sicht(A, NEU).unwrap();
    assert!(neue.regeln.is_empty(), "die Regeln selbst bekommt er erst mit Platz");
    assert_eq!(neue.wechsel.len(), 1);
    assert!(neue.wechsel[0].werte.iter().any(|(name, vorher, nachher)| name == "Geduld" && vorher != nachher), "{:?}", neue.wechsel);
    let (bogen, alt) = (w.b(X), w.k(ALT));
    w.bittet(X, &[&format!("{ALT}/p1"), &format!("{NEU}/p2")]);
    w.ordne();
    let da = w.b(X);
    assert_eq!(da.kampagnen, [format!("{NEU}/p2")], "nie mehr als eine");
    assert_eq!(Bogen { kampagnen: bogen.kampagnen.clone(), buch: bogen.buch.clone(), ersetzt: bogen.ersetzt.clone(), ..da }, bogen, "am Bogen ging nichts verloren");
    let danach = w.k(ALT);
    assert_eq!((danach.quests.clone(), danach.stand.clone()), (alt.quests, alt.stand));
    let e = &danach.ehemalige[0];
    assert_eq!((danach.ehemalige.len(), e.konto.as_str(), e.bogen.as_str(), e.name.as_str()), (1, A, X, "Alva"));
    assert!(e.von > 0 && e.bis >= e.von);
    // Was danach kommt, erfährt er nicht. Wer noch dort sitzt, schon.
    w.aendere(ALT, |k| {
        k.quests[0].titel = "SPAETER".into();
        k.kurz = "SPAETER".into();
        k.sitzungen = vec![Sitzung { id: "s1".into(), frei: true, zusammenfassung: "SPAETER".into(), ..Default::default() }];
    });
    let s = w.sicht(A, ALT).unwrap();
    let text = serde_json::to_string(&s).unwrap();
    assert!(!text.contains("SPAETER") && text.contains("Glocke suchen"), "{text}");
    assert!(s.frueher_seit > 0 && s.plaetze.iter().all(|p| !p.mein) && s.blogtor.is_none() && s.regeln.is_empty());
    assert!(serde_json::to_string(&w.sicht(B, ALT).unwrap()).unwrap().contains("SPAETER"));
    assert!(w.sicht(A, NEU).unwrap().plaetze[1].mein);
}

#[test]
fn die_spielleitung_holt_heraus_und_wer_wieder_eingeladen_ist_sieht_keine_neuen() {
    let w = Welt::neu();
    assert!(w.setze(NEU, "p1", Some(X), false).is_err(), "nur nach einer Rückfrage");
    assert_eq!(w.b(X).kampagnen, [format!("{ALT}/p1")]);
    let v = wechselvorschau(&w.daten, &id(NEU), &id(X)).unwrap();
    assert!(v.von == "Honigfest" && v.laeuft && v.werte.iter().any(|x| x.0 == "Geduld"));
    w.setze(NEU, "p1", Some(X), true).unwrap();
    assert_eq!((w.b(X).kampagnen, w.k(ALT).plaetze[0].bogen.clone()), (vec![format!("{NEU}/p1")], String::new()));
    assert_eq!(w.k(ALT).ehemalige.len(), 1);
    assert!(!w.k(ALT).eingeladen.iter().any(|e| e.id == A) && w.k(NEU).eingeladen.iter().any(|e| e.id == A));
    assert!(!w.daten.ordne_plaetze(ALLES, S).unwrap().etwas());
    // Auf seinem alten Platz sitzt jetzt ein anderer, und er ist wieder eingeladen.
    let mut neuer = Bogen::neu("SPAETER");
    (neuer.id, neuer.besitzer, neuer.art) = (id("figur00000009"), "konto00000003".into(), "charakter".into());
    w.boegen().speichere(None, &neuer, S).unwrap();
    w.setze(ALT, "p1", Some("figur00000009"), false).unwrap();
    for eingeladen in [false, true] {
        w.aendere(ALT, |k| if eingeladen { k.eingeladen.push(n(A)) });
        let s = w.sicht(A, ALT).unwrap();
        assert!(!serde_json::to_string(&s).unwrap().contains("SPAETER"));
        assert_eq!(s.plaetze[1].person.as_ref().unwrap().name, "Bero");
        assert!(s.plaetze[0].freigehalten);
    }
    // Ohne die festgehaltene Sicht sieht er lieber nichts.
    let datei = w.k(ALT).ehemalige[0].sicht.clone();
    std::fs::remove_file(w.ordner().pfad(&id(ALT)).with_file_name(datei)).unwrap();
    assert!(w.sicht(A, ALT).is_none());
}

#[test]
fn in_vorbereitung_erfaehrt_auch_ein_frueherer_nichts() {
    let w = Welt::neu();
    w.setze(ALT, "p1", None, false).unwrap();
    assert!(w.sicht(A, ALT).unwrap().frueher_seit > 0);
    w.aendere(ALT, |k| k.stand = VORBEREITUNG.into());
    assert!(w.sicht(A, ALT).is_none());
    // Und wer vor dem Start geht, hinterlässt keine Geschichte.
    w.setze(ALT, "p2", None, false).unwrap();
    assert_eq!(w.k(ALT).ehemalige.len(), 1);
}

#[test]
fn der_abschluss_friert_jeden_genau_einmal_ein_und_aendert_keine_zahl() {
    let w = Welt::neu();
    w.aendere(NEU, |k| k.plaetze[0].name = "Erster".into());
    w.setze(NEU, "p1", Some(X), true).unwrap();
    let rechne = || {
        let r = Regelordner::neu(&w.daten).unwrap().lies().unwrap();
        let b = w.b(X);
        crate::rechner::rechne(&crate::kampagne::Schichten::neu(&w.daten, &r).regeln(&r, &b), &b).uebersicht()
    };
    let (bogen, zahlen) = (w.b(X), rechne());
    let zu = w.schliesse(NEU, false).unwrap();
    assert!(zu.stand == BEENDET && zu.abschluss.am > 0);
    assert_eq!((w.b(X), rechne()), (bogen, zahlen), "der Abschluss ändert nichts am Bogen");
    let fest = w.feste(X);
    assert_eq!((fest.len(), fest[0].name.as_str(), fest[0].kampagne.as_str(), fest[0].kampagnenname.as_str()), (1, "Glockenjagd", NEU, "Glockenjagd"));
    // Zweiter Klick, und ein zweiter PC, der vom ersten noch nichts weiß.
    assert_eq!(w.schliesse(NEU, true).unwrap(), zu);
    let mut offen = zu.clone();
    (offen.stand, offen.abschluss) = ("laeuft".into(), Default::default());
    std::fs::write(w.ordner().pfad(&id(NEU)), serde_json::to_string(&offen).unwrap()).unwrap();
    w.schliesse(NEU, false).unwrap();
    assert_eq!(w.feste(X).len(), 1);
    // Wieder öffnen behält die Fassung, ein neuer Abschluss legt eine dazu.
    let offen = oeffne_wieder(&w.daten, &id(NEU), S).unwrap();
    assert_eq!((offen.stand.as_str(), offen.abschluss.am, offen.plaetze.clone(), offen.regeln.clone()), ("laeuft", 0, zu.plaetze.clone(), zu.regeln.clone()));
    assert_eq!(w.feste(X).len(), 1);
    w.schliesse(NEU, false).unwrap();
    assert_eq!(w.feste(X).len(), 2);
}

#[test]
fn scheitert_einer_bleibt_die_kampagne_offen() {
    let w = Welt::neu();
    w.aendere(ALT, |k| k.plaetze[1].name = "Der Zweite".into());
    std::fs::write(w.boegen().pfad(&id(Y)), b"abgerissen").unwrap();
    assert!(abschlussvorschau(&w.daten, &id(ALT)).unwrap().boegen[1].unlesbar);
    let grund = w.schliesse(ALT, true).unwrap_err().to_string();
    assert!(grund.contains("Der Zweite"), "{grund}");
    assert_eq!((w.k(ALT).stand.as_str(), w.k(ALT).abschluss.am, w.feste(X).len()), ("laeuft", 0, 0));
}

#[test]
fn die_vorschau_nennt_alles_offene() {
    let w = Welt::neu();
    w.aendere(ALT, |k| {
        k.quests = [("q1", "offen"), ("q2", "laeuft"), ("q3", "erledigt"), ("q4", "gescheitert")].map(|(q, s)| Quest { id: q.into(), stand: s.into(), ..Default::default() }).into();
        k.ereignisse = vec![Ereignis { id: "e1".into(), ..Default::default() }, Ereignis { id: "e2".into(), wohin: "welt/rose".into(), ..Default::default() }, Ereignis { id: "e3".into(), weg: 5, ..Default::default() }];
    });
    let v = abschlussvorschau(&w.daten, &id(ALT)).unwrap();
    assert_eq!((v.quests, v.ereignisse), (vec!["q1".to_string(), "q2".into()], vec!["e1".to_string()]));
    assert_eq!(v.boegen.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["Alva", "Bero"]);
    assert!(v.boegen.iter().all(|b| b.zuletzt > 0));
}

#[test]
fn auf_dem_friedhof_steht_wer_hier_fiel_und_sonst_niemand() {
    let w = Welt::neu();
    w.faellt(X);
    // Bero wechselt erst und fällt dann in der anderen Kampagne.
    w.setze(NEU, "p1", Some(Y), true).unwrap();
    w.faellt(Y);
    w.schliesse(ALT, false).unwrap();
    for konto in [A, B] {
        assert!(w.sicht(konto, ALT).unwrap().friedhof.is_none(), "ohne Ja erfährt es niemand");
        assert!(!serde_json::to_string(&w.sicht(konto, ALT).unwrap()).unwrap().contains("friedhof"));
    }
    w.aendere(ALT, |k| k.abschluss.friedhof = true);
    let akten = Weltordner::neu(&w.daten).unwrap().lies().unwrap().akten;
    let alva = akten.iter().find(|a| a.bogen == X).unwrap().id.clone();
    // Auch der frühere Mitspieler sieht ihn.
    for konto in [A, B] {
        assert_eq!(w.sicht(konto, ALT).unwrap().friedhof.unwrap().graeber, [alva.clone()], "{konto}");
    }
    let doppelt = Akte { stand: GEFALLEN.into(), kampagnen: vec![Verweis { id: ALT.into(), ..Default::default() }, Verweis { id: NEU.into(), ..Default::default() }], id: "z".into(), ..Default::default() };
    assert!(friedhof(&w.k(ALT), &[doppelt]).unwrap().graeber.is_empty());
    oeffne_wieder(&w.daten, &id(ALT), S).unwrap();
    assert!(w.sicht(A, ALT).unwrap().friedhof.is_none());
}

#[test]
fn ein_verborgener_beitrag_bleibt_auch_dem_frueheren_verborgen() {
    let w = Welt::neu();
    let da = w.b(Y);
    let mut neu = da.clone();
    neu.blog = vec![crate::bogen::Beitrag { id: "x1".into(), kampagne: ALT.into(), titel: "Brief".into(), am: 5, ..Default::default() }];
    w.boegen().speichere(Some(&da), &neu, S).unwrap();
    w.setze(ALT, "p1", None, false).unwrap();
    let brief = |s: Sicht| s.blogs.iter().flat_map(|b: &Blogsicht| &b.beitraege).count();
    assert_eq!(brief(w.sicht(A, ALT).unwrap()), 1);
    let da = w.b(Y);
    let mut neu = da.clone();
    neu.blog[0].verdeckt = true;
    w.boegen().speichere(Some(&da), &neu, S).unwrap();
    assert_eq!(brief(w.sicht(A, ALT).unwrap()), 0);
}

#[test]
fn heutige_plaetze_bleiben_wie_sie_sind() {
    let w = Welt::neu();
    // Plätze aus älteren Apps haben oft keinen Vermerk, der den Wunsch nennt.
    for (k, b) in [(ALT, X), (ALT, Y)] {
        let da = w.b(b);
        let mut roh = da.clone();
        roh.buch.insert("kampagnen".into(), Vermerk { am: 7, von: da.besitzer.clone(), geraet: "sp".into(), ..Default::default() });
        std::fs::write(w.boegen().pfad(&id(b)), roh.als_text()).unwrap();
        assert!(w.k(k).platz_von(b).is_some());
    }
    let vorher = (w.k(ALT), w.b(X), w.b(Y));
    assert!(!w.daten.ordne_plaetze(ALLES, S).unwrap().etwas());
    assert_eq!((w.k(ALT), w.b(X), w.b(Y)), vorher);
}
