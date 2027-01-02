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
    /// Ob auch das Hochladen von Bildern und Dateien abreißt.
    bilder_reissen: Cell<bool>,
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
        if self.0.bilder_reissen.get() {
            self.0.reisst()?;
        }
        self.0.bilder.borrow_mut().insert(format!("{name}/{bild}"), daten.into());
        Ok(())
    }
    fn behalte(&self, name: &str, fassung: u64, bilder: &BTreeSet<String>) -> Ergebnis<bool> {
        if !self.1 || self.0.staende.borrow().get(name).is_none_or(|s| s.fassung != fassung) {
            return Ok(false);
        }
        self.0.bilder.borrow_mut().retain(|k, _| k.strip_prefix(&format!("{name}/")).is_none_or(|b| bilder.contains(b)));
        Ok(true)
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
        Reise { daten: &self.daten, konto: &konto, schluessel: &schluessel, spielleitung: self.spielleitung, geraet: &self.name, wache: &self.wache, fach: &fach, sieht: &|a| self.sieht.borrow().contains(a), todestag: &|_| String::new(), figur: &|_| None }.gleiche_ab(&d.liste())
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

    /// 0.6.19: Ein Volk, das niemand frei wählen darf, erfährt nur, wem es gegeben wird.
    #[test]
    fn d06_ein_verborgenes_volk_kennt_nur_wer_es_hat() {
        let (d, sl, sp) = paar();
        // Jeder Spieler hat beim Dienst sein eigenes Fach.
        let fach = Dienst::default();
        let andere = Geraet::neu("geraetsp2", false);
        let volk = serde_json::from_value(serde_json::json!({ "id": "volk-x", "liste": "volk", "name": W, "nicht_waehlbar": true, "wirkungen": [{ "ziel": "deckel:g2", "art": "setzt", "wert": 25 }] })).unwrap();
        let offen = Eintrag { id: "volk-o".into(), liste: "volk".into(), name: "Wiesenvolk".into(), ..Default::default() };
        let g2 = Eintrag { id: "g2".into(), liste: "grundwert".into(), name: "Schwung".into(), ..Default::default() };
        let kunst = |id: &str, bezug: &[&str]| Eintrag { id: id.into(), liste: "kampfkunst".into(), name: id.into(), bezug: bezug.iter().map(|b| b.to_string()).collect(), ..Default::default() };
        regel(&sl, vec![g2, volk, offen, kunst("kunst-seine", &["volk-x"]), kunst("kunst-beide", &["volk-x", "volk-o"])]);
        let id = sl.lege_an("Tinka", KONTO);
        sl.lege_an("Bruno", ANDERES);
        ruhig(&d, &[&sl, &sp]);
        for g in [&sl, &andere] {
            g.gleiche_konto_ab(&fach, ANDERES).unwrap();
        }
        let da = |g: &Geraet| Regelordner::neu(&g.daten).unwrap().lies().unwrap().eintraege.into_iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(da(&sp), ["g2", "volk-o", "kunst-beide"]);
        assert!(!sichtbar(&d, &sp).contains(W), "LECK");
        assert!(!sichtbar(&d, &sp).contains("volk-x"), "LECK: die Kennung");
        sl.aendere(&id, |b| b.wahl = vec![Wahl { id: "volk-volk-x".into(), art: "volk".into(), vorlage: "volk-x".into(), von_hand: true, ..Default::default() }]);
        ruhig(&d, &[&sl, &sp]);
        for g in [&sl, &andere] {
            g.gleiche_konto_ab(&fach, ANDERES).unwrap();
        }
        assert_eq!(da(&sp), ["g2", "volk-x", "volk-o", "kunst-seine", "kunst-beide"], "mit Freigabe sieht er es");
        assert_eq!(da(&andere), ["g2", "volk-o", "kunst-beide"]);
        assert!(!sichtbar(&Dienst::default(), &andere).contains(W), "LECK beim anderen Spieler");
        assert!(!sichtbar(&Dienst::default(), &andere).contains("volk-x"), "LECK: die Kennung beim anderen Spieler");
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

/// Zwei Spieler, eine Kampagne: Einer bekommt den Platz, beide sehen nur,
/// was sie dürfen, und Bilder kommen an.
#[test]
fn eine_kampagne_reist_zu_zwei_spielern() {
    use crate::kampagne::{Fraktion, Kampagne, Kampagnenordner, Nennung, Platz, beigelegt};
    let (d1, d2) = (Dienst::default(), Dienst::default());
    let (sl, eins, zwei) = (Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false), Geraet::neu("geraetsp2", false));
    let s = Schreiber { wer: "spielleitung", geraet: "geraetsl1" };
    let regeln = Regelordner::neu(&sl.daten).unwrap();
    let e = |id: &str, tu: fn(&mut Eintrag)| {
        let mut e = Eintrag { id: id.into(), liste: "kampfkunst".into(), name: format!("Name {id}"), ..Default::default() };
        tu(&mut e);
        e
    };
    let entwurf = Entwurf { eintraege: vec![e("offen", |_| {}), e("taufe", |e| e.nicht_waehlbar = true)], ..Default::default() };
    let stand = regeln.pruefe(&entwurf).unwrap().stand;
    regeln.uebernimm(&entwurf, &stand, s).unwrap();
    let ordner = Kampagnenordner::neu(&sl.daten).unwrap();
    let mut k = Kampagne::neu("Glockenjagd");
    k.stand = "laeuft".into();
    k.eingeladen = [KONTO, ANDERES].map(|id| Nennung { id: id.into(), ..Default::default() }).into();
    k.plaetze = vec![Platz { id: "p1".into(), ..Default::default() }];
    k.freigaben = vec![Nennung { id: "taufe".into(), ..Default::default() }];
    k.mit_fraktionen = true;
    k.fraktionen = vec![Fraktion { id: "f1".into(), name: "GEHEIMBUND".into(), ..Default::default() }];
    k.aussehen.banner = ordner.lege_datei(&k.id, &[0x89, b'P', b'N', b'G', 7]).unwrap();
    let k = ordner.speichere(None, &k, s).unwrap();
    let runde = || {
        for _ in 0..4 {
            sl.gleiche_konto_ab(&d1, KONTO).unwrap();
            sl.gleiche_konto_ab(&d2, ANDERES).unwrap();
            sl.daten.ordne_plaetze(&|_, _| true, s).unwrap();
            eins.gleiche_konto_ab(&d1, KONTO).unwrap();
            zwei.gleiche_konto_ab(&d2, ANDERES).unwrap();
        }
    };
    let sieht = |g: &Geraet| beigelegt(&Regelordner::neu(&g.daten).unwrap().lies().unwrap());
    let kennt = |g: &Geraet, id: &str| Regelordner::neu(&g.daten).unwrap().lies().unwrap().eintrag(id).is_some();
    runde();
    assert_eq!((sieht(&eins).len(), sieht(&zwei).len()), (1, 1));
    assert!(Kampagnenordner::neu(&eins.daten).unwrap().dateipfad(&k.id, &k.aussehen.banner).is_some());
    assert!(!kennt(&eins, "taufe"), "erst mit einem Platz");
    // Beide bitten, bevor die Spielleitung wieder hinschaut.
    let (a, b) = (eins.lege_an("Alva", KONTO), zwei.lege_an("Bero", ANDERES));
    let bitte = format!("{}/p1", k.id);
    eins.aendere(&a, |x| x.kampagnen = vec![bitte.clone()]);
    std::thread::sleep(std::time::Duration::from_millis(5));
    let z = zwei.ordner().lies(&b).unwrap();
    zwei.ordner().speichere(Some(&z), &Bogen { kampagnen: vec![bitte], ..z.clone() }, Schreiber { wer: ANDERES, geraet: "geraetsp2" }).unwrap();
    runde();
    let (s1, s2) = (sieht(&eins).remove(0), sieht(&zwei).remove(0));
    assert!(s1.plaetze[0].mein && !s2.plaetze[0].mein);
    assert_eq!(s2.plaetze[0].person.as_ref().unwrap().name, "Alva");
    assert_eq!((s1.absage.as_str(), s2.absage.as_str()), ("", "vergeben"));
    assert!(zwei.ordner().lies(&b).unwrap().kampagnen.is_empty());
    assert!(kennt(&eins, "taufe") && !kennt(&zwei, "taufe"));
    assert!(!sichtbar(&d1, &eins).contains("GEHEIM"));
    let verdecke = |zu: bool| {
        let neu = Entwurf { eintraege: vec![Eintrag { verdeckt: zu, ..e("offen", |_| {}) }], ..Default::default() };
        let stand = regeln.pruefe(&neu).unwrap().stand;
        regeln.uebernimm(&neu, &stand, s).unwrap();
    };
    // Lässt sich etwas gerade nicht lesen, ist nichts zurückgezogen (0.6.15).
    for pfad in [ordner.pfad(&k.id), sl.ordner().pfad(&a)] {
        let heil = std::fs::read(&pfad).unwrap();
        std::fs::write(&pfad, b"abgerissen").unwrap();
        // Zweimal, und dazwischen ordnet die App die Plätze, wie im echten Lauf.
        for _ in 0..2 {
            let e = sl.gleiche_konto_ab(&d1, KONTO).unwrap();
            assert!(e.probleme.values().any(|p| p.contains("Glockenjagd")), "{:?}", e.probleme);
            sl.daten.ordne_plaetze(&|_, _| true, s).unwrap();
        }
        eins.gleiche_konto_ab(&d1, KONTO).unwrap();
        assert_eq!(sieht(&eins), vec![s1.clone()]);
        assert!(kennt(&eins, "taufe"));
        // Was ihm jemand in der Zeit entzieht, kommt trotzdem an.
        verdecke(true);
        sl.gleiche_konto_ab(&d1, KONTO).unwrap();
        eins.gleiche_konto_ab(&d1, KONTO).unwrap();
        assert!(!kennt(&eins, "offen") && kennt(&eins, "taufe"));
        verdecke(false);
        assert!(Kampagnenordner::neu(&eins.daten).unwrap().dateipfad(&k.id, &k.aussehen.banner).is_some());
        std::fs::write(&pfad, heil).unwrap();
        runde();
        assert_eq!(sieht(&eins), vec![s1.clone()]);
    }
    // Ausgeladen und ohne Platz verschwindet sie. Der Charakter bleibt. Wer
    // mitspielte, behält, was er bis dahin sehen durfte (0.6.26).
    let da = ordner.lies(&k.id).unwrap();
    let mut neu = da.clone();
    neu.eingeladen.clear();
    ordner.speichere(Some(&da), &neu, s).unwrap();
    sl.daten.setze_platz(&k.id, "p1", None, false, &|_, _| true, s).unwrap();
    runde();
    assert!(sieht(&zwei).is_empty());
    let frueher = sieht(&eins).remove(0);
    assert!(frueher.frueher_seit > 0 && !frueher.plaetze[0].mein && frueher.zeiten[0].bogen == a.als_str());
    assert!(!kennt(&eins, "taufe") || !eins.ordner().lies(&a).unwrap().freigaben.is_empty());
    assert!(eins.hat(&a) && zwei.hat(&b));
}

/// Ein Blog, eine große Datei und eine Quest reisen, und Zurückgezogenes
/// verschwindet beim Spieler wieder (0.6.9).
#[test]
fn blog_und_kampagnenordner_reisen() {
    use crate::bogen::{Beitrag, Beitragsbild};
    use crate::kampagne::{Ablage, Kampagne, Kampagnenordner, Nennung, Platz, STUECK, beigelegt};
    let (d1, d2) = (Dienst::default(), Dienst::default());
    let (sl, eins, zwei) = (Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false), Geraet::neu("geraetsp2", false));
    let s = Schreiber { wer: "spielleitung", geraet: "geraetsl1" };
    let regeln = Regelordner::neu(&sl.daten).unwrap();
    let entwurf = Entwurf { eintraege: vec![Eintrag { id: "offen".into(), liste: "kampfkunst".into(), name: "Offen".into(), ..Default::default() }], ..Default::default() };
    let stand = regeln.pruefe(&entwurf).unwrap().stand;
    regeln.uebernimm(&entwurf, &stand, s).unwrap();
    let ordner = Kampagnenordner::neu(&sl.daten).unwrap();
    let mut k = Kampagne::neu("Glockenjagd");
    k.stand = "laeuft".into();
    k.eingeladen = [KONTO, ANDERES].map(|id| Nennung { id: id.into(), ..Default::default() }).into();
    k.plaetze = ["p1", "p2"].map(|id| Platz { id: id.into(), ..Default::default() }).into();
    let mut gross = b"%PDF-1.7 ".to_vec();
    gross.extend((0..STUECK * 2 + 77).map(|i| (i % 251) as u8));
    let datei = ordner.lege_ablage(&k.id, "Karte.pdf", &gross).unwrap();
    let geheim = ordner.lege_ablage(&k.id, "GEHEIM.txt", b"GEHEIMTEXT").unwrap();
    let zeile = |id: &str, datei: &str, n: usize, frei: bool| Ablage { id: id.into(), name: if frei { "Karte.pdf".into() } else { "GEHEIM.txt".into() }, datei: datei.into(), groesse: n as i64, frei, ..Default::default() };
    k.ablage = vec![zeile("a1", &datei, gross.len(), true), zeile("a2", &geheim, 10, false)];
    let k = ordner.speichere(None, &k, s).unwrap();
    let runde = || {
        for _ in 0..4 {
            sl.gleiche_konto_ab(&d1, KONTO).unwrap();
            sl.gleiche_konto_ab(&d2, ANDERES).unwrap();
            sl.daten.ordne_plaetze(&|_, _| true, s).unwrap();
            eins.gleiche_konto_ab(&d1, KONTO).unwrap();
            zwei.gleiche_konto_ab(&d2, ANDERES).unwrap();
        }
    };
    let sieht = |g: &Geraet| beigelegt(&Regelordner::neu(&g.daten).unwrap().lies().unwrap());
    let hat = |g: &Geraet, name: &str| Kampagnenordner::neu(&g.daten).unwrap().dateipfad(&k.id, name).map(|p| ablage::lies_bytes(&p).unwrap());
    let als = |g: &Geraet, konto: &str, id: &Kennung, tu: &dyn Fn(&mut Bogen)| {
        let da = g.ordner().lies(id).unwrap();
        let mut neu = da.clone();
        tu(&mut neu);
        g.ordner().speichere(Some(&da), &neu, Schreiber { wer: konto, geraet: if konto == KONTO { "geraetsp1" } else { "geraetsp2" } }).unwrap();
    };
    runde();
    assert!(hat(&eins, &datei).is_none(), "erst mit einem Platz");
    let (a, b) = (eins.lege_an("Alva", KONTO), zwei.lege_an("Bero", ANDERES));
    als(&eins, KONTO, &a, &|x| x.kampagnen = vec![format!("{}/p1", k.id)]);
    als(&zwei, ANDERES, &b, &|x| x.kampagnen = vec![format!("{}/p2", k.id)]);
    let bild = eins.ordner().lege_bild(&a, &[0xFF, 0xD8, 0xFF, 9]).unwrap();
    als(&eins, KONTO, &a, &|x| x.blog = vec![Beitrag { id: "b1".into(), kampagne: k.id.to_string(), titel: "Erster Tag".into(), text: "Es regnet.".into(), bilder: vec![Beitragsbild { id: bild.clone(), ..Default::default() }], am: 1, ..Default::default() }]);
    runde();
    assert_eq!(hat(&eins, &datei).as_deref(), Some(&gross[..]));
    assert_eq!(hat(&zwei, &datei).as_deref(), Some(&gross[..]));
    assert!(hat(&eins, &geheim).is_none() && !sichtbar(&d1, &eins).contains("GEHEIM"));
    let bei_zwei = sieht(&zwei).remove(0);
    assert_eq!((bei_zwei.blogs[0].name.as_str(), bei_zwei.blogs[0].beitraege[0].titel.as_str()), ("Alva", "Erster Tag"));
    assert_eq!(hat(&zwei, &bild).unwrap(), [0xFF, 0xD8, 0xFF, 9]);
    // Zurückgezogen und gelöscht: Beim Mitspieler ist beides weg.
    let da = ordner.lies(&k.id).unwrap();
    let mut neu = da.clone();
    neu.ablage[0].frei = false;
    ordner.speichere(Some(&da), &neu, s).unwrap();
    als(&eins, KONTO, &a, &|x| x.blog.clear());
    runde();
    assert!(hat(&eins, &datei).is_none() && hat(&zwei, &datei).is_none());
    assert!(sieht(&zwei)[0].blogs.is_empty());
    assert!(hat(&sl, &datei).is_some(), "bei der Spielleitung bleibt sie");
    // Eine Kopie des Charakters nimmt den Blog nicht mit.
    als(&eins, KONTO, &a, &|x| x.blog = vec![Beitrag { id: "b2".into(), kampagne: k.id.to_string(), ..Default::default() }]);
    assert!(eins.ordner().kopiere(&a, "Zwilling", Schreiber { wer: KONTO, geraet: "geraetsp1" }).unwrap().blog.is_empty());
}

/// 0.6.13: Ob jemand gefallen ist, sagt nur die Spielleitung. Ein Spieler, der
/// es am eigenen Bogen ändert, bekommt ihren Stand zurück, und es kehrt Ruhe ein.
#[test]
fn den_stand_eines_charakters_setzt_nur_die_spielleitung() {
    let d = Dienst::default();
    let (sl, sp) = (Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let id = sp.lege_an("Alva", KONTO);
    ruhig(&d, &[&sp, &sl]);
    sp.aendere(&id, |b| (b.zustand, b.name) = ("gefallen".into(), "Alva die Zweite".into()));
    ruhig(&d, &[&sp, &sl, &sp]);
    for g in [&sl, &sp] {
        let b = g.ordner().lies(&id).unwrap();
        assert_eq!((b.zustand.as_str(), b.name.as_str()), ("", "Alva die Zweite"), "{}", g.name);
    }
    sl.aendere(&id, |b| b.zustand = "gefallen".into());
    ruhig(&d, &[&sl, &sp]);
    sp.aendere(&id, |b| (b.zustand, b.blume) = (String::new(), true));
    ruhig(&d, &[&sp, &sl, &sp]);
    for g in [&sl, &sp] {
        let b = g.ordner().lies(&id).unwrap();
        assert_eq!((b.zustand.as_str(), b.blume), ("gefallen", true), "{}", g.name);
    }
    // Auch ein neuer Bogen kommt nicht schon gefallen an.
    let mut neu = Bogen::neu("Bero");
    (neu.besitzer, neu.zustand) = (KONTO.into(), "gefallen".into());
    let id = sp.ordner().speichere(None, &neu, Schreiber { wer: KONTO, geraet: "geraetsp1" }).unwrap().id;
    ruhig(&d, &[&sp, &sl, &sp]);
    assert_eq!(sl.ordner().lies(&id).unwrap().zustand, "");
}

// ---------- Gegenlesen 0.6.13: Versuche, den Schutz zu brechen ----------

/// Ein Spieler wirft seinen gefallenen Bogen weg und lädt ihn unter derselben
/// Kennung wieder hoch. Den Stand darf er damit nicht ändern.
#[test]
fn angriff_wegwerfen_und_neu_hochladen_belebt_niemanden() {
    let (d, sl, sp) = (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let id = sl.lege_an("Tinka", KONTO);
    ruhig(&d, &[&sl, &sp]);
    sl.aendere(&id, |b| b.zustand = "gefallen".into());
    ruhig(&d, &[&sl, &sp]);
    let mein = Seite(&d, false);
    let fassung = |d: &Dienst| d.staende.borrow()[id.als_str()].fassung;
    mein.schreibe(id.als_str(), fassung(&d), None).unwrap().unwrap();
    sl.gleiche_konto_ab(&d, KONTO).unwrap();
    let mut b = sp.ordner().lies(&id).unwrap();
    b.zustand = String::new();
    let zweck = Wer::Spieler(Kennung::parse(KONTO).unwrap()).zweck(&format!("bogen-{}", id.als_str()));
    let daten = hex(&krypto::versiegle(&schluessel(), b.als_text().as_bytes(), &zweck));
    mein.schreibe(id.als_str(), fassung(&d), Some(&daten)).unwrap().unwrap();
    sl.gleiche_konto_ab(&d, KONTO).unwrap();
    assert!(!sl.hat(&id) || sl.ordner().lies(&id).unwrap().zustand == "gefallen", "der Spieler hat den Stand zurückgesetzt");
}

#[test]
fn was_ein_volk_mitbringt_reist_mit_und_fremdes_wird_nicht_genannt() {
    use crate::bogen::Wahl;
    let mut r = crate::regelwerk::tests::garten();
    let v1 = r.eintraege.iter_mut().find(|e| e.id == "v1").unwrap();
    v1.bedingt = serde_json::from_value(serde_json::json!([{ "bei": "immer", "wirkungen": [{ "ziel": "bringt:weg-a", "art": "hat", "nur": ["k1"] }, { "ziel": "bringt:weg-b", "art": "hat", "nur": ["k2"] }] }])).unwrap();
    r.eintraege.iter_mut().find(|e| e.id == "v2").unwrap().nicht_waehlbar = true;
    r.eintraege.extend(serde_json::from_value::<Vec<crate::regelwerk::Eintrag>>(serde_json::json!([
        { "id": "weg-a", "liste": "eigenschaft", "name": "Weg des Beets", "nicht_waehlbar": true },
        { "id": "weg-b", "liste": "eigenschaft", "name": "Weg des Seils", "nicht_waehlbar": true },
        { "id": "s-wind", "liste": "skill", "name": "Offen", "wirkungen": [{ "ziel": "wahl:kampfkunst", "art": "plus", "wert": 1, "nur": ["v2"] }, { "ziel": "saft", "art": "plus", "wert": 1 }] }
    ])).unwrap());
    let mut b = Bogen::neu("Rosa");
    b.wahl = [("volk", "v1"), ("unterklasse", "u1")].map(|(art, id)| Wahl { id: id.into(), art: art.into(), vorlage: id.into(), ..Default::default() }).into();
    let seine = regeln_fuer(&r, std::slice::from_ref(&b), &|_| true);
    assert!(seine.eintrag("weg-a").is_some() && seine.eintrag("weg-b").is_none());
    let text = serde_json::to_string(&seine).unwrap();
    assert!(!text.contains("weg-b") && !text.contains("v2"), "Kennungen, die er nicht kennt");
    assert_eq!(seine.eintrag("s-wind").unwrap().wirkungen.len(), 1);
    // Aus einem Vorrat, den er nicht kennt, füllt sich für ihn nichts, und Unbekanntes reist nicht mit.
    let mut s = r.clone();
    s.eintraege.extend(serde_json::from_value::<Vec<crate::regelwerk::Eintrag>>(serde_json::json!([{ "id": "tief", "liste": "vorrat", "name": "Tiefe", "verdeckt": true }, { "id": "fass", "liste": "vorrat", "name": "Fass", "fuellt_aus": "tief", "spaeter": "GEHEIM" }])).unwrap());
    let text = serde_json::to_string(&regeln_fuer(&s, std::slice::from_ref(&b), &|_| true)).unwrap();
    assert!(text.contains("\"fass\"") && !text.contains("tief") && !text.contains("GEHEIM"));
    // Auch eine Formel nennt ihm keine verdeckte Regel (0.6.22).
    let mut s = r.clone();
    s.eintraege.extend(serde_json::from_value::<Vec<crate::regelwerk::Eintrag>>(serde_json::json!([
        { "id": "tief", "liste": "wert", "name": "Tiefe", "verdeckt": true },
        { "id": "wurf", "liste": "wert", "name": "Wurf", "formel": [{ "von": "g1", "faktor": 1 }, { "von": "tief", "faktor": 2 }] },
        { "id": "stufen", "liste": "wert", "name": "Stufen", "tabelle_nach": "tief", "tabelle": [{ "ab": 0, "wert": 1 }] },
        { "id": "s-taucher", "liste": "skill", "name": "Taucher", "wirkungen": [{ "ziel": "saft", "art": "plus", "wert": 1, "je": "tief" }, { "ziel": "deckel:tief", "art": "setzt", "wert": 1 }, { "ziel": "wurf", "art": "formel", "glieder": [{ "von": "g2", "faktor": 1 }, { "von": "tief", "faktor": 1 }] }] }
    ])).unwrap());
    let kennt = regeln_fuer(&s, std::slice::from_ref(&b), &|_| true);
    assert!(!serde_json::to_string(&kennt).unwrap().contains("tief\""));
    assert_eq!((kennt.eintrag("wurf").unwrap().formel.len(), kennt.eintrag("s-taucher").unwrap().wirkungen[0].glieder.len()), (1, 1));
    // Ein Volk, das er nicht kennen darf, öffnet ihm auch so nichts.
    r.eintraege.iter_mut().find(|e| e.id == "v1").unwrap().nicht_waehlbar = true;
    assert!(regeln_fuer(&r, &[b], &|_| true).eintrag("weg-a").is_none());
}

/// Feste Fassungen reisen nur zu ihrem Besitzer, im Fach des Bogens (0.6.26).
#[test]
fn eigene_feste_fassungen_reisen_und_verschwinden() {
    let d = Dienst::default();
    let (sl, sp) = (Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let s = Schreiber { wer: "spielleitung", geraet: "geraetsl1" };
    let r = crate::regelwerk::tests::garten();
    bogen::schreibe_verschluesselt(&sl.daten, &Regelordner::neu(&sl.daten).unwrap().pfad(), &r.text()).unwrap();
    let id = sl.lege_an("Alva", KONTO);
    let bild = sl.ordner().lege_bild(&id, &[0xFF, 0xD8, 0xFF, 9]).unwrap();
    sl.aendere(&id, |b| b.bild = bild);
    let welt = Weltordner::neu(&sl.daten).unwrap();
    let f = welt.friere(&r, &sl.ordner().lies(&id).unwrap(), "Level 5", &|_| true, 5).unwrap();
    welt.lege_fest_ab(&f).unwrap();
    // Ohne Konto in der Liste baut die Sicht niemanden auf; darum direkt.
    let konten = [(KONTO.to_string(), "Tinka".to_string())];
    let sicht = || welt.sicht_mit_dateien(&spielerwelt::Blick { konto: KONTO, sieht: &|_| true, todestag: &|_| String::new(), figur: &|_| None }, &konten, &sl.ordner().alle().into_iter().filter_map(|g| g.ergebnis.ok()).collect::<Vec<_>>(), &r).unwrap();
    sl.gleiche_ab(&d);
    let (w, dateien) = sicht();
    let feste = w.spieler[0].feste.clone();
    assert_eq!((feste.len(), feste[0].bilder.len()), (1, 1));
    let (seite, konto, schluessel) = (Seite(&d, true), Kennung::parse(KONTO).unwrap(), schluessel());
    let hin = Reise { daten: &sl.daten, konto: &konto, schluessel: &schluessel, spielleitung: true, geraet: "geraetsl1", wache: &sl.wache, fach: &seite, sieht: &|_| true, todestag: &|_| String::new(), figur: &|_| None };
    hin.sende_feste(&sl.ordner(), &w, &dateien).unwrap();
    let (seite, ziel) = (Seite(&d, false), Weltordner::neu(&sp.daten).unwrap());
    let her = Reise { daten: &sp.daten, konto: &konto, schluessel: &schluessel, spielleitung: false, geraet: "geraetsp1", wache: &sp.wache, fach: &seite, sieht: &|_| true, todestag: &|_| String::new(), figur: &|_| None };
    assert!(her.hole_feste(&ziel, &feste).unwrap());
    let da: spielerwelt::Festteil = serde_json::from_slice(&std::fs::read(ziel.reisedatei(&feste[0].datei).unwrap()).unwrap()).unwrap();
    assert_eq!(da.bogen.name, "Alva");
    assert!(ziel.reisedatei(&da.bogen.bild).is_some(), "das Porträt zeigt auf das gereiste Bild");
    assert!(!her.hole_feste(&ziel, &feste).unwrap(), "ein zweites Mal ist nichts zu tun");
    // Was verschlüsselt liegt, verrät nichts.
    assert!(!d.bilder.borrow().values().any(|x| x.contains("Alva")));
    let _ = s;
}

fn pdf(groesse: usize) -> Vec<u8> {
    let mut b = b"%PDF-1.7 ".to_vec();
    b.extend((0..groesse).map(|i| (i % 251) as u8));
    b
}

/// 0.6.26: PDFs am Charakter kommen ganz an oder gar nicht, auch wenn die
/// Verbindung mitten im Hochladen abreißt. Gelöschte gehen vom Server, auch
/// wenn die Spielleitung sie nie hatte, und kommen mit Strg+Z wieder.
#[test]
fn pdfs_am_charakter_kommen_ganz_an_und_verschwinden_wieder() {
    let (d, sl, sp) = (Dienst::default(), Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false));
    let id = sp.lege_an("Tinka", KONTO);
    let gross = pdf(kampagne::STUECK * 3);
    assert!(sp.ordner().lege_anhang(&id, b"MZ kein PDF").is_err() && sp.ordner().lege_anhang(&id, &pdf(kampagne::GROESSTE_ABLAGE)).is_err());
    let a = crate::bogen::Anhang { name: "Stammbaum.pdf".into(), ..sp.ordner().lege_anhang(&id, &gross).unwrap() };
    sp.aendere(&id, |b| b.anhaenge.push(a.clone()));
    let bei = |g: &Geraet| g.ordner().anhangpfad(&id, &a.datei).map(|p| ablage::lies_bytes(&p).unwrap());
    d.bilder_reissen.set(true);
    d.abbruch.set(45);
    let mut teilweise = false;
    for _ in 0..40 {
        let _ = sp.gleiche_konto_ab(&d, KONTO);
        teilweise |= (1..4).contains(&d.bilder.borrow().len());
        let _ = sl.gleiche_konto_ab(&d, KONTO);
        assert!(bei(&sl).is_none_or(|b| b == gross), "nie eine halbe Datei");
    }
    d.abbruch.set(0);
    ruhig(&d, &[&sp, &sl]);
    assert!(teilweise, "es ist mindestens einmal mittendrin abgerissen");
    assert_eq!(bei(&sl).as_deref(), Some(&gross[..]));
    assert!(!d.bilder.borrow().values().any(|x| x.contains("25504446")), "auf dem Server liegt nichts Lesbares");
    // Gelöscht: weg vom Server. Zurückgeholt: wieder da.
    sp.aendere(&id, |b| b.anhaenge.clear());
    ruhig(&d, &[&sp, &sl]);
    assert!(d.bilder.borrow().is_empty());
    sp.aendere(&id, |b| b.anhaenge.push(a.clone()));
    ruhig(&d, &[&sp, &sl]);
    assert_eq!(d.bilder.borrow().len(), 4);
    sl.aendere(&id, |b| b.anhaenge.clear());
    ruhig(&d, &[&sl, &sp]);
    assert!(d.bilder.borrow().is_empty() && sp.ordner().lies(&id).unwrap().anhaenge.is_empty(), "die Spielleitung darf löschen");
    // Eines, das die Spielleitung nie zu sehen bekam.
    let kurz = crate::bogen::Anhang { name: "Brief.pdf".into(), ..sp.ordner().lege_anhang(&id, &pdf(5)).unwrap() };
    sp.aendere(&id, |b| b.anhaenge.push(kurz.clone()));
    sp.gleiche_ab(&d);
    sp.aendere(&id, |b| b.anhaenge.clear());
    sp.gleiche_ab(&d);
    assert_eq!(d.bilder.borrow().len(), 1);
    ruhig(&d, &[&sl, &sp]);
    assert!(d.bilder.borrow().is_empty());
    // Was niemand mehr nennt, räumt der nächste Start auch hier weg.
    assert!(bei(&sp).is_some());
    sp.ordner().raeume_anhaenge();
    assert!(bei(&sp).is_none());
    // Kopieren, wegwerfen und zurückholen nehmen sie mit.
    let zwei = crate::bogen::Anhang { name: "Karte.pdf".into(), geteilt: true, ..sp.ordner().lege_anhang(&id, &pdf(9)).unwrap() };
    sp.aendere(&id, |b| b.anhaenge.push(zwei.clone()));
    let s = Schreiber { wer: KONTO, geraet: "geraetsp1" };
    let k = sp.ordner().kopiere(&id, "Zwilling", s).unwrap();
    assert!(k.anhaenge[0].datei != zwei.datei && !k.anhaenge[0].geteilt && k.anhaenge[0].name == "Karte.pdf");
    assert_eq!(ablage::lies_bytes(&sp.ordner().anhangpfad(&k.id, &k.anhaenge[0].datei).unwrap()).unwrap(), pdf(9));
    let weg = sp.ordner().wirf_weg(&id).unwrap();
    crate::papierkorb::Papierkorb::neu(&sp.daten.wurzel).stelle_wieder_her(&weg).unwrap();
    assert!(sp.ordner().anhangpfad(&id, &zwei.datei).is_some());
}

/// 0.6.26: Ein Mitspieler bekommt eine PDF-Datei nur, wenn sie geteilt ist und
/// beide gerade in derselben laufenden Kampagne sitzen. Vorher kennt er nicht
/// einmal ihren Namen.
#[test]
fn geteilte_pdfs_sehen_nur_mitspieler() {
    use crate::kampagne::{Kampagne, Kampagnenordner, Nennung, Platz, beigelegt};
    let (d1, d2) = (Dienst::default(), Dienst::default());
    let (sl, eins, zwei) = (Geraet::neu("geraetsl1", true), Geraet::neu("geraetsp1", false), Geraet::neu("geraetsp2", false));
    let s = Schreiber { wer: "spielleitung", geraet: "geraetsl1" };
    bogen::schreibe_verschluesselt(&sl.daten, &Regelordner::neu(&sl.daten).unwrap().pfad(), &crate::regelwerk::tests::garten().text()).unwrap();
    let ordner = Kampagnenordner::neu(&sl.daten).unwrap();
    let (a, b) = (sl.lege_an("Alva", KONTO), sl.lege_an("Bero", ANDERES));
    let mut k = Kampagne::neu("Glockenjagd");
    k.stand = "laeuft".into();
    k.eingeladen = [KONTO, ANDERES].map(|id| Nennung { id: id.into(), ..Default::default() }).into();
    k.plaetze = [("p1", &a), ("p2", &b)].map(|(id, b)| Platz { id: id.into(), bogen: b.to_string(), ..Default::default() }).into();
    let k = ordner.speichere(None, &k, s).unwrap();
    for (id, platz) in [(&a, "p1"), (&b, "p2")] {
        sl.aendere(id, |x| x.kampagnen = vec![format!("{}/{platz}", k.id)]);
    }
    let runde = || {
        for _ in 0..3 {
            eins.gleiche_konto_ab(&d1, KONTO).unwrap();
            sl.gleiche_konto_ab(&d1, KONTO).unwrap();
            sl.gleiche_konto_ab(&d2, ANDERES).unwrap();
            zwei.gleiche_konto_ab(&d2, ANDERES).unwrap();
        }
    };
    runde();
    let datei = eins.ordner().lege_anhang(&a, &pdf(kampagne::STUECK)).unwrap();
    eins.aendere(&a, |x| x.anhaenge.push(crate::bogen::Anhang { name: "GEHEIM.pdf".into(), ..datei.clone() }));
    runde();
    let da = |g: &Geraet| Kampagnenordner::neu(&g.daten).unwrap().dateipfad(&k.id, &datei.datei).map(|p| ablage::lies_bytes(&p).unwrap());
    let sieht = || beigelegt(&Regelordner::neu(&zwei.daten).unwrap().lies().unwrap()).remove(0).anhaenge;
    let kennt = || std::fs::read_to_string(Regelordner::neu(&zwei.daten).unwrap().pfad()).unwrap();
    assert!(sl.ordner().anhangpfad(&a, &datei.datei).is_some());
    assert!(da(&zwei).is_none() && sieht().is_empty() && !kennt().contains("GEHEIM"));
    eins.aendere(&a, |x| x.anhaenge[0].geteilt = true);
    runde();
    assert_eq!((da(&zwei), sieht().len()), (Some(pdf(kampagne::STUECK)), 1));
    eins.aendere(&a, |x| x.anhaenge[0].geteilt = false);
    runde();
    assert!(da(&zwei).is_none() && sieht().is_empty() && !kennt().contains("GEHEIM"));
    assert!(!d2.bilder.borrow().keys().any(|n| n.contains("datei-")), "auch vom Server");
    // Ist die Kampagne zu Ende, teilt niemand mehr.
    eins.aendere(&a, |x| x.anhaenge[0].geteilt = true);
    runde();
    assert!(da(&zwei).is_some());
    let vorher = ordner.lies(&k.id).unwrap();
    ordner.speichere(Some(&vorher), &Kampagne { stand: "beendet".into(), ..vorher.clone() }, s).unwrap();
    runde();
    assert!(da(&zwei).is_none());
}
