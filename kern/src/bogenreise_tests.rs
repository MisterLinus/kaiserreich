//! Bögen auf Reisen: nichts geht verloren, nichts Verdecktes geht mit.
//! Alle Namen und Regeln sind erfunden.

use super::*;
use crate::bogen::{Faehigkeit, Gegenstand};
use crate::regelwerk::{Eintrag, Entwurf};
use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

/// Der Dienst, nachgebaut im Speicher. Auf Wunsch reißt die Verbindung ab,
/// vor oder nach dem Schreiben.
#[derive(Default)]
struct Dienst {
    staende: RefCell<BTreeMap<String, Stand>>,
    bilder: RefCell<BTreeMap<String, String>>,
    zufall: Cell<u64>,
    /// Von hundert Rufen so viele brechen ab.
    abbruch: Cell<u64>,
}

impl Dienst {
    fn wuerfle(&self, bis: u64) -> u64 {
        // Ein einfacher Zufallsgenerator, damit ein Lauf sich wiederholen lässt.
        let mut x = self.zufall.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.zufall.set(x);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (x ^ (x >> 31)) % bis
    }
    fn reisst(&self) -> Ergebnis<()> {
        if self.wuerfle(100) < self.abbruch.get() { Err(Fehler::ServerWeg { grund: "abgerissen".into() }) } else { Ok(()) }
    }
    fn liste(&self) -> BTreeMap<String, Zeile> {
        self.staende.borrow().iter().map(|(n, s)| (n.clone(), Zeile { fassung: s.fassung, weg: s.weg, spielleitung: s.spielleitung })).collect()
    }
}

struct Seite<'a>(&'a Dienst, bool);

impl Fach for Seite<'_> {
    fn hole(&self, name: &str) -> Ergebnis<Option<Stand>> {
        self.0.reisst()?;
        Ok(self.0.staende.borrow().get(name).cloned())
    }
    fn schreibe(&self, name: &str, basis: u64, daten: Option<&str>) -> Ergebnis<Option<u64>> {
        self.0.reisst()?;
        let da = self.0.staende.borrow().get(name).map_or(0, |s| s.fassung);
        if da != basis {
            return Ok(None);
        }
        let neu = Stand { fassung: da + 1, weg: daten.is_none(), spielleitung: self.1, daten: daten.unwrap_or_default().into() };
        self.0.staende.borrow_mut().insert(name.into(), neu);
        self.0.reisst()?;
        Ok(Some(da + 1))
    }
    fn hole_bild(&self, name: &str, bild: &str) -> Ergebnis<Option<String>> {
        Ok(self.0.bilder.borrow().get(&format!("{name}/{bild}")).cloned())
    }
    fn schreibe_bild(&self, name: &str, bild: &str, daten: &str) -> Ergebnis<()> {
        self.0.bilder.borrow_mut().insert(format!("{name}/{bild}"), daten.into());
        Ok(())
    }
}

struct Geraet {
    _tmp: tempfile::TempDir,
    daten: Datenordner,
    spielleitung: bool,
    name: String,
    wache: Wache,
    sieht: RefCell<BTreeSet<String>>,
}

impl Geraet {
    fn neu(name: &str, spielleitung: bool) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let wache = Wache::neu(Arc::default(), Arc::new(AtomicU64::new(0)));
        Self { _tmp: tmp, daten, spielleitung, name: name.into(), wache, sieht: RefCell::default() }
    }
    fn ordner(&self) -> Bogenordner {
        Bogenordner::neu(&self.daten).unwrap()
    }
    fn wer(&self) -> &str {
        if self.spielleitung { "spielleitung" } else { KONTO }
    }
    fn aendere(&self, id: &Kennung, tu: impl FnOnce(&mut Bogen)) -> Bogen {
        let alt = self.ordner().lies(id).unwrap();
        let mut neu = alt.clone();
        tu(&mut neu);
        if self.spielleitung {
            gib_frei(&Regelordner::neu(&self.daten).unwrap().lies().unwrap(), Some(&alt), &mut neu);
            merke_leitung(Some(&alt), &mut neu);
        }
        self.ordner().speichere(Some(&alt), &neu, Schreiber { wer: self.wer(), geraet: &self.name }).unwrap()
    }
    fn lege_an(&self, name: &str, besitzer: &str) -> Kennung {
        let mut b = Bogen::neu(name);
        b.besitzer = besitzer.into();
        self.ordner().speichere(None, &b, Schreiber { wer: self.wer(), geraet: &self.name }).unwrap().id
    }
    fn gleiche_konto_ab(&self, d: &Dienst, konto: &str) -> Ergebnis<Ergebnisse> {
        let (fach, konto, schluessel) = (Seite(d, self.spielleitung), Kennung::parse(konto).unwrap(), schluessel());
        Reise { daten: &self.daten, konto: &konto, schluessel: &schluessel, spielleitung: self.spielleitung, geraet: &self.name, wache: &self.wache, fach: &fach, sieht: &|a| self.sieht.borrow().contains(a) }.gleiche_ab(&d.liste())
    }
    fn gleiche_ab(&self, d: &Dienst) -> Ergebnisse {
        let e = self.gleiche_konto_ab(d, KONTO).unwrap();
        assert!(e.probleme.is_empty(), "{:?}", e.probleme);
        e
    }
    fn hat(&self, id: &Kennung) -> bool {
        self.ordner().pfad(id).is_file()
    }
}

const KONTO: &str = "konto00000001";
const ANDERES: &str = "konto00000002";

fn schluessel() -> Schluessel {
    Schluessel::aus(&[7; 32]).unwrap()
}

fn kunst(id: &str, text: &str, verdeckt: bool) -> Faehigkeit {
    Faehigkeit { id: id.into(), art: "eigen".into(), name: text.into(), verdeckt, ..Default::default() }
}

fn ruhig(d: &Dienst, geraete: &[&Geraet]) {
    for _ in 0..6 {
        if !geraete.iter().map(|g| g.gleiche_ab(d).etwas()).fold(false, |a, b| a | b) {
            return;
        }
    }
    panic!("der Abgleich kommt nicht zur Ruhe");
}

/// Alles Lesbare, was der Spieler oder der Dienst hat.
fn sichtbar(d: &Dienst, spieler: &Geraet) -> String {
    fn alles(o: &std::path::Path, aus: &mut String) {
        for e in std::fs::read_dir(o).into_iter().flatten().flatten() {
            if e.path().is_dir() { alles(&e.path(), aus) } else { aus.push_str(&String::from_utf8_lossy(&std::fs::read(e.path()).unwrap())) }
        }
    }
    let mut aus = String::new();
    alles(&spieler.daten.wurzel, &mut aus);
    for (name, s) in d.staende.borrow().iter().filter(|(_, s)| !s.weg) {
        let z = Wer::Spieler(Kennung::parse(KONTO).unwrap()).zweck(&format!("bogen-{name}"));
        aus.push_str(&String::from_utf8(krypto::entsiegle(&schluessel(), &aus_hex(&s.daten).unwrap(), &z).unwrap()).unwrap());
        assert!(!s.daten.contains('{'), "beim Dienst liegt nur Verschlossenes");
    }
    aus
}

#[test]
fn hin_und_zurueck_mit_bild() {
    let (d, sl, sp) = (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let id = sl.lege_an("Tinka", KONTO);
    let bild = sl.ordner().lege_bild(&id, &[0xFF, 0xD8, 0xFF, 1]).unwrap();
    sl.aendere(&id, |b| b.bild = bild.clone());
    sl.gleiche_ab(&d);
    assert!(sp.gleiche_ab(&d).hier.contains(id.als_str()));
    assert_eq!(sp.ordner().lies(&id).unwrap(), sl.ordner().lies(&id).unwrap());
    assert!(sp.ordner().bildpfad(&id, &bild).is_some(), "das Bild kommt mit");
    sp.aendere(&id, |b| b.faehigkeiten.push(kunst("f1", "Hüpfen", false)));
    sl.aendere(&id, |b| b.faehigkeiten.push(kunst("f2", "Pfeifen", false)));
    ruhig(&d, &[&sp, &sl]);
    assert_eq!(sl.ordner().lies(&id).unwrap().faehigkeiten.len(), 2);
    assert_eq!(sp.ordner().lies(&id).unwrap(), sl.ordner().lies(&id).unwrap());
    let verlauf = sl.ordner().verlauf(&id);
    assert!(verlauf.iter().any(|a| a.wer == KONTO && a.ort.contains("f1")), "im Verlauf steht der Spieler");
}

#[test]
fn verdecktes_bleibt_bei_der_spielleitung() {
    let (d, sl, sp) = (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let id = sl.lege_an("Tinka", KONTO);
    sl.aendere(&id, |b| {
        b.faehigkeiten = vec![kunst("offen", "Hüpfen", false), kunst("geheimid", "SCHATTENWORT", true)];
        b.gegenstaende.push(Gegenstand { id: "geheimding".into(), name: "SCHATTENWORT".into(), verdeckt: true, ..Default::default() });
    });
    sl.aendere(&id, |b| b.faehigkeiten[1].text = "SCHATTENWORT noch einmal".into());
    ruhig(&d, &[&sl, &sp]);
    for wort in ["SCHATTENWORT", "geheimid", "geheimding", "verdeckt"] {
        assert!(!sichtbar(&d, &sp).contains(wort), "{wort}");
    }
    // Was er schon hat, verschwindet, auch wenn er es gerade ändert.
    sl.aendere(&id, |b| (b.faehigkeiten[0].verdeckt, b.faehigkeiten[0].name) = (true, "SCHATTENWORT".into()));
    sp.aendere(&id, |b| b.faehigkeiten[0].text = "Ich ändere das noch".into());
    ruhig(&d, &[&sp, &sl]);
    assert!(sp.ordner().lies(&id).unwrap().faehigkeiten.is_empty());
    let bei_sl = sl.ordner().lies(&id).unwrap();
    assert_eq!(bei_sl.faehigkeiten.iter().map(|f| (f.id.as_str(), f.verdeckt, f.name.as_str())).collect::<Vec<_>>(), [("offen", true, "SCHATTENWORT"), ("geheimid", true, "SCHATTENWORT")]);
    assert!(!sichtbar(&d, &sp).contains("SCHATTENWORT"));
    // Und kommt wieder, sobald die Spielleitung es zeigt.
    sl.aendere(&id, |b| (b.faehigkeiten[0].verdeckt, b.faehigkeiten[0].name) = (false, "Hüpfen".into()));
    ruhig(&d, &[&sl, &sp]);
    assert_eq!(sp.ordner().lies(&id).unwrap().faehigkeiten[0].name, "Hüpfen");
}

#[test]
fn fremde_boegen_lassen_sich_nicht_unterschieben() {
    let (d, sl, sp) = (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let id = sl.lege_an("Gehört jemand anderem", ANDERES);
    // Der Spieler baut einen Bogen mit derselben Kennung und schickt ihn hoch.
    let mut falsch = Bogen::neu("Untergeschoben");
    (falsch.id, falsch.besitzer) = (id.clone(), KONTO.into());
    sp.ordner().speichere(None, &falsch, Schreiber { wer: KONTO, geraet: &sp.name }).unwrap();
    sp.gleiche_ab(&d);
    sl.gleiche_ab(&d);
    assert_eq!(sl.ordner().lies(&id).unwrap().name, "Gehört jemand anderem");
    assert!(d.staende.borrow()[id.als_str()].weg);
    // Und er kann auch keinen eigenen verschenken.
    let eigener = sp.lege_an("Meiner", KONTO);
    ruhig(&d, &[&sp, &sl]);
    sp.aendere(&eigener, |b| b.name = "Umbenannt".into());
    let mut b = sp.ordner().lies(&eigener).unwrap();
    b.besitzer = "spielleitung".into();
    let z = Wer::Spieler(Kennung::parse(KONTO).unwrap()).zweck(&format!("bogen-{eigener}"));
    let da = d.staende.borrow()[eigener.als_str()].fassung;
    Seite(&d, false).schreibe(eigener.als_str(), da, Some(&hex(&krypto::versiegle(&schluessel(), b.als_text().as_bytes(), &z)))).unwrap();
    sl.gleiche_ab(&d);
    let hier = sl.ordner().lies(&eigener).unwrap();
    assert_eq!((hier.name.as_str(), hier.besitzer.as_str()), ("Umbenannt", KONTO));
}

#[test]
fn wegwerfen_umhaengen_und_zurueckholen() {
    let (d, sl, sp) = (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let id = sp.lege_an("Tinka", KONTO);
    ruhig(&d, &[&sp, &sl]);
    assert!(sl.hat(&id));
    // Verschwindet die Datei von selbst, kommt sie wieder.
    std::fs::remove_dir_all(sl.ordner().pfad(&id).parent().unwrap()).unwrap();
    ruhig(&d, &[&sl, &sp]);
    assert!(sl.hat(&id) && sp.hat(&id));
    // Der Spieler wirft weg: bei der Spielleitung liegt er im Papierkorb.
    sp.ordner().wirf_weg(&id).unwrap();
    sp.daten.merke_weggeworfen(&id).unwrap();
    ruhig(&d, &[&sp, &sl]);
    assert!(!sl.hat(&id) && !sp.hat(&id));
    let korb = papierkorb::Papierkorb::neu(&sl.daten.wurzel);
    korb.stelle_wieder_her(&korb.eintraege()[0].id).unwrap();
    ruhig(&d, &[&sl, &sp]);
    assert!(sl.hat(&id) && sp.hat(&id), "zurückgeholt gilt für beide");
    // Umgehängt: Beim alten Spieler ist er weg, hier nicht.
    sl.aendere(&id, |b| b.besitzer = ANDERES.into());
    ruhig(&d, &[&sl, &sp]);
    assert!(sl.hat(&id) && !sp.hat(&id));
    // Ein zweites Gerät der Spielleitung weiß noch nichts davon und wirft ihn nicht weg.
    let zweites = Geraet::neu("geraetsl2", true);
    let mut alt = sl.ordner().lies(&id).unwrap();
    alt.besitzer = KONTO.into();
    zweites.ordner().schreibe(&zweites.ordner().pfad(&id), &alt).unwrap();
    ruhig(&d, &[&zweites]);
    assert!(zweites.hat(&id));
}

#[test]
fn regeln_ohne_geheimes_und_ohne_nicht_waehlbares() {
    let (d, sl, sp) = (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let e = |id: &str, tu: fn(&mut Eintrag)| {
        let mut e = Eintrag { id: id.into(), liste: "kampfkunst".into(), name: format!("Name {id}"), offen: vec!["INTERN".into()], ..Default::default() };
        tu(&mut e);
        e
    };
    let entwurf = Entwurf {
        notiz: "INTERN".into(),
        eintraege: vec![e("offen", |_| {}), e("schatten", |e| e.verdeckt = true), e("kampagne", |e| e.nicht_waehlbar = true), e("gegeben", |e| {
            e.nicht_waehlbar = true;
            e.wirkungen = vec![serde_json::from_value(serde_json::json!({ "ziel": "vorrat", "art": "plus", "wert": "1" })).unwrap()];
        }), e("vorrat", |e| (e.liste, e.nicht_waehlbar) = ("vorrat".into(), true)), e("vorrat2", |e| (e.liste, e.nicht_waehlbar) = ("vorrat".into(), true))],
        ..Default::default()
    };
    let o = Regelordner::neu(&sl.daten).unwrap();
    let stand = o.pruefe(&entwurf).unwrap().stand;
    o.uebernimm(&entwurf, &stand, Schreiber { wer: "spielleitung", geraet: "geraetsl1" }).unwrap();
    let id = sl.lege_an("Tinka", KONTO);
    sl.aendere(&id, |b| b.faehigkeiten.push(Faehigkeit { vorlage: "gegeben".into(), ..kunst("f1", "", false) }));
    ruhig(&d, &[&sl, &sp]);
    let da: Vec<String> = Regelordner::neu(&sp.daten).unwrap().lies().unwrap().eintraege.into_iter().map(|e| e.id).collect();
    // Sein Vorrat kommt mit, der andere nicht.
    assert_eq!(da, ["offen", "gegeben", "vorrat"]);
    for wort in ["schatten", "kampagne\"", "INTERN"] {
        assert!(!sichtbar(&d, &sp).contains(wort), "{wort}");
    }
}

/// B2: Drei Geräte ändern gleichzeitig, dazwischen reißt die Verbindung ab.
#[test]
fn aenderungen_mit_abbruechen_verlieren_keine_zeile() {
    simuliere(0..2, 80);
}

#[test]
#[ignore = "dauert zwei Minuten, vor jeder Testversion von Hand"]
fn tausend_aenderungen_mit_abbruechen() {
    simuliere(0..4, 250);
}

fn simuliere(saaten: std::ops::Range<u64>, schritte: usize) {
    for saat in saaten {
        let d = Dienst::default();
        d.zufall.set(saat * 7919 + 1);
        let geraete = [Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false), Geraet::neu("geraetsp2", false)];
        let id = geraete[0].lege_an("Tinka", KONTO);
        ruhig(&d, &geraete.iter().collect::<Vec<_>>());
        d.abbruch.set(15);
        let (mut soll, mut geheim) = (BTreeSet::new(), BTreeSet::new());
        for n in 0..schritte {
            let g = &geraete[d.wuerfle(3) as usize];
            let zeile = format!("z{n}");
            let verdeckt = g.spielleitung && d.wuerfle(4) == 0;
            g.aendere(&id, |b| {
                let platz = d.wuerfle(b.faehigkeiten.len() as u64 + 1) as usize;
                b.faehigkeiten.insert(platz, kunst(&zeile, if verdeckt { "SCHATTENWORT" } else { "x" }, verdeckt));
                if let Some(f) = b.faehigkeiten.get_mut(platz / 2).filter(|f| !f.verdeckt) {
                    f.text = format!("geändert {n}");
                }
            });
            if verdeckt { &mut geheim } else { &mut soll }.insert(zeile);
            if d.wuerfle(2) == 0 {
                let _ = geraete[d.wuerfle(3) as usize].gleiche_konto_ab(&d, KONTO);
            }
        }
        d.abbruch.set(0);
        ruhig(&d, &geraete.iter().collect::<Vec<_>>());
        let zeilen = |g: &Geraet| g.ordner().lies(&id).unwrap().faehigkeiten.into_iter().map(|f| f.id).collect::<BTreeSet<_>>();
        assert_eq!(zeilen(&geraete[1]), soll, "Saat {saat}");
        assert_eq!(zeilen(&geraete[2]), soll, "Saat {saat}");
        assert_eq!(zeilen(&geraete[0]), soll.union(&geheim).cloned().collect(), "Saat {saat}");
        assert_eq!(fuer_spieler(&geraete[0].ordner().lies(&id).unwrap(), None).faehigkeiten, geraete[1].ordner().lies(&id).unwrap().faehigkeiten, "Saat {saat}");
        assert!(!sichtbar(&d, &geraete[1]).contains("SCHATTENWORT"));
    }
}

// ---------- Angriffe: was ein Spieler mit selbst gebauten Daten versuchen kann ----------
mod angriff {
    use super::*;
    use crate::bogen::{Abweichung, Aufstieg, Kampagnenwert, Seite as Blatt, Stufe, Verbrauch, Wahl};

    const W: &str = "SCHATTENWORT";
    fn paar() -> (Dienst, Geraet, Geraet) {
        (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false))
    }
    fn seite(id: &str, verdeckt: bool, stufen: Vec<Stufe>) -> Blatt {
        Blatt { id: id.into(), art: "pfad".into(), titel: "Pfad".into(), verdeckt, stufen, ..Default::default() }
    }
    fn stufe(id: &str, titel: &str) -> Stufe {
        Stufe { id: id.into(), titel: titel.into(), ..Default::default() }
    }
    fn regel(sl: &Geraet, eintraege: Vec<Eintrag>) {
        let o = Regelordner::neu(&sl.daten).unwrap();
        let e = Entwurf { eintraege, ..Default::default() };
        let stand = o.pruefe(&e).unwrap().stand;
        o.uebernimm(&e, &stand, Schreiber { wer: "spielleitung", geraet: "geraetsl1" }).unwrap();
    }

    #[test]
    fn a01_ueberall_verdecktes() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        let bild = sl.ordner().lege_bild(&id, &[0xFF, 0xD8, 0xFF, 9]).unwrap();
        sl.aendere(&id, |b| {
            b.wahl.push(Wahl { id: "geheim1".into(), name: W.into(), verdeckt: true, ..Default::default() });
            b.abweichungen.push(Abweichung { id: "geheim2".into(), grund: W.into(), verdeckt: true, ..Default::default() });
            b.kampagnenwerte.push(Kampagnenwert { id: "geheim3".into(), text: W.into(), verdeckt: true, ..Default::default() });
            b.aufstiege.push(Aufstieg { id: "stufe-2".into(), level: 2, weg: vec![Wahl { id: "geheim4".into(), name: W.into(), verdeckt: true, ..Default::default() }], ..Default::default() });
            b.seiten = vec![
                seite("geheim5", true, vec![stufe("geheim6", W)]),
                seite("offen", false, vec![Stufe { faehigkeiten: vec![kunst("geheim7", W, true)], ..stufe("s", "ok") }]),
            ];
            b.gegenstaende = vec![
                Gegenstand { id: "geheim8".into(), name: W.into(), bild: bild.clone(), verdeckt: true, ..Default::default() },
                Gegenstand { id: "ding".into(), wirkung: vec![Abweichung { id: "geheim9".into(), grund: W.into(), verdeckt: true, ..Default::default() }], ..Default::default() },
            ];
            b.regeln.kampagne = W.into();
            b.regeln.verdeckt = true;
        });
        ruhig(&d, &[&sl, &sp]);
        let s = sichtbar(&d, &sp);
        assert!(!s.contains(W) && !s.contains("geheim") && !s.contains(&bild), "{s}");
        assert!(d.bilder.borrow().is_empty());
    }

    #[test]
    fn a02_ersetzt_nach_dem_loeschen_einer_verdeckten_seite() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        let vorher = sl.aendere(&id, |b| b.seiten = vec![seite("geheimseite", true, vec![stufe("geheimstufe", "a")])]);
        // Zwei Geräte der Spielleitung ändern die innere Stufe zugleich.
        let sl2 = Geraet::neu("geraetsl2", true);
        sl2.ordner().schreibe(&sl2.ordner().pfad(&id), &vorher).unwrap();
        sl.aendere(&id, |b| b.seiten[0].stufen[0].titel = format!("{W} eins"));
        sl2.aendere(&id, |b| b.seiten[0].stufen[0].titel = format!("{W} zwei"));
        let v = bogen::vereine(&sl.ordner().lies(&id).unwrap(), &sl2.ordner().lies(&id).unwrap()).unwrap();
        assert!(!v.ersetzt.is_empty());
        sl.ordner().schreibe(&sl.ordner().pfad(&id), &v).unwrap();
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains(W), "solange die Seite verdeckt da ist");
        sl.aendere(&id, |b| b.seiten.clear());
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains(W), "LECK: {:?}", sp.ordner().lies(&id).unwrap().ersetzt);
    }

    #[test]
    fn a03_buch_nach_dem_loeschen_einer_verdeckten_zeile() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        sl.aendere(&id, |b| b.faehigkeiten.push(kunst("geheimid", W, true)));
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains("geheimid"));
        sl.aendere(&id, |b| b.faehigkeiten.clear());
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains("geheimid"), "LECK: {:?}", sp.ordner().lies(&id).unwrap().buch);
    }

    #[test]
    fn a04_verbrauch_einer_verdeckten_faehigkeit() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        sl.aendere(&id, |b| b.faehigkeiten.push(kunst("geheimid", W, true)));
        sl.aendere(&id, |b| b.verbraucht.push(Verbrauch { id: "geheimid@kampf".into(), faehigkeit: "geheimid".into(), anzahl: 2, je: "kampf".into(), ..Default::default() }));
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains("geheimid"), "LECK: {:?}", sp.ordner().lies(&id).unwrap().verbraucht);
    }

    /// Pinnt die Spielleitung eine geheime Seite an, verrät auch der Baustein sie nicht (0.6.7).
    #[test]
    fn a04b_baustein_einer_verdeckten_seite() {
        use crate::bogen::Baustein;
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        let stein = |id: &str| Baustein { id: id.into(), ort: "links".into(), ..Default::default() };
        sl.aendere(&id, |b| {
            b.seiten = vec![seite("geheimid", true, vec![]), seite("offenid", false, vec![])];
            b.bausteine = vec![stein("proben"), stein("seite:geheimid"), stein("seite:offenid")];
        });
        ruhig(&d, &[&sl, &sp]);
        let da = sichtbar(&d, &sp);
        assert!(!da.contains("geheimid"), "LECK: {:?}", da.match_indices("geheimid").map(|(i, _)| da[i.saturating_sub(120)..i + 20].to_string()).collect::<Vec<_>>());
        // Stellt der Spieler um, bleibt der geheime Baustein bei der Spielleitung stehen.
        sp.aendere(&id, |b| b.bausteine.reverse());
        ruhig(&d, &[&sp, &sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains("geheimid"));
        let da: Vec<String> = sl.ordner().lies(&id).unwrap().bausteine.into_iter().map(|b| b.id).collect();
        assert!(da.contains(&"seite:geheimid".to_string()) && da.iter().position(|x| x == "seite:offenid") < da.iter().position(|x| x == "proben"), "{da:?}");
    }

    #[test]
    fn a05_spieler_erraet_regelkennungen() {
        let (d, sl, sp) = paar();
        let e = |id: &str, name: &str| Eintrag { id: id.into(), liste: "kampfkunst".into(), name: name.into(), ..Default::default() };
        regel(&sl, vec![e("offen", "Offen"), Eintrag { nicht_waehlbar: true, ..e("kampagnenkunst", W) }, Eintrag { verdeckt: true, ..e("schatten", "GANZGEHEIM") }]);
        let id = sp.lege_an("Tinka", KONTO);
        ruhig(&d, &[&sp, &sl]);
        assert!(!sichtbar(&d, &sp).contains(W));
        sp.aendere(&id, |b| b.wahl = vec![Wahl { id: "a".into(), text: "kampagnenkunst".into(), ..Default::default() }, Wahl { id: "b".into(), text: "schatten".into(), ..Default::default() }]);
        ruhig(&d, &[&sp, &sl]);
        assert!(!sichtbar(&d, &sp).contains("GANZGEHEIM"));
        assert!(!sichtbar(&d, &sp).contains(W), "LECK: nicht wählbarer Eintrag durch Freitext");
    }

    #[test]
    fn a06_selbstgebautes_buch_fragt_nach_verdecktem() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        sl.aendere(&id, |b| b.kampagnenwerte.push(Kampagnenwert { id: "ruf".into(), text: W.into(), verdeckt: true, ..Default::default() }));
        ruhig(&d, &[&sl, &sp]);
        let mut b = sp.ordner().lies(&id).unwrap();
        for ort in ["kampagnenwerte/=ruf", "kampagnenwerte/=gibtsnicht"] {
            b.buch.insert(ort.into(), Vermerk { am: 1, geraet: "erfunden".into(), weg: true, ..Default::default() });
        }
        sp.ordner().schreibe(&sp.ordner().pfad(&id), &b).unwrap();
        for _ in 0..3 {
            sp.gleiche_ab(&d);
            sl.gleiche_ab(&d);
        }
        sp.gleiche_ab(&d);
        let b = sp.ordner().lies(&id).unwrap();
        assert!(b.buch["kampagnenwerte/=ruf"] == b.buch["kampagnenwerte/=gibtsnicht"], "LECK: {:?} gegen {:?}", b.buch["kampagnenwerte/=ruf"], b.buch["kampagnenwerte/=gibtsnicht"]);
    }

    #[test]
    fn a07_verdeckt_geht_im_zugleich_zweier_geraete_verloren() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        let vorher = sl.aendere(&id, |b| b.seiten = vec![seite("s", false, vec![stufe("t", "bekannt")])]);
        ruhig(&d, &[&sl, &sp]);
        let sl2 = Geraet::neu("geraetsl2", true);
        sl2.ordner().schreibe(&sl2.ordner().pfad(&id), &vorher).unwrap();
        sl.aendere(&id, |b| { b.seiten[0].verdeckt = true; b.seiten[0].stufen.push(stufe("u", W)); });
        std::thread::sleep(std::time::Duration::from_millis(5));
        sl2.aendere(&id, |b| b.seiten[0].titel = "Pfad neu".into());
        let v = bogen::vereine(&sl.ordner().lies(&id).unwrap(), &sl2.ordner().lies(&id).unwrap()).unwrap();
        sl.ordner().schreibe(&sl.ordner().pfad(&id), &v).unwrap();
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains(W), "LECK: Seite ist nach dem Vereinen offen");
    }

    #[test]
    fn a08_vertauschte_pakete() {
        let (d, sl, sp) = paar();
        let (a, b) = (sl.lege_an("Anna", KONTO), sl.lege_an("Bert", KONTO));
        regel(&sl, vec![Eintrag { id: "x".into(), liste: "volk".into(), name: "X".into(), ..Default::default() }]);
        sl.gleiche_ab(&d);
        let (sa, sb, sr) = { let s = d.staende.borrow(); (s[a.als_str()].daten.clone(), s[b.als_str()].daten.clone(), s[REGELN].daten.clone()) };
        d.staende.borrow_mut().get_mut(a.als_str()).unwrap().daten = sb;
        d.staende.borrow_mut().get_mut(b.als_str()).unwrap().daten = sr;
        d.staende.borrow_mut().get_mut(REGELN).unwrap().daten = sa;
        let e = sp.gleiche_konto_ab(&d, KONTO).unwrap();
        assert_eq!(e.probleme.len(), 3, "{:?}", e.probleme);
        assert!(!sp.hat(&a) && !sp.hat(&b));
        // Selbst mit demselben Schlüssel öffnet ein anderes Konto nichts.
        let (d, sl, sp) = paar();
        let c = sl.lege_an("Cora", KONTO);
        sl.gleiche_ab(&d);
        let e = sp.gleiche_konto_ab(&d, ANDERES).unwrap();
        assert!(e.probleme.contains_key(c.als_str()) && !sp.hat(&c));
    }

    #[test]
    fn a09_verweise_offener_regeln_auf_verdeckte() {
        let (d, sl, sp) = paar();
        let e = |id: &str| Eintrag { id: id.into(), liste: "kampfkunst".into(), name: id.into(), ..Default::default() };
        regel(&sl, vec![Eintrag { schliesst_aus: vec!["schattenid".into()], ..e("offen") }, Eintrag { verdeckt: true, ..e("schattenid") }]);
        sl.lege_an("Tinka", KONTO);
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains("schattenid"), "LECK: Verweis nennt die Kennung");
    }

    #[test]
    fn a10_untergeschobenes_bild_und_namen() {
        let (d, sl, sp) = paar();
        let (meiner, fremder) = (sl.lege_an("Meiner", KONTO), sl.lege_an("Fremder", ANDERES));
        let bild = sl.ordner().lege_bild(&fremder, &[0xFF, 0xD8, 0xFF, 7]).unwrap();
        ruhig(&d, &[&sl, &sp]);
        for name in [bild.clone(), format!("../{fremder}/{bild}"), "../../konten.toml".into(), "bogen.json".into()] {
            sp.aendere(&meiner, |b| b.bild = name);
            ruhig(&d, &[&sp, &sl]);
            assert!(d.bilder.borrow().is_empty());
        }
    }

    /// Die Kennung steht als Verweis in einem offenen Eintrag; damit holt er sich den ganzen.
    #[test]
    fn a11_kette_verweis_dann_freitext() {
        let (d, sl, sp) = paar();
        let e = |id: &str, name: &str| Eintrag { id: id.into(), liste: "kampfkunst".into(), name: name.into(), ..Default::default() };
        regel(&sl, vec![Eintrag { schliesst_aus: vec!["kampfkunst-0a1b2c3d4e".into()], ..e("offen", "Offen") }, Eintrag { nicht_waehlbar: true, text: W.into(), ..e("kampfkunst-0a1b2c3d4e", "Zu") }]);
        let id = sp.lege_an("Tinka", KONTO);
        ruhig(&d, &[&sp, &sl]);
        let r = Regelordner::neu(&sp.daten).unwrap().lies().unwrap();
        assert_eq!(r.eintraege.len(), 1);
        assert!(r.eintraege[0].schliesst_aus.is_empty(), "der Verweis verrät die Kennung nicht mehr");
        // Selbst wenn er sie errät, in jedem Feld, das auf Regeln verweist.
        sp.aendere(&id, |b| {
            b.titel = "kampfkunst-0a1b2c3d4e".into();
            b.wahl.push(Wahl { id: "w".into(), art: "kampfkunst".into(), vorlage: "kampfkunst-0a1b2c3d4e".into(), ..Default::default() });
            b.freigaben.push(Freigabe { id: "kampfkunst-0a1b2c3d4e".into(), ..Default::default() });
        });
        ruhig(&d, &[&sp, &sl]);
        assert!(!sichtbar(&d, &sp).contains(W), "LECK: Kette geht");
    }

    #[test]
    fn a12_verdeckte_regel_bleibt_auch_im_eigenen_bogen_weg() {
        let (d, sl, sp) = paar();
        let e = |id: &str, name: &str| Eintrag { id: id.into(), liste: "kampfkunst".into(), name: name.into(), ..Default::default() };
        regel(&sl, vec![e("offen", "Offen"), Eintrag { verdeckt: true, ..e("schatten", W) }]);
        let id = sl.lege_an("Tinka", KONTO);
        sl.aendere(&id, |b| b.faehigkeiten.push(Faehigkeit { vorlage: "schatten".into(), ..kunst("f1", "", false) }));
        ruhig(&d, &[&sl, &sp]);
        assert!(!sichtbar(&d, &sp).contains(W));
    }

    #[test]
    fn a14_eine_bekannte_seite_verschwindet_ganz_und_kommt_ganz_wieder() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        sl.aendere(&id, |b| b.seiten = vec![seite("s", false, vec![stufe("t", "eins"), stufe("u", "zwei")])]);
        sl.aendere(&id, |b| b.faehigkeiten.push(kunst("f", "Hüpfen", false)));
        sl.aendere(&id, |b| b.verbraucht.push(Verbrauch { id: "f@kampf".into(), faehigkeit: "f".into(), anzahl: 1, je: "kampf".into(), ..Default::default() }));
        ruhig(&d, &[&sl, &sp]);
        let vorher = sl.ordner().lies(&id).unwrap();
        for _ in 0..3 {
            sl.aendere(&id, |b| (b.seiten[0].verdeckt, b.faehigkeiten[0].verdeckt) = (true, true));
            ruhig(&d, &[&sl, &sp]);
            let da = sp.ordner().lies(&id).unwrap();
            assert!(da.seiten.is_empty() && da.faehigkeiten.is_empty() && da.verbraucht.is_empty(), "{da:?}");
            sl.aendere(&id, |b| (b.seiten[0].verdeckt, b.faehigkeiten[0].verdeckt) = (false, false));
            ruhig(&d, &[&sl, &sp]);
            for b in [sp.ordner().lies(&id).unwrap(), sl.ordner().lies(&id).unwrap()] {
                assert_eq!((&b.seiten, &b.faehigkeiten, &b.verbraucht), (&vorher.seiten, &vorher.faehigkeiten, &vorher.verbraucht));
            }
        }
    }

    /// Zwei PCs der Spielleitung zeigen und verdecken, zwei des Spielers
    /// ändern dazwischen, und die Verbindung reißt ab.
    #[test]
    fn a15_zeigen_und_verdecken_im_durcheinander() {
        for saat in 0..6 {
            let d = Dienst::default();
            d.zufall.set(saat * 104_729 + 5);
            let g = [Geraet::neu("geraetsl1", true), Geraet::neu("geraetsl2", true), Geraet::neu("geraetsp1", false), Geraet::neu("geraetsp2", false)];
            let id = g[0].lege_an("Tinka", KONTO);
            let untereinander = || {
                let v = bogen::vereine(&g[0].ordner().lies(&id).unwrap(), &g[1].ordner().lies(&id).unwrap()).unwrap();
                for x in &g[..2] {
                    x.ordner().schreibe(&x.ordner().pfad(&id), &v).unwrap();
                }
            };
            ruhig(&d, &g.iter().collect::<Vec<_>>());
            d.abbruch.set(15);
            let (mut alle, mut vom_spieler) = (BTreeSet::new(), BTreeSet::new());
            for n in 0..120 {
                let x = &g[d.wuerfle(4) as usize];
                let (wurf, stelle) = (d.wuerfle(4), d.wuerfle(1000) as usize);
                x.aendere(&id, |b| {
                    let anzahl = b.seiten.len().max(1);
                    match (wurf, b.seiten.get_mut(stelle % anzahl)) {
                        // Zeigen heißt auch: Das Geheime darin ist vorher weg.
                        (0, Some(s)) if x.spielleitung => {
                            s.verdeckt = !s.verdeckt;
                            if s.verdeckt {
                                s.titel = W.into();
                            } else {
                                s.titel = "offen".into();
                                s.stufen.iter_mut().for_each(|t| t.titel = "offen".into());
                            }
                        }
                        (1 | 2, Some(s)) => {
                            // Geheimes in einer verdeckten Seite ist auch selbst verdeckt: Zeigt der
                            // andere PC zugleich die Seite, kennt er es noch nicht.
                            let titel = if s.verdeckt { "SCHATTENTITEL".to_string() } else { format!("Stufe {n}") };
                            s.stufen.push(Stufe { faehigkeiten: if s.verdeckt { vec![kunst(&format!("f{n}"), W, true)] } else { vec![] }, ..stufe(&format!("t{n}"), &titel) });
                            alle.insert(format!("t{n}"));
                            if !x.spielleitung {
                                vom_spieler.insert(format!("t{n}"));
                            }
                        }
                        _ => {
                            b.seiten.push(seite(&format!("s{n}"), false, vec![]));
                            alle.insert(format!("s{n}"));
                        }
                    }
                });
                match d.wuerfle(4) {
                    0 | 1 => drop(g[d.wuerfle(4) as usize].gleiche_konto_ab(&d, KONTO)),
                    2 => untereinander(),
                    _ => {}
                }
            }
            d.abbruch.set(0);
            for _ in 0..3 {
                untereinander();
                ruhig(&d, &g.iter().collect::<Vec<_>>());
            }
            let hier = g[0].ordner().lies(&id).unwrap();
            let da: BTreeSet<String> = hier.seiten.iter().flat_map(|s| [s.id.clone()].into_iter().chain(s.stufen.iter().map(|t| t.id.clone()))).collect();
            // Verloren geht nur, was ein Spieler in eine Seite schrieb, die ihm gerade genommen wurde.
            let fehlt: Vec<_> = alle.difference(&da).filter(|z| !vom_spieler.contains(*z)).collect();
            assert!(fehlt.is_empty(), "Saat {saat}: {fehlt:?}");
            for x in &g[2..] {
                assert_eq!(x.ordner().lies(&id).unwrap().seiten, fuer_spieler(&hier, None).seiten, "Saat {saat}");
                assert!(!hier.seiten.iter().any(|s| s.verdeckt && x.ordner().lies(&id).unwrap().seiten.iter().any(|y| y.id == s.id)));
                assert!(!sichtbar(&d, x).contains(W), "Saat {saat}");
            }
        }
    }

    /// Kein Rechtebruch, aber ein Nebenfund: gelöscht hier, zugleich verdeckt dort.
    #[test]
    fn a13_loeschen_und_verdecken_zugleich_kommt_zur_ruhe() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        sl.aendere(&id, |b| b.faehigkeiten = vec![kunst("f1", "Hüpfen", false), kunst("f2", "Pfeifen", false)]);
        ruhig(&d, &[&sl, &sp]);
        sl.aendere(&id, |b| b.faehigkeiten[0].verdeckt = true);
        sp.aendere(&id, |b| drop(b.faehigkeiten.remove(0)));
        let mut hoch = 0;
        for _ in 0..20 {
            hoch += sp.gleiche_ab(&d).hochgeladen + sl.gleiche_ab(&d).hochgeladen;
        }
        assert!(hoch < 10, "ENDLOS: {hoch} Uploads in 20 Runden");
    }

    // ---------- 0.6.5: Ordner, Schriftstücke, Würfe, Zauber ----------

    fn blatt(id: &str, art: &str, text: &str) -> Blatt {
        Blatt { id: id.into(), art: art.into(), titel: text.into(), text: text.into(), ..Default::default() }
    }

    #[test]
    fn d01_geheime_artikel_und_schriftstuecke() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        sl.sieht.borrow_mut().insert("welt/offen1".into());
        sl.aendere(&id, |b| {
            b.seiten.push(Blatt { ziel: "welt/offen1".into(), von: "spielleitung".into(), ..blatt("p1", "artikel", "") });
            b.seiten.push(Blatt { ziel: format!("welt/{W}"), von: "spielleitung".into(), ..blatt("p2", "artikel", "") });
            b.seiten.push(Blatt { von: "spielleitung".into(), geheim: true, ..blatt("brief", "schriftstueck", W) });
        });
        ruhig(&d, &[&sl, &sp]);
        let da = || sp.ordner().lies(&id).unwrap().seiten.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
        assert_eq!(da(), ["p1"]);
        for wort in [W, "\"p2", "\"brief", "\"leitung"] {
            assert!(!sichtbar(&d, &sp).contains(&format!("{wort}\"")), "LECK: {wort}");
        }
        assert!(!sichtbar(&d, &sp).contains(W), "LECK");
        // Übergeben, und der Artikel wird für ihn freigegeben.
        sl.aendere(&id, |b| b.seiten[2].geheim = false);
        sl.sieht.borrow_mut().insert(format!("welt/{W}"));
        ruhig(&d, &[&sl, &sp]);
        assert_eq!(da(), ["p1", "p2", "brief"]);
        // Und wieder genommen, auch wenn ihn der Spieler selbst angeheftet hat.
        sp.aendere(&id, |b| b.seiten.push(Blatt { ziel: "welt/offen1".into(), ..blatt("seins", "artikel", "") }));
        ruhig(&d, &[&sp, &sl]);
        sl.sieht.borrow_mut().clear();
        ruhig(&d, &[&sl, &sp]);
        assert_eq!(da(), ["brief"]);
        assert!(!sp.ordner().lies(&id).unwrap().als_text().contains("welt/"), "LECK");
        assert_eq!(sl.ordner().lies(&id).unwrap().seiten.len(), 4, "hier bleibt alles");
    }

    #[test]
    fn d02_was_die_spielleitung_hineinlegt_bleibt() {
        let (d, sl, sp) = paar();
        let id = sl.lege_an("Tinka", KONTO);
        sl.aendere(&id, |b| {
            b.seiten.push(Blatt { von: "spielleitung".into(), ..blatt("brief", "schriftstueck", "Echt") });
            b.wurfbuch.push(crate::bogen::Wurfnotiz { id: "w1".into(), wofuer: "leben".into(), zahl: 2, ..Default::default() });
        });
        ruhig(&d, &[&sl, &sp]);
        let echt = |g: &Geraet| {
            let b = g.ordner().lies(&id).unwrap();
            (b.seiten.iter().find(|s| s.id == "brief").map(|s| (s.text.clone(), s.von.clone())), b.wurfbuch.iter().map(|w| (w.id.clone(), w.zahl)).collect::<Vec<_>>())
        };
        let soll = (Some(("Echt".to_string(), "spielleitung".to_string())), vec![("w1".to_string(), 2)]);
        // An der App vorbei geändert und danach gelöscht.
        sp.aendere(&id, |b| {
            (b.seiten[0].text, b.seiten[0].von) = ("Gefälscht".into(), String::new());
            b.wurfbuch[0].zahl = 9;
        });
        ruhig(&d, &[&sp, &sl]);
        assert_eq!((echt(&sl), echt(&sp)), (soll.clone(), soll.clone()));
        sp.aendere(&id, |b| {
            b.seiten.clear();
            b.wurfbuch.clear();
        });
        ruhig(&d, &[&sp, &sl]);
        assert_eq!((echt(&sl), echt(&sp)), (soll.clone(), soll));
        // Was er selbst als „von der Spielleitung“ ausgibt, kann er weiter ändern.
        sp.aendere(&id, |b| b.seiten.push(Blatt { von: "spielleitung".into(), ..blatt("falsch", "notiz", "Von mir") }));
        ruhig(&d, &[&sp, &sl]);
        assert!(sl.ordner().lies(&id).unwrap().leitung.iter().all(|l| l.id == "brief"));
        // Die Spielleitung selbst kann es wegnehmen.
        sl.aendere(&id, |b| b.seiten.retain(|s| s.id != "brief"));
        ruhig(&d, &[&sl, &sp]);
        assert_eq!(echt(&sp).0, None);
    }

    #[test]
    fn d03_jeder_neue_wurf_kommt_an() {
        let (d, sl, sp) = paar();
        let id = sp.lege_an("Tinka", KONTO);
        for n in 1..=5 {
            sp.aendere(&id, |b| b.wurfbuch.push(crate::bogen::Wurfnotiz { id: format!("w{n}"), wofuer: "leben".into(), zahl: n, ..Default::default() }));
            if n == 3 {
                ruhig(&d, &[&sp, &sl]);
            }
        }
        ruhig(&d, &[&sp, &sl]);
        assert_eq!(sl.ordner().lies(&id).unwrap().wurfbuch.len(), 5);
    }

    #[test]
    fn d04_das_speichern_beim_spieler_bewahrt() {
        let mut da = Bogen::neu("Tinka");
        da.seiten = vec![Blatt { von: "spielleitung".into(), ..blatt("brief", "schriftstueck", "Echt") }, blatt("n", "notiz", "alt")];
        da.wurfbuch = vec![crate::bogen::Wurfnotiz { id: "w1".into(), zahl: 2, ..Default::default() }];
        let mut neu = da.clone();
        neu.seiten = vec![blatt("n", "notiz", "neu"), Blatt { von: "spielleitung".into(), ..blatt("x", "notiz", "") }];
        neu.wurfbuch = vec![crate::bogen::Wurfnotiz { id: "w2".into(), zahl: 3, ..Default::default() }];
        bewahre(&da, &mut neu);
        assert_eq!(neu.seiten.iter().map(|s| (s.id.as_str(), s.text.as_str(), s.von.as_str())).collect::<Vec<_>>(), [("brief", "Echt", "spielleitung"), ("n", "neu", ""), ("x", "", "")]);
        assert_eq!(neu.wurfbuch.iter().map(|w| w.zahl).collect::<Vec<_>>(), [2, 3]);
    }

    #[test]
    fn d05_zauber_sieht_nur_wer_darf() {
        let (d, sl, sp) = paar();
        let z = |id: &str, name: &str, oeffentlich: bool| Eintrag { id: id.into(), liste: "zauber".into(), name: name.into(), oeffentlich, element: "glut".into(), aktionsarten: vec!["haupt".into()], begrenzungen: vec![Default::default()], ..Default::default() };
        let glut = Eintrag { id: "glut".into(), liste: "element".into(), name: "Glut".into(), artikel: format!("welt/{W}"), ..Default::default() };
        regel(&sl, vec![glut, z("z1", "Funke", true), z("z2", W, false), z("z3", "Lohe", true)]);
        let id = sl.lege_an("Tinka", KONTO);
        ruhig(&d, &[&sl, &sp]);
        let da = || Regelordner::neu(&sp.daten).unwrap().lies().unwrap().eintraege.into_iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(da(), ["glut", "z1", "z3"]);
        // Der Spieler schreibt sich eine erratene Kennung hinein, das öffnet nichts.
        sp.aendere(&id, |b| b.faehigkeiten = vec![Faehigkeit { vorlage: "z1".into(), ..kunst("f1", "", false) }, Faehigkeit { vorlage: "z2".into(), ..kunst("f2", "", false) }]);
        ruhig(&d, &[&sp, &sl]);
        assert!(!sichtbar(&d, &sp).contains(W), "LECK");
        // Nicht mehr öffentlich: Wer ihn hat, behält ihn.
        let o = Regelordner::neu(&sl.daten).unwrap();
        o.setze_oeffentlich(&["z1".into(), "z3".into()], false, Schreiber { wer: "spielleitung", geraet: "geraetsl1" }).unwrap();
        ruhig(&d, &[&sl, &sp]);
        assert_eq!(da(), ["glut", "z1"]);
        // Von Hand gegeben.
        sl.aendere(&id, |b| b.faehigkeiten.push(Faehigkeit { vorlage: "z3".into(), ..kunst("f3", "", false) }));
        ruhig(&d, &[&sl, &sp]);
        assert_eq!(da(), ["glut", "z1", "z3"]);
    }
}
