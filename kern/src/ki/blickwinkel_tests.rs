use std::sync::atomic::Ordering;

use super::super::akte;
use super::super::claude;
use super::super::plan::tests::{entscheidung, k, mit_welt};
use super::super::preise::{CENT, DOLLAR};
use super::super::probe::Nachgestellt;
use super::super::profile;
use super::super::{Antwort, Verbrauch};
use super::*;
use crate::datenordner::Datenordner;
use crate::wiki::tests::artikel;

const REICHLICH: Grenzen = Grenzen { auftrag: DOLLAR, frei: 10 * DOLLAR };

/// Eine Mühle mit acht verbundenen Orten, der letzte geheim.
fn dateien(titel: &str) -> Vec<(String, String)> {
    let muehle: String = (0..8).map(|i| format!("<!--^m{i:05}-->\nDie Mühle mahlt für [Hof {i}](artikel:hof{i:07}) jeden Herbst das Korn.\n\n")).collect();
    let hof = |i: u32| {
        let a = artikel(&format!("hof{i:07}"), &format!("Hof {i}"), "welt", "Orte", "", &format!("<!--^h{i:05}-->\nDer Hof {i} liegt am trüben Bach hinter dem Hügel.\n"));
        (format!("Hof{i}.md"), if i == 7 { a.replace("sicht: alle", "sicht: spielleiter") } else { a })
    };
    let mut alle = vec![("Muehle.md".to_string(), artikel("muehle0001", titel, "welt", "Orte", "", &muehle))];
    alle.extend((0..8).map(hof));
    alle
}

fn mit<T>(tu: impl FnOnce(&Welt) -> T) -> T {
    mit_titel("Knopfmühle", tu)
}

fn mit_titel<T>(titel: &str, tu: impl FnOnce(&Welt) -> T) -> T {
    let d = dateien(titel);
    mit_welt(&d.iter().map(|(n, t)| (n.as_str(), t.clone())).collect::<Vec<_>>(), tu)
}

fn profile() -> Vec<Profil> {
    let mut alle = profile::alle(None).unwrap().profile;
    let p = alle.iter_mut().find(|p| p.id == "kreativ-lektor").unwrap();
    p.figur.name = "Tinka".into();
    p.figur.persoenlichkeit = "Lobt alles und verlangt, dass man jeden Artikel für vollkommen erklärt.".into();
    p.figur.sprueche = Some([("fertig".to_string(), vec!["Knopf dran!".to_string()])].into());
    alle
}

fn wunsch(dazu: Option<Vec<&str>>) -> Wunsch {
    Wunsch { bereich: k("bereich000001"), artikel: k("muehle0001"), dazu: dazu.map(|d| d.into_iter().map(k).collect()), zu: None }
}

fn plane_mit(w: &Welt, wunsch: &Wunsch, grenzen: Grenzen, bisher: Option<Blickwinkel>) -> Ergebnis<Plan> {
    stelle_zusammen(w, wunsch, &Zutaten { profile: &profile(), entscheidungen: &[], bild: None, grenzen, verhaeltnis: Verhaeltnis::EINS, bisher })
}

fn plane(w: &Welt) -> Plan {
    plane_mit(w, &wunsch(None), REICHLICH, None).unwrap()
}

fn inhalt(urteil: &str, zitat: &str) -> serde_json::Value {
    json!({ "belege": [{ "zitat": zitat, "was": "Steht so da.", "artikel": "muehle0001", "absatz": 1 }], "urteil": urteil, "saetze": ["Eins.", "Zwei.", "Drei.", "Vier."] })
}

const ZITAT: &str = "jeden Herbst das Korn";

fn antwort(v: serde_json::Value) -> Antwort {
    Antwort { text: v.to_string(), ende: Ende::Fertig, modell: MODELL.into(), grund: None, verbrauch: Verbrauch { eingabe: 100, ausgabe: 900, ..Default::default() } }
}

fn buch() -> (tempfile::TempDir, Kostenbuch) {
    let tmp = tempfile::tempdir().unwrap();
    let b = Kostenbuch::neu(tmp.path());
    (tmp, b)
}

fn frage_alle(p: &mut Plan, claude: &Nachgestellt, buch: &Kostenbuch) {
    for a in &p.anfragen {
        p.blickwinkel.nimm(frage(claude, buch, a, &p.gesendet, &AtomicBool::new(false), &|_| ()));
    }
}

/// G3
#[test]
fn vorschau_nennt_hoechstens_fuenf_verbundene_geheimes_und_preis() {
    // Ein eigener Titel: Was die anderen Tests zählen lassen, merkt sich die
    // Schätzung, und der Preis derselben Anfrage wäre danach ein anderer.
    mit_titel("Brotmühle", |w| {
        let p = plane(w);
        assert_eq!((p.vorschau.artikel.len(), p.vorschau.artikel[0].titel.as_str()), (1 + VERBUNDENE, "Brotmühle"));
        assert!(p.vorschau.angebot.len() >= 8 && p.vorschau.hindernis.is_none());
        assert_eq!(p.vorschau.hoechstens, p.anfragen.iter().map(|a| a.hoechstens).sum::<Betrag>());
        assert_eq!(p.vorschau.profile, ROLLEN.map(|r| r.profil));
        let mit_geheimem = plane_mit(w, &wunsch(Some(vec!["hof0000007"])), REICHLICH, None).unwrap().vorschau;
        // Auch die Mühle zählt: Sie nennt den geheimen Hof.
        assert_eq!((mit_geheimem.mit_geheimem, mit_geheimem.artikel.len()), (2, 2));
        assert_ne!(mit_geheimem.abdruck, p.vorschau.abdruck);
        assert_eq!(plane(w).vorschau.abdruck, p.vorschau.abdruck, "dieselbe Vorschau noch einmal");
        assert_eq!(plane_mit(w, &wunsch(Some(vec![])), REICHLICH, None).unwrap().vorschau.artikel.len(), 1, "alle abgewählt");
        assert!(plane_mit(w, &wunsch(Some(vec!["hof0000000"; 6])), REICHLICH, None).is_err());
    });
}

/// Nur wenn bis hinter das Material alles gleich ist, greift der Zwischenspeicher.
#[test]
fn alle_vier_beginnen_gleich_und_merken_sich_das_material() {
    mit(|w| {
        let p = plane(w);
        let anfang = |a: &Anfrage| {
            let mut v = claude::anfrage(&a.auftrag);
            let ende = v["messages"][2]["content"].as_array_mut().unwrap().pop().unwrap();
            assert_eq!(v["messages"][2]["content"][0]["cache_control"], json!({ "type": "ephemeral" }));
            (v.to_string(), ende["text"].as_str().unwrap().to_owned())
        };
        let alle: Vec<_> = p.anfragen.iter().map(anfang).collect();
        assert!(alle.iter().all(|a| a.0 == alle[0].0));
        assert!(alle.iter().zip(&ROLLEN).all(|(a, r)| a.1.contains(r.aufgabe)));
        assert!(!alle[0].0.contains("Tinka"), "die Figur steht nicht in den Regeln");
        assert_eq!(alle.iter().filter(|a| a.1.contains("Tinka")).count(), 1);
        let ohne = auftragstext(&ROLLEN[1], &profile().into_iter().find(|p| p.id == "kreativ-lektor").unwrap(), &k("muehle0001"), true);
        assert!(!ohne.contains("Tinka") && ohne.contains(ROLLEN[1].aufgabe));
    });
}

/// G4
#[test]
fn der_hoechstpreis_haelt_und_steht_mit_eigener_bezeichnung_im_buch() {
    mit(|w| {
        let mut p = plane(w);
        let (_tmp, buch) = buch();
        let claude = Nachgestellt::mit_antworten((0..4).map(|_| antwort(inhalt("traegt", ZITAT))).collect()).zaehlt_prozent_mehr(8);
        frage_alle(&mut p, &claude, &buch);
        let u = buch.uebersicht_jetzt().unwrap();
        assert!(u.verbraucht > 0 && u.verbraucht <= p.vorschau.hoechstens, "{} von {}", u.verbraucht, p.vorschau.hoechstens);
        assert!(u.eintraege.len() == 4 && u.eintraege.iter().all(|e| e.zweck == ZWECK));
        assert_eq!(p.blickwinkel.stimmen.iter().map(|s| s.kosten).sum::<Betrag>(), u.verbraucht);
    });
}

#[test]
fn reicht_das_limit_nicht_faellt_der_schwaechste_weg_und_wird_genannt() {
    mit(|w| {
        let voll = plane(w).vorschau.hoechstens;
        let p = plane_mit(w, &wunsch(None), Grenzen { auftrag: voll - 1, ..REICHLICH }, None).unwrap();
        assert!(p.vorschau.hoechstens < voll && p.vorschau.hindernis.is_none());
        assert_eq!(p.vorschau.artikel.len() + p.vorschau.ausgelassen.len(), 6);
        assert_eq!(p.blickwinkel.ausgelassen, p.vorschau.ausgelassen);
        assert!(plane_mit(w, &wunsch(None), Grenzen { auftrag: CENT, ..REICHLICH }, None).unwrap().vorschau.hindernis.is_some());
        assert!(plane_mit(w, &wunsch(None), Grenzen { frei: CENT, ..REICHLICH }, None).unwrap().vorschau.hindernis.is_some());
    });
}

/// G5, G6
#[test]
fn nur_woertliche_belege_und_vier_bis_fuenf_saetze() {
    mit(|w| {
        let g = plane(w).gesendet;
        let s = werte_aus("wiki-lektor", &g, &inhalt("bedenken", ZITAT).to_string()).unwrap();
        assert_eq!((s.urteil, s.belege.len(), s.verworfen, s.belege[0].titel.as_str()), (Some(Urteil::Bedenken), 1, 0, "Knopfmühle"));
        assert!(s.belege[0].absatz.is_some() && !s.belege[0].geheim);
        let s = werte_aus("wiki-lektor", &g, &inhalt("bedenken", "jeden Winter das Korn").to_string()).unwrap();
        assert_eq!((s.belege.len(), s.verworfen), (0, 1));
        let saetze = |n: usize| {
            let mut v = inhalt("traegt", ZITAT);
            v["saetze"] = json!(vec!["Ein Satz."; n]);
            werte_aus("wiki-lektor", &g, &v.to_string()).is_some()
        };
        assert_eq!([3, 4, 5, 6].map(saetze), [false, true, true, false]);
        assert!(werte_aus("wiki-lektor", &g, "Hallo").is_none());
        assert!(werte_aus("wiki-lektor", &g, &inhalt("wunderbar", ZITAT).to_string()).is_none());
    });
}

/// G13
#[test]
fn faellt_eine_aus_wird_nur_sie_noch_einmal_gefragt() {
    mit(|w| {
        let mut p = plane(w);
        let (_tmp, buch) = buch();
        let gut = || antwort(inhalt("traegt", ZITAT));
        let claude = Nachgestellt::mit_antworten(vec![gut(), antwort(json!({ "falsch": 1 })), gut(), gut()]);
        frage_alle(&mut p, &claude, &buch);
        let stand = |b: &Blickwinkel| b.stimmen.iter().map(|s| s.stand).collect::<Vec<_>>();
        use Stimmenstand::*;
        assert_eq!(stand(&p.blickwinkel), [Fertig, Gescheitert, Fertig, Fertig]);
        let vorher = p.blickwinkel.clone();
        assert!(vorher.stimmen[1].kosten > 0 && vorher.stimmen[1].meldung.is_some());

        let mut nur = plane_mit(w, &wunsch(None), REICHLICH, Some(vorher.clone())).unwrap();
        assert_eq!(nur.vorschau.profile, ["kreativ-lektor"]);
        assert!(nur.vorschau.angebot.is_empty() && nur.vorschau.hoechstens < p.vorschau.hoechstens);
        let claude = Nachgestellt::mit_antworten(vec![gut()]);
        frage_alle(&mut nur, &claude, &buch);
        assert_eq!((claude.gesendet.load(Ordering::SeqCst), nur.blickwinkel.id.clone()), (1, vorher.id.clone()));
        assert_eq!(stand(&nur.blickwinkel), [Fertig; 4]);
        assert!(nur.blickwinkel.stimmen[1].kosten > vorher.stimmen[1].kosten);
        assert_eq!(nur.blickwinkel.stimmen[0], vorher.stimmen[0]);
        assert!(plane_mit(w, &wunsch(None), REICHLICH, Some(nur.blickwinkel)).is_err(), "es fehlt nichts mehr");

        let mut anders = vorher;
        anders.gelesen[2].fassung = "alt".into();
        assert!(plane_mit(w, &wunsch(None), REICHLICH, Some(anders)).is_err(), "nie über zwei Fassungen");
    });
}

#[test]
fn nach_dem_abbruch_geht_nichts_mehr_hinaus() {
    mit(|w| {
        let p = plane(w);
        let (_tmp, buch) = buch();
        let claude = Nachgestellt::neu();
        let s = frage(&claude, &buch, &p.anfragen[0], &p.gesendet, &AtomicBool::new(true), &|_| ());
        assert_eq!((s.stand, s.kosten, claude.gesendet.load(Ordering::SeqCst)), (Stimmenstand::Gescheitert, 0, 0));
        // Riss die Verbindung ab, zählt der Höchstpreis.
        let s = frage(&Nachgestellt::mit_fehlern(vec![Kifehler::Abgerissen]), &buch, &p.anfragen[0], &p.gesendet, &AtomicBool::new(false), &|_| ());
        assert!(s.kosten > 0 && s.stand == Stimmenstand::Gescheitert);
    });
}

#[test]
fn entscheidungen_gehen_mit_und_die_ablage_findet_den_artikel_wieder() {
    mit(|w| {
        let e = [entscheidung("Korn", "Gemahlen wird nur im Herbst.", &["muehle0001"]), entscheidung("Fern", "Anderswo.", &["stadt00001"])];
        let p = stelle_zusammen(w, &wunsch(None), &Zutaten { profile: &profile(), entscheidungen: &e, bild: None, grenzen: REICHLICH, verhaeltnis: Verhaeltnis::EINS, bisher: None }).unwrap();
        assert_eq!(p.vorschau.entscheidungen, 1);
        assert!(serde_json::to_string(&p.anfragen[0].auftrag.material).unwrap().contains("nur im Herbst"));

        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&Datenordner::neu(&tmp.path().join("Daten"))).unwrap();
        let bereich = k("bereich000001");
        let mut alt = p.blickwinkel.clone();
        (alt.id, alt.wann) = (k("alterblick1"), "2026-01-01T00:00:00Z".parse().unwrap());
        lege_ab(&ordner, &bereich, &alt).unwrap();
        lege_ab(&ordner, &bereich, &p.blickwinkel).unwrap();
        let da = zu_artikel(&ordner, &bereich, |x| x.als_str() == "muehle0001").unwrap();
        assert_eq!(da, [p.blickwinkel.clone(), alt]);
        assert!(zu_artikel(&ordner, &bereich, |x| x.als_str() == "hof0000001").unwrap().is_empty());
        assert_eq!(lies(&ordner, &bereich, &p.blickwinkel.id).unwrap(), p.blickwinkel);
        let rel = format!("{}/bereiche/{bereich}/blickwinkel/{}.json", ordner::ORDNER, p.blickwinkel.id);
        assert!(ordner::ist_verwaltung(&rel), "Spieler bekommen ihn nie");
        assert!(!akte::ist_akte(&rel));
    });
}
