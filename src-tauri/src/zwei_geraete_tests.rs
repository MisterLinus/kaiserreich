//! Proben zu Schritt 8: zwei PCs der Spielleitung an einem echten Dienst auf
//! diesem PC. Abgleich, Aufträge, gemeinsamer Zähler, Löschen, Zurückspielen
//! und Einspielen greifen ineinander. Claude ist nachgestellt, alle Inhalte
//! und Schlüssel sind erfunden.

use super::*;
use crate::archivbefehle::tests::{Welt as Probewelt, starte};
use crate::geraetebefehle::halte_alles_an;
use crate::geraetebefehle::tests::{PASSWORT, erster_pc, laufe, neuer_pc, schreibe, text};
use crate::kiplatz::{Fassung, pruefe, schalte};
use kaiserreich_kern::datenordner::{Datenordner, Datenort, Ortsart, Umgebung};
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::ki::bildangaben::{self, Bildangabe};
use kaiserreich_kern::ki::preise::Betrag;
use kaiserreich_kern::ki::probe::Nachgestellt;
use kaiserreich_kern::ki::vorlagen;
use kaiserreich_kern::ki::{Ende, Verbrauch};
use kaiserreich_kern::sicherung::{Anlass, Sicherungseinstellung};
use kaiserreich_kern::ki::zaehler::Zeitpunkt;
use serde_json::json;
use std::collections::BTreeMap;
use std::time::Instant;

const HAFEN: &str = "hafen0001";

/// Ein PC mit eigenem Datenordner und eigenem Windows-Konto. Zugang, Schalter
/// und Zähler gehen den Weg der gewöhnlichen App.
struct Pc {
    z: Zustand,
    d: Datenordner,
    ort: Kiplatz,
    bereich: Kennung,
}

fn pc(w: &Probewelt, d: &Datenordner, name: &str, bereich: &Kennung) -> Pc {
    d.speichere_dienstzugang(&Dienstzugang { adresse: w.adresse.clone(), ..w.zugang.clone() }).unwrap();
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join(name).join("Kaiserreich/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: d.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    melde_an(&z, d);
    schalte(&z, Fassung::App, true).unwrap();
    let ort = pruefe(&z, Fassung::App).unwrap();
    Pc { z, d: d.clone(), ort, bereich: bereich.clone() }
}

fn melde_an(z: &Zustand, d: &Datenordner) {
    let a = d.melde_an(PASSWORT, None, 0).unwrap();
    d.schliesse_auf(&a);
    *sperre(&z.anmeldung) = Some(a);
}

/// Zwei PCs auf demselben Stand.
fn zwei(w: &Probewelt) -> [Pc; 2] {
    let bereich = Kennung::parse(w.bereich.angaben.id.to_string().as_str()).unwrap();
    let (l1, _) = erster_pc(w);
    let a = pc(w, &l1.daten, "Konto 1", &bereich);
    a.gleiche_ab();
    let l2 = neuer_pc(w, "zweit-pc", PASSWORT, None).unwrap();
    let b = pc(w, &l2.daten, "Konto 2", &bereich);
    b.gleiche_ab();
    [a, b]
}

fn stumm(_: Auftragsnachricht) {}

fn warte_bis(was: &str, ja: impl Fn() -> bool) {
    let ab = Instant::now();
    while !ja() {
        assert!(ab.elapsed() < Duration::from_secs(30), "wartet vergeblich: {was}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Ein Fund und ein Vorschlag dazu.
fn befund() -> Antwort {
    let stellen = json!([{ "zitat": "Der Hafen ist offen.", "artikel": HAFEN, "absatz": 1 }, { "zitat": "Ein geheimer Absatz", "artikel": HAFEN, "absatz": 2 }]);
    let text = json!({
        "zusammenfassung": "Kurz.",
        "befunde": [
            { "titel": "Erster", "erklaerung": "Weil.", "stellen": stellen, "einstufung": "unklar" },
            { "titel": "Zweiter", "erklaerung": "Darum.", "stellen": stellen, "einstufung": "unklar" },
        ],
        "vorschlaege": [],
    });
    Antwort { text: text.to_string(), ende: Ende::Fertig, modell: "claude-sonnet-5-6".into(), grund: None, verbrauch: Verbrauch { eingabe: 1000, ausgabe: 500, ..Default::default() } }
}

/// Claude, dem beim Zählen und beim Senden etwas dazwischenkommt.
struct Dabei<'a> {
    beim_zaehlen: &'a (dyn Fn() + Sync),
    beim_senden: &'a (dyn Fn() + Sync),
    claude: Nachgestellt,
}

impl<'a> Dabei<'a> {
    fn zaehlen(tu: &'a (dyn Fn() + Sync)) -> Self {
        Self { beim_zaehlen: tu, beim_senden: &|| {}, claude: Nachgestellt::mit_antworten(vec![befund()]) }
    }
    fn senden(tu: &'a (dyn Fn() + Sync)) -> Self {
        Self { beim_zaehlen: &|| {}, beim_senden: tu, claude: Nachgestellt::mit_antworten(vec![befund()]) }
    }
}

impl Anbieter for Dabei<'_> {
    fn modelle(&self) -> Result<Vec<String>, Kifehler> {
        self.claude.modelle()
    }
    fn zaehle(&self, a: &Auftrag) -> Result<u64, Kifehler> {
        (self.beim_zaehlen)();
        self.claude.zaehle(a)
    }
    fn sende(&self, a: &Auftrag, abbruch: &AtomicBool) -> Result<Antwort, Kifehler> {
        (self.beim_senden)();
        self.claude.sende(a, abbruch)
    }
}

impl Pc {
    fn gleiche_ab(&self) -> kaiserreich_kern::geraete::Angewandt {
        laufe(&self.z).expect("ein Abgleich ist möglich").angewandt
    }

    fn ki(&self) -> Kiordner {
        Kiordner::neu(&self.d).unwrap()
    }

    fn wunsch(&self) -> Wunsch {
        serde_json::from_value(json!({ "bereich": self.bereich, "art": "widerspruch", "profil": LEKTOR, "artikel": HAFEN })).unwrap()
    }

    fn beginne(&self) -> Start {
        let v = vorschau(&self.z, &self.ort, &self.wunsch()).unwrap();
        beginne(&self.z, &self.ort, &self.wunsch(), &v.abdruck).unwrap()
    }

    fn fuehre_durch(&self, claude: &dyn Anbieter, start: Start) {
        fuehre_durch(&self.z, &self.ort, claude, start, &stumm, lauf::frage, lauf::protokollzeile);
    }

    /// Vorschau, Start, Antwort, Akte. Liefert ihre Kennung.
    fn pruefe_hafen(&self, claude: &dyn Anbieter) -> String {
        let start = self.beginne();
        let id = start.plan.akte.id.to_string();
        self.fuehre_durch(claude, start);
        id
    }

    fn akte(&self, id: &str) -> Akte {
        ordner::lies(&self.ki().auftraege(&self.bereich).join(format!("{id}.json"))).unwrap()
    }

    fn zeile(&self, id: &str) -> Aktenzeile {
        auftraege_mit_kosten(&self.z, &self.ort, self.bereich.als_str()).unwrap().akten.into_iter().find(|a| a.id.als_str() == id).unwrap()
    }

    fn bescheide(&self, id: &str) -> Vec<Bescheid> {
        self.akte(id).bericht.unwrap().funde.iter().map(|f| f.bescheid).collect()
    }

    fn bescheide_punkt(&self, akte: &str, nr: u32, bescheid: Bescheid, entscheidung: Option<&str>) {
        let punkt: Punkt = serde_json::from_value(json!({ "akte": akte, "was": "fund", "nr": nr })).unwrap();
        let entwurf = entscheidung.map(|t| entwurf(t, Some(&punkt)));
        setze_bescheid(&self.z, self.bereich.als_str(), &punkt, bescheid, entwurf).unwrap();
    }

    fn entscheidungen(&self) -> Vec<String> {
        let mut alle: Vec<String> = entscheidungen::alle(&self.ki(), &self.bereich).unwrap().werte.into_iter().map(|e| e.entscheidung).collect();
        alle.sort();
        alle
    }

    fn beschreibe(&self, bild: &str, satz: &str) {
        let angabe: Bildangabe = serde_json::from_value(json!({ "pruefwert": "aa", "beschreibung": satz, "schlagworte": [], "artikel": [], "modell": null, "akte": null, "geaendert": Zeitpunkt::now().to_string() })).unwrap();
        bildangaben::uebernimm(&self.ki(), &self.bereich, bild, angabe).unwrap();
    }

    /// Alles aus der Verwaltung der KI, entschlüsselt.
    fn verwaltung(&self) -> BTreeMap<String, String> {
        fn sammle(wurzel: &Path, o: &Path, aus: &mut BTreeMap<String, String>) {
            for e in std::fs::read_dir(o).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    sammle(wurzel, &p, aus);
                } else {
                    let name = p.strip_prefix(wurzel).unwrap().to_string_lossy().replace('\\', "/");
                    aus.insert(name, String::from_utf8_lossy(&ablage::lies_bytes(&p).unwrap()).into_owned());
                }
            }
        }
        let mut aus = BTreeMap::new();
        sammle(&self.d.wurzel, &self.d.wurzel.join(ordner::ORDNER), &mut aus);
        aus
    }

    fn basis(&self, w: &Probewelt) -> PathBuf {
        w._tmp.path().join("Sicherungen").join(self.d.wurzel.file_name().unwrap())
    }

    fn sichere(&self, w: &Probewelt) -> String {
        self.d.sichere(&self.basis(w), Anlass::Hand, &Sicherungseinstellung::default()).unwrap().neu.unwrap().datei
    }

    /// Wie `sicherung_zurueckspielen`, mit denselben Sperren.
    /// Liefert die Sicherung, die dabei vom Stand davor entsteht.
    fn spiele_zurueck(&self, w: &Probewelt, datei: &str) -> String {
        let vorher = {
            let _halt = halte_alles_an(&self.z);
            self.d.spiele_sicherung_zurueck(&self.basis(w), datei, &Sicherungseinstellung::default()).unwrap()
        };
        self.z.wiki.0.lock().unwrap().clear();
        vorher.unwrap().datei
    }

    fn sperre_app(&self) {
        crate::schutzbefehle::vergiss_anmeldung(&self.z);
    }

    fn melde_kosten(&self) -> kaiserreich_kern::ki::zaehler::Stand {
        self.ort.kostenbuch().gleiche_ab(self.ort.zaehler().unwrap().as_ref(), &AtomicBool::new(false)).unwrap()
    }

    /// Was das Buch dieses PCs in diesem Monat zählt.
    fn gebucht(&self) -> Betrag {
        self.ort.kostenbuch().uebersicht_jetzt().unwrap().eintraege.iter().map(|e| e.kosten).sum()
    }

    fn ersetzte(&self) -> Vec<String> {
        self.d.geraete_ersetzt().into_iter().map(|e| e.pfad).collect()
    }

    fn loesche_welt_endgueltig(&self) {
        let eintrag = self.d.loesche_arbeitsbereich(self.bereich.als_str()).unwrap();
        crate::loesche_endgueltig(&self.z, Some(&eintrag)).unwrap();
    }

    fn hat_welt(&self) -> bool {
        self.d.arbeitsbereich(self.bereich.als_str()).is_ok()
    }
}

fn entwurf(text: &str, aus: Option<&Punkt>) -> Entwurf {
    serde_json::from_value(json!({ "id": null, "thema": "Hafen", "entscheidung": text, "begruendung": "", "weltjahr": null, "artikel": [HAFEN], "status": "gilt", "sicht": "spielleiter", "aus": aus, "fassung": null })).unwrap()
}

/// Gleicht ab, bis sich nichts mehr bewegt. Danach steht auf beiden dasselbe.
fn bis_ruhe([a, b]: [&Pc; 2]) {
    for _ in 0..6 {
        let still = [a, b, a].iter().map(|p| laufe(&p.z).unwrap()).filter(|x| x.hochgeladen == 0 && x.angewandt == Default::default()).count();
        if still == 3 {
            let (va, vb) = (a.verwaltung(), b.verwaltung());
            assert_eq!(va.keys().collect::<Vec<_>>(), vb.keys().collect::<Vec<_>>());
            assert_eq!(va, vb, "beide PCs haben dieselbe Verwaltung");
            return;
        }
    }
    panic!("die beiden PCs kommen nicht zur Ruhe");
}

/// Alles, was es in der Verwaltung gibt, ändert sich auf beiden PCs, während
/// einer wochenlang aus war. Auf dem alten PC läuft beim ersten Abgleich noch
/// ein Auftrag.
#[test]
fn wochenalt_und_mitten_im_auftrag_geht_nichts_verloren() {
    let w = starte();
    let [a, b] = zwei(&w);
    let erste = a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    let vorlage = |name: &str| serde_json::from_value(json!({ "name": name, "profil": LEKTOR, "text": "Prüfe das." })).unwrap();
    let alte_vorlage = vorlagen::speichere(&a.ki(), vorlage("Alte")).unwrap();
    a.beschreibe("orte/hafen.png", "Hafen, erste Fassung");
    a.beschreibe("karten/nachtbild.png", "Nachtbild");
    bis_ruhe([&a, &b]);

    // PC 2 bleibt aus. Seine Uhr ist egal, seine Dateien sind drei Wochen alt.
    b.bescheide_punkt(&erste, 2, Bescheid::Beabsichtigt, Some("Von PC 2 entschieden."));
    b.beschreibe("orte/hafen.png", "Hafen, von PC 2");
    vorlagen::speichere(&b.ki(), vorlage("Von PC 2")).unwrap();
    let mut profil = profile::finde(Some(&b.ki()), LEKTOR).unwrap();
    profil.beschreibung = "Auf PC 2 geändert".into();
    profile::speichere(&b.ki(), profil.clone()).unwrap();
    let vor_wochen = std::time::SystemTime::now() - Duration::from_secs(21 * 86_400);
    for rel in b.verwaltung().keys() {
        std::fs::File::options().write(true).open(b.d.wurzel.join(rel)).unwrap().set_modified(vor_wochen).unwrap();
    }

    // PC 1 arbeitet weiter.
    std::thread::sleep(Duration::from_millis(5));
    a.bescheide_punkt(&erste, 1, Bescheid::Beabsichtigt, Some("Von PC 1 entschieden."));
    a.beschreibe("orte/hafen.png", "Hafen, von PC 1");
    bildangaben::entferne(&a.ki(), &a.bereich, "karten/nachtbild.png").unwrap();
    vorlagen::entferne(&a.ki(), &alte_vorlage.id).unwrap();
    profil.beschreibung = "Auf PC 1 geändert".into();
    profile::speichere(&a.ki(), profil).unwrap();
    let zweite = a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    a.gleiche_ab();

    // Jetzt geht PC 2 wieder an: Er sendet einen Auftrag und gleicht dabei ab.
    let start = b.beginne();
    let dritte = start.plan.akte.id.to_string();
    let sieht = Mutex::new(None);
    let waehrend = || {
        b.gleiche_ab();
        a.gleiche_ab();
        *sperre(&sieht) = Some((a.zeile(&dritte).stand, b.zeile(&dritte).stand, a.zeile(&dritte).kosten));
        // Auch PC 1 sendet zugleich, über denselben Zähler.
        a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    };
    b.fuehre_durch(&Dabei::senden(&waehrend), start);
    assert_eq!(*sperre(&sieht), Some((Zeilenstand::Anderswo, Zeilenstand::Begonnen, None)));
    bis_ruhe([&a, &b]);

    for p in [&a, &b] {
        assert_eq!(p.bescheide(&erste), [Bescheid::Beabsichtigt; 2], "von jedem PC einer");
        assert_eq!(p.entscheidungen(), ["Von PC 1 entschieden.", "Von PC 2 entschieden."]);
        for id in [&zweite, &dritte] {
            assert_eq!((p.zeile(id).stand, p.zeile(id).offen), (Zeilenstand::Fertig, 2));
        }
        let bilder = bildangaben::lies(&p.ki(), &p.bereich).unwrap().bilder;
        assert_eq!(bilder["orte/hafen.png"].beschreibung, "Hafen, von PC 1");
        assert!(bilder["karten/nachtbild.png"].entfernt, "Entferntes kommt nicht wieder");
        assert_eq!(vorlagen::alle(&p.ki()).unwrap().werte.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["Von PC 2"]);
        assert_eq!(profile::finde(Some(&p.ki()), LEKTOR).unwrap().beschreibung, "Auf PC 1 geändert");
    }
    let profildatei = format!("ki-verwaltung/profile/{LEKTOR}.json");
    assert!(b.ersetzte().contains(&profildatei), "die ältere Fassung bleibt auffindbar: {:?}", b.ersetzte());

    // Akten, Bücher und Server zählen dasselbe.
    a.melde_kosten();
    let stand = b.melde_kosten();
    let akten: Betrag = ordner::lies_alle::<Akte>(&a.ki().auftraege(&a.bereich)).unwrap().werte.iter().filter_map(|x| x.kosten).sum();
    assert_eq!((stand.verbraucht, stand.reserviert), (akten, 0));
    assert_eq!(a.gebucht() + b.gebucht(), akten);
    // Es bleibt dabei, auch nach einem Neustart.
    a.ort.kostenbuch().raeume_auf().unwrap();
    assert_eq!(a.melde_kosten().verbraucht, akten);
}

/// Während ein Auftrag unterwegs ist, wird eine Sicherung zurückgespielt.
#[test]
fn zurueckspielen_mitten_im_auftrag() {
    let w = starte();
    let [a, b] = zwei(&w);
    let erste = a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    let gut = text(&hafen_von(&a));
    let ohne_auftrag = a.sichere(&w);
    for mit_auftrag in [false, true] {
        let start = a.beginne();
        let id = start.plan.akte.id.to_string();
        let datei = if mit_auftrag { a.sichere(&w) } else { ohne_auftrag.clone() };
        bis_ruhe([&a, &b]);
        let (nr, satz) = if mit_auftrag { (2, "Zweite") } else { (1, "Erste") };
        b.bescheide_punkt(&erste, nr, Bescheid::Beabsichtigt, Some(satz));
        schreibe(&hafen_von(&b), &gut.replace("Der Hafen ist offen.", "Aus Versehen."));
        b.gleiche_ab();
        a.gleiche_ab();
        let waehrend = || {
            a.spiele_zurueck(&w, &datei);
            a.gleiche_ab();
        };
        a.fuehre_durch(&Dabei::senden(&waehrend), start);
        bis_ruhe([&a, &b]);
        for p in [&a, &b] {
            assert_eq!(p.zeile(&id).stand, Zeilenstand::Fertig, "der bezahlte Bericht ist da");
            assert_eq!(p.akte(&id).bericht.unwrap().funde.len(), 2);
            assert_eq!(p.entscheidungen(), if mit_auftrag { vec!["Erste", "Zweite"] } else { vec!["Erste"] }, "keine Entscheidung geht verloren");
            assert_eq!(text(&hafen_von(p)), gut, "die Welt ist die der Sicherung");
        }
    }
    b.melde_kosten();
    let stand = a.melde_kosten();
    assert_eq!((stand.verbraucht, stand.reserviert), (a.gebucht(), 0), "die Sicherung ändert nichts am Zähler");
}

fn hafen_von(p: &Pc) -> PathBuf {
    p.d.arbeitsbereich(p.bereich.als_str()).unwrap().artikel_ordner().join("Welt/Hafen.md")
}

/// Eine Ausfuhr von PC 1 kommt auf PC 2 hinein, während dort ein Auftrag läuft
/// und beide inzwischen weiterarbeiten.
#[test]
fn einspielen_mitten_im_auftrag() {
    let w = starte();
    let [a, b] = zwei(&w);
    let erste = a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    bis_ruhe([&a, &b]);
    let gut = text(&hafen_von(&a));
    let ausfuhr = a.d.exportiere(&w._tmp.path().join("Ausfuhr"), &[], &AtomicBool::new(false), &mut |_, _| {}).unwrap().datei;

    a.bescheide_punkt(&erste, 1, Bescheid::Beabsichtigt, Some("Von PC 1"));
    schreibe(&hafen_von(&a), &gut.replace("Der Hafen ist offen.", "Aus Versehen."));
    let zweite = a.pruefe_hafen(&Nachgestellt::neu());
    bis_ruhe([&a, &b]);
    b.bescheide_punkt(&erste, 2, Bescheid::Beabsichtigt, Some("Von PC 2"));
    schreibe(&hafen_von(&b), &gut);
    let start = b.beginne();
    let dritte = start.plan.akte.id.to_string();
    let waehrend = || {
        {
            let _halt = halte_alles_an(&b.z);
            b.d.spiele_ein(&ausfuhr, &b.basis(&w), &Sicherungseinstellung::default(), &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        }
        b.gleiche_ab();
    };
    b.fuehre_durch(&Dabei::senden(&waehrend), start);
    bis_ruhe([&a, &b]);
    for p in [&a, &b] {
        assert_eq!(p.entscheidungen(), ["Von PC 1", "Von PC 2"]);
        assert_eq!(p.zeile(&zweite).stand, Zeilenstand::Gescheitert);
        assert_eq!((p.zeile(&dritte).stand, p.bescheide(&dritte).len()), (Zeilenstand::Fertig, 2));
        assert_eq!(text(&hafen_von(p)), gut);
    }
    a.melde_kosten();
    assert_eq!(b.melde_kosten().verbraucht, a.gebucht() + b.gebucht());
}

/// Endgültig gelöscht auf einem PC, der andere ist wochenalt.
#[test]
fn endgueltig_geloescht_bleibt_geloescht_bis_jemand_es_zurueckspielt() {
    for zurueckspielen in [false, true] {
        let w = starte();
        let [a, b] = zwei(&w);
        a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
        a.beschreibe("orte/hafen.png", "Hafen");
        bis_ruhe([&a, &b]);
        let (vorher, datei) = (b.verwaltung(), b.sichere(&w));
        a.loesche_welt_endgueltig();
        a.gleiche_ab();
        assert!(!a.hat_welt() && a.verwaltung().is_empty());
        if zurueckspielen {
            b.spiele_zurueck(&w, &datei);
        }
        bis_ruhe([&a, &b]);
        for p in [&a, &b] {
            assert_eq!(p.hat_welt(), zurueckspielen);
            assert_eq!(p.verwaltung(), if zurueckspielen { vorher.clone() } else { BTreeMap::new() });
        }
    }
}

/// Endet ein Auftrag, nachdem der andere PC den Arbeitsbereich endgültig
/// gelöscht hat, zählt sein Preis weiter. Hat dieser PC das Löschen schon
/// geholt, entsteht kein Bericht ohne Welt.
#[test]
fn geloescht_waehrend_auf_dem_anderen_pc_ein_auftrag_laeuft() {
    let w = starte();
    let [a, b] = zwei(&w);
    let start = b.beginne();
    bis_ruhe([&a, &b]);
    let waehrend = || {
        a.loesche_welt_endgueltig();
        a.gleiche_ab();
        b.gleiche_ab();
        assert!(!b.hat_welt());
    };
    b.fuehre_durch(&Dabei::senden(&waehrend), start);
    assert!(b.z.ki.alle().is_empty(), "er endet, statt ewig zu warten");
    bis_ruhe([&a, &b]);
    assert!(a.verwaltung().is_empty() && b.verwaltung().is_empty());
    let stand = b.melde_kosten();
    assert!(stand.verbraucht > 0 && stand.verbraucht == b.gebucht() && stand.reserviert == 0);
}

/// Ein wochenalter PC spielt zurück, bevor er abgleicht. Dann gilt überall sein
/// Stand (docs/datenformat.md), auch für Akten. Die neueren Fassungen lassen
/// sich dort aber vollständig wiederherstellen.
#[test]
fn zurueckspielen_auf_dem_alten_pc_hebt_neuere_berichte_auf() {
    let w = starte();
    let [a, b] = zwei(&w);
    let datei = b.sichere(&w);
    let erste = a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    let start = a.beginne();
    let zweite = start.plan.akte.id.to_string();
    bis_ruhe([&a, &b]);
    a.fuehre_durch(&Nachgestellt::mit_antworten(vec![befund()]), start);
    a.bescheide_punkt(&erste, 1, Bescheid::Beabsichtigt, Some("Neu"));
    a.gleiche_ab();
    b.spiele_zurueck(&w, &datei);
    bis_ruhe([&a, &b]);
    for p in [&a, &b] {
        assert_eq!(p.akte(&zweite).stand, Aktenstand::Begonnen);
        assert_eq!(p.entscheidungen(), ["Neu"], "Entscheidungen behalten die neuere Fassung");
    }
    for e in b.d.geraete_ersetzt() {
        b.d.stelle_ersetzt_wieder_her(&e.id).unwrap().unwrap();
    }
    bis_ruhe([&a, &b]);
    for p in [&a, &b] {
        assert_eq!(p.bescheide(&zweite).len(), 2, "der bezahlte Bericht ist wieder da");
        assert_eq!(p.bescheide(&erste)[0], Bescheid::Beabsichtigt);
    }
}

/// Die Sicherung entstand, während ein Auftrag lief. Nach dem Zurückspielen
/// gilt ihre begonnene Akte (docs/ki-bauplan.md). Der Preis bleibt gezählt, und
/// der Bericht steht in der Sicherung vom Stand davor.
#[test]
fn eine_begonnene_akte_aus_der_sicherung_laesst_sich_zuruecknehmen() {
    let w = starte();
    let [a, b] = zwei(&w);
    let start = a.beginne();
    let id = start.plan.akte.id.to_string();
    let datei = a.sichere(&w);
    a.fuehre_durch(&Nachgestellt::mit_antworten(vec![befund()]), start);
    bis_ruhe([&a, &b]);
    let kosten = a.zeile(&id).kosten;
    assert!(kosten > Some(0));
    let vorher = a.spiele_zurueck(&w, &datei);
    bis_ruhe([&a, &b]);
    assert_eq!((a.zeile(&id).stand, a.zeile(&id).kosten), (Zeilenstand::Unterbrochen, kosten));
    a.spiele_zurueck(&w, &vorher);
    bis_ruhe([&a, &b]);
    for p in [&a, &b] {
        assert_eq!((p.zeile(&id).stand, p.bescheide(&id).len()), (Zeilenstand::Fertig, 2));
    }
    assert_eq!(a.melde_kosten().verbraucht, kosten.unwrap());
}

// ---------- Zähler über den ganzen Weg ----------

/// Abbrechen, Sperren und Abstürzen auf einem PC, während der andere zugleich
/// sendet und beide abgleichen. Akten, Bücher und Server bleiben einig.
#[test]
fn abbruch_sperre_und_absturz_neben_dem_anderen_pc() {
    let w = starte();
    let [a, b] = zwei(&w);
    let nebenan = || {
        b.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
        b.gleiche_ab();
        b.melde_kosten();
    };
    let brich_ab = |id: &str| brich_ab(&a.z, Ok(()), id).unwrap();

    // Vor dem Platz, beim Zählen und unterwegs.
    let start = a.beginne();
    let wartend = start.plan.akte.id.to_string();
    brich_ab(&wartend);
    let claude = Nachgestellt::neu();
    a.fuehre_durch(&claude, start);
    assert!(claude.gezaehlt.lock().unwrap().is_empty() && claude.gesendet.load(Ordering::SeqCst) == 0);
    let start = a.beginne();
    let gezaehlt = start.plan.akte.id.to_string();
    let tu = || {
        nebenan();
        brich_ab(&gezaehlt);
    };
    let claude = Dabei::zaehlen(&tu);
    a.fuehre_durch(&claude, start);
    assert_eq!(claude.claude.gesendet.load(Ordering::SeqCst), 0);
    let start = a.beginne();
    let unterwegs = start.plan.akte.id.to_string();
    let tu = || {
        nebenan();
        brich_ab(&unterwegs);
    };
    a.fuehre_durch(&Dabei::senden(&tu), start);
    for (id, bezahlt) in [(&wartend, false), (&gezaehlt, false), (&unterwegs, true)] {
        let z = a.zeile(id);
        assert_eq!((z.stand, z.kosten.unwrap() > 0), (Zeilenstand::Abgebrochen, bezahlt));
    }

    // Gesperrt, während Claude antwortet: Der Bericht wartet, der Preis nicht.
    let start = a.beginne();
    let gesperrt = start.plan.akte.id.to_string();
    std::thread::scope(|s| {
        s.spawn(|| a.fuehre_durch(&Dabei::senden(&|| a.sperre_app()), start));
        // PC 2 ruht so lange: Beide teilen sich hier im Programm den Schlüssel.
        warte_bis("wartet auf die Anmeldung", || a.z.ki.stufe(&gesperrt) == Some(Laufstufe::WartetAufAnmeldung));
        // Erst wieder anmelden, dann prüfen: Sonst wartet der Auftrag ewig.
        let (reserviert, abgleich) = (a.melde_kosten().reserviert, laufe(&a.z).is_some());
        for p in [&a, &b] {
            melde_an(&p.z, &p.d);
        }
        assert_eq!(reserviert, 0, "der Preis steht schon fest");
        assert!(!abgleich, "gesperrt gibt es keinen Abgleich");
    });
    nebenan();
    assert_eq!(a.zeile(&gesperrt).stand, Zeilenstand::Fertig);

    // Absturz unterwegs: Es zählt der Höchstpreis, und nur dieser PC weiß es.
    let start = a.beginne();
    let absturz = start.plan.akte.id.to_string();
    let platzt = || std::panic::panic_any("Probe");
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.fuehre_durch(&Dabei::senden(&platzt), start))).is_err());
    a.ort.kostenbuch().raeume_auf().unwrap();
    bis_ruhe([&a, &b]);
    let (hier, dort) = (a.zeile(&absturz), b.zeile(&absturz));
    assert_eq!((hier.stand, hier.hoechstpreis, dort.stand, dort.kosten), (Zeilenstand::Unterbrochen, true, Zeilenstand::Anderswo, None));

    a.melde_kosten();
    let stand = b.melde_kosten();
    let akten: Betrag = auftraege_mit_kosten(&a.z, &a.ort, a.bereich.als_str()).unwrap().akten.iter().filter_map(|x| x.kosten).sum();
    assert_eq!((stand.verbraucht, stand.reserviert), (akten, 0));
    assert_eq!(a.gebucht() + b.gebucht(), akten);
}

/// Beide PCs starten im selben Augenblick, das gemeinsame Limit reicht nur für
/// einen. Mitten darin beginnt der Zähler auf dem Server von vorn.
#[test]
fn gemeinsames_limit_und_neu_begonnener_zaehler_auf_dem_ganzen_weg() {
    let w = starte();
    let [a, b] = zwei(&w);
    let hoechstens = vorschau(&a.z, &a.ort, &a.wunsch()).unwrap().hoechstens;
    let limit = |l| a.ort.zaehler().unwrap().setze_limit(l, &AtomicBool::new(false)).unwrap();
    limit(hoechstens + hoechstens / 2);
    // Beide haben schon gezählt, wenn der erste reserviert.
    let treffen = std::sync::Barrier::new(2);
    let gesendet = AtomicU32::new(0);
    let ids: Vec<(String, u32)> = std::thread::scope(|s| {
        let faeden: Vec<_> = [&a, &b]
            .into_iter()
            .map(|p| {
                let (treffen, gesendet) = (&treffen, &gesendet);
                s.spawn(move || {
                    let zaehlen = || drop(treffen.wait());
                    // Wer sendet, hält seinen Höchstpreis, bis der andere fertig ist.
                    let senden = || {
                        gesendet.fetch_add(1, Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(1500));
                    };
                    let claude = Dabei { beim_zaehlen: &zaehlen, beim_senden: &senden, claude: Nachgestellt::mit_antworten(vec![befund()]) };
                    let id = p.pruefe_hafen(&claude);
                    (id, claude.claude.gesendet.load(Ordering::SeqCst))
                })
            })
            .collect();
        faeden.into_iter().map(|f| f.join().unwrap()).collect()
    });
    assert_eq!(gesendet.load(Ordering::SeqCst), 1);
    bis_ruhe([&a, &b]);
    for (p, (id, gesendet)) in [&a, &b].into_iter().zip(&ids) {
        let z = p.zeile(id);
        if *gesendet == 1 {
            assert_eq!(z.stand, Zeilenstand::Fertig);
        } else {
            assert_eq!((z.stand, z.kosten), (Zeilenstand::Gescheitert, Some(0)));
            assert!(z.meldung.as_deref().unwrap().contains("gemeinsamen Monatslimit"), "{:?}", z.meldung);
        }
    }

    // Der Zähler des Servers ist weg, während beide unterwegs sind.
    limit(70 * kaiserreich_kern::ki::preise::DOLLAR);
    a.melde_kosten();
    b.melde_kosten();
    let waehrend_b = || std::fs::remove_file(w.dienstdaten.join("ki/kosten.json")).unwrap();
    let waehrend_a = || {
        b.pruefe_hafen(&Dabei::senden(&waehrend_b));
    };
    a.pruefe_hafen(&Dabei::senden(&waehrend_a));
    b.melde_kosten();
    a.melde_kosten();
    let stand = b.melde_kosten();
    assert_eq!((stand.verbraucht, stand.reserviert), (a.gebucht() + b.gebucht(), 0), "beide melden ihren Teil nach");
}

// ---------- Der Server steht auf einem anderen Stand ----------

/// Der Server ist neu aufgesetzt und noch leer: Kein PC darf deshalb seine
/// Welt löschen.
#[test]
fn ein_leerer_server_loescht_nichts() {
    let w = starte();
    let [a, b] = zwei(&w);
    let id = a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    bis_ruhe([&a, &b]);
    std::fs::remove_dir_all(w.dienstdaten.join("geraete")).unwrap();
    let x = a.gleiche_ab();
    assert_eq!(x.geloescht, Vec::<String>::new());
    assert!(a.hat_welt() && hafen_von(&a).is_file());
    assert_eq!(a.zeile(&id).stand, Zeilenstand::Fertig);
    bis_ruhe([&a, &b]);
    assert!(b.hat_welt());
}

/// Die Rück-Sicherung kommt über die echten Wege auf einen neuen Dienst. Was
/// seither auf den PCs entstand, darf der ältere Stand nicht überschreiben.
#[test]
fn eine_rueck_sicherung_des_servers_nimmt_den_pcs_nichts() {
    let w = starte();
    let [a, b] = zwei(&w);
    let erste = a.pruefe_hafen(&Nachgestellt::mit_antworten(vec![befund()]));
    bis_ruhe([&a, &b]);
    let agent = crate::fernkonten::agent_mit(false, 30);
    let (adresse, ausweis) = (format!("{}/admin/sicherung", w.adresse), format!("Bearer {}", w.zugang.schluessel));
    let alt = agent.get(&adresse).header("Authorization", &ausweis).call().unwrap().body_mut().read_to_vec().unwrap();

    schreibe(&hafen_von(&a), &text(&hafen_von(&a)).replace("Der Hafen ist offen.", "Neuer Text."));
    a.bescheide_punkt(&erste, 1, Bescheid::Beabsichtigt, Some("Neue Entscheidung"));
    let zweite = a.pruefe_hafen(&Nachgestellt::neu());
    bis_ruhe([&a, &b]);

    std::fs::remove_dir_all(&w.dienstdaten).unwrap();
    let antwort = agent.put(&adresse).header("Authorization", &ausweis).send(&alt[..]).unwrap();
    assert_eq!(antwort.status().as_u16(), 200);
    for p in [&a, &b] {
        p.gleiche_ab();
    }
    for p in [&a, &b] {
        assert!(text(&hafen_von(p)).contains("Neuer Text.") || p.d.geraetekonflikte().iter().any(|k| k.fern.contains("Neuer Text.")));
        assert_eq!(p.entscheidungen(), ["Neue Entscheidung"]);
        assert_eq!(p.bescheide(&erste)[0], Bescheid::Beabsichtigt);
        assert_eq!(p.zeile(&zweite).stand, Zeilenstand::Gescheitert);
    }
}

/// Der zweite PC war aus, als der erste zuletzt etwas änderte, und dann ist
/// der Server leer: Nach einer Runde ist Ruhe, die Wahl hält, Gelöschtes
/// bleibt gelöscht, und Neues kommt an.
#[test]
fn nach_einem_leeren_server_kommen_verschiedene_pcs_zur_ruhe() {
    let w = starte();
    let [a, b] = zwei(&w);
    bis_ruhe([&a, &b]);
    let aendere = |p: &Pc, von: &str, nach: &str| {
        assert!(text(&hafen_von(p)).contains(von));
        schreibe(&hafen_von(p), &text(&hafen_von(p)).replace(von, nach));
    };
    let fassung = || serde_json::from_slice::<serde_json::Value>(&std::fs::read(w.dienstdaten.join("geraete/stand.json")).unwrap()).unwrap()["version"].as_u64().unwrap();
    // Eine Runde, danach entsteht keine Fassung mehr.
    let ruhig = |was: &str| {
        for p in [&a, &b] {
            p.gleiche_ab();
        }
        let vorher = fassung();
        for p in [&a, &b, &a, &b] {
            let x = p.gleiche_ab();
            assert!(x.konflikte.is_empty(), "{was}: derselbe Konflikt noch einmal");
        }
        assert_eq!(fassung(), vorher, "{was}: keine neue Fassung");
        assert_eq!(text(&hafen_von(&a)), text(&hafen_von(&b)), "{was}");
    };
    aendere(&a, "Der Hafen ist offen.", "Neuer Text.");
    a.gleiche_ab();
    std::fs::remove_dir_all(w.dienstdaten.join("geraete")).unwrap();
    ruhig("nach dem Zurücksetzen");
    let k = b.d.geraetekonflikte();
    assert_eq!(k.len(), 1);
    assert!(k[0].fern.contains("Neuer Text."));
    b.d.loese_geraetekonflikt(&k[0].id, Some(&k[0].fern)).unwrap();
    ruhig("nach der Wahl");
    assert!(text(&hafen_von(&a)).contains("Neuer Text.") && b.d.geraetekonflikte().is_empty());
    aendere(&a, "Neuer Text.", "Noch neuer.");
    ruhig("nach dem Ändern");
    assert!(text(&hafen_von(&b)).contains("Noch neuer."));
    std::fs::remove_file(hafen_von(&b)).unwrap();
    for p in [&b, &a, &b, &a] {
        p.gleiche_ab();
        assert!(!hafen_von(p).exists(), "Gelöschtes bleibt gelöscht");
    }
}

/// 0.6.23: Auch ein leerer Dateiordner reist zum zweiten PC der Spielleitung.
/// Ändern beide zugleich etwas anderes, gilt beides.
#[test]
fn leere_dateiordner_reisen_zum_zweiten_pc() {
    use kaiserreich_kern::kampagne::{Dateiordner, Kampagne, Kampagnenordner};
    let w = starte();
    let [a, b] = zwei(&w);
    let wer = |geraet| kaiserreich_kern::bogen::Schreiber { wer: "spielleitung", geraet };
    let ordner = |pc: &Pc| Kampagnenordner::neu(&pc.d).unwrap();
    let neu = |id: &str, im: &str, name: &str| Dateiordner { id: id.into(), im: im.into(), name: name.into(), ..Default::default() };
    let k = Kampagne { dateiordner: vec![neu("o1", "", "Karten"), neu("o2", "o1", "Noch leer")], ..Kampagne::neu("Nebelmoor") };
    let k = ordner(&a).speichere(None, &k, wer("pc1")).unwrap();
    a.gleiche_ab();
    b.gleiche_ab();
    let drueben = ordner(&b).lies(&k.id).unwrap();
    assert_eq!(drueben.dateiordner.iter().map(|o| (o.name.as_str(), o.im.as_str())).collect::<Vec<_>>(), [("Karten", ""), ("Noch leer", "o1")]);

    let mut umbenannt = drueben.clone();
    umbenannt.dateiordner[1].name = "Immer noch leer".into();
    ordner(&b).speichere(Some(&drueben), &umbenannt, wer("pc2")).unwrap();
    let mut dazu = k.clone();
    dazu.dateiordner.push(neu("o3", "", "Briefe"));
    ordner(&a).speichere(Some(&k), &dazu, wer("pc1")).unwrap();
    for pc in [&a, &b, &a, &b] {
        pc.gleiche_ab();
    }
    for pc in [&a, &b] {
        let mut namen: Vec<_> = ordner(pc).lies(&k.id).unwrap().dateiordner.into_iter().map(|o| o.name).collect();
        namen.sort();
        assert_eq!(namen, ["Briefe", "Immer noch leer", "Karten"]);
    }
}
