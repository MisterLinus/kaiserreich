use std::sync::atomic::Ordering;

use super::super::preise;
use super::super::probe::Nachgestellt;
use super::super::profile;
use super::super::{Antwort, Verbrauch};
use super::*;
use crate::datenordner::Datenordner;

const AKTE: &str = "akte000001";
const BEREICH: &str = "bereich001";

fn k(t: &str) -> Kennung {
    Kennung::parse(t).unwrap()
}

/// Eine erfundene Figur.
fn tinka() -> Profil {
    let mut p = profile::finde(None, "wiki-lektor").unwrap();
    p.figur.name = "Tinka".into();
    p.figur.persoenlichkeit = "Fröhlich und zerstreut.".into();
    p.figur.sprachstil = "Redet von Knöpfen.".into();
    p.figur.begruessungen = vec!["Hallo, Knopf!".into()];
    p.figur.sprueche = Some([("angenommen".to_string(), vec!["Angenäht!".to_string(), "{anzahl} Knöpfe".into()])].into());
    p.figur.ausfuehrlichkeit = Ausfuehrlichkeit::Ausfuehrlich;
    p
}

/// Ein fertiger Bericht mit so vielen Funden. Der letzte ist ein Widerspruch.
fn akte(funde: u32) -> Akte {
    let fund = |nr| {
        json!({ "nr": nr, "stufe": if nr == funde { "widerspruch" } else { "hinweis" }, "titel": format!("Fund {nr}"), "erklaerung": "GEHEIMTEXT", "stellen": [], "bescheid": "offen", "bescheid_am": null })
    };
    serde_json::from_value(json!({
        "format": 1, "id": AKTE, "anbieter": "Claude", "blick": "alles", "fehler": null, "ausgelassen": [], "profil_name": "Wiki-Lektor", "modell": MODELL,
        "wunsch": { "bereich": BEREICH, "art": "widerspruch", "profil": "wiki-lektor", "artikel": "muehle0001" },
        "begonnen": "2026-12-01T10:00:00Z", "beendet": "2026-12-01T10:01:00Z", "stand": "fertig", "meldung": null,
        "kosten": 5, "hoechstens": 9, "entscheidungen": [],
        "artikel": [{ "kennung": "muehle0001", "titel": "Mühle 7", "fassung": "x", "grund": "geprueft", "geheim": false }],
        "bericht": { "modell": MODELL, "zusammenfassung": "GEHEIMTEXT", "funde": (1..=funde).map(fund).collect::<Vec<_>>(), "vorschlaege": [], "bilder": [], "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 } },
    }))
    .unwrap()
}

fn antwort(text: serde_json::Value) -> Antwort {
    Antwort { text: text.to_string(), ende: Ende::Fertig, modell: MODELL.into(), grund: None, verbrauch: Verbrauch { eingabe: 900, ausgabe: 1200, ..Default::default() } }
}

fn saetze(nr: u32) -> serde_json::Value {
    json!({ "nr": nr, "angenommen": format!("Knopf ja {}", "a".repeat(nr as usize)), "abgelehnt": format!("Knopf nein {}", "b".repeat(nr as usize)), "falsch_verstanden": format!("Oh {}", "c".repeat(nr as usize)), "aendere_selbst": format!("Bitte {}", "d".repeat(nr as usize)) })
}

fn gute_antwort(punkte: u32) -> Antwort {
    antwort(json!({ "bericht": "Fertig genäht!", "punkte": (1..=punkte).map(saetze).collect::<Vec<_>>(), "begruessungen": ["Na, Zwirn?"], "gestartet": ["Ich fädle ein."] }))
}

struct Aufbau {
    _tmp: tempfile::TempDir,
    ordner: Kiordner,
    buch: Kostenbuch,
}

fn aufbau() -> Aufbau {
    let tmp = tempfile::tempdir().unwrap();
    let ordner = Kiordner::neu(&Datenordner::neu(&tmp.path().join("Daten"))).unwrap();
    Aufbau { ordner, buch: Kostenbuch::neu(&tmp.path().join("Kosten")), _tmp: tmp }
}

impl Aufbau {
    fn hole(&self, claude: &Nachgestellt, funde: u32) -> Option<Reaktionen> {
        hole(claude, &self.buch, &self.ordner, &akte(funde), &tinka())
    }
}

#[test]
fn saetze_landen_am_richtigen_punkt_und_nichts_geheimes_geht_mit() {
    let a = aufbau();
    let claude = Nachgestellt::mit_antworten(vec![gute_antwort(2)]);
    let r = a.hole(&claude, 2).unwrap();
    assert_eq!(r.bericht.as_deref(), Some("Fertig genäht!"));
    // Der Widerspruch steht im Bericht oben, also ist er die Nummer 1.
    assert_eq!(r.punkte.iter().map(|p| (p.was, p.nr)).collect::<Vec<_>>(), [(Wo::Fund, 2), (Wo::Fund, 1)]);
    assert_eq!(r.punkte[0].saetze["angenommen"], "Knopf ja a");
    assert_eq!(r.punkte[0].saetze.len(), 4);
    let gesendet = claude.erhalten.lock().unwrap();
    let g = &gesendet[0];
    assert!(g.material.is_empty() && g.bilder.is_empty());
    assert!(!g.text.contains("GEHEIMTEXT") && !g.anweisung.contains("Tinka"));
    for da in ["Tinka", "Redet von Knöpfen.", "Angenäht!", "Mühle 7", "Fund 1", "Widerspruch"] {
        assert!(g.text.contains(da), "{da}");
    }
    assert!(!g.text.contains("{anzahl}"));
    // F16: eigener Zweck, im Monat mitgezählt.
    let u = a.buch.uebersicht_jetzt().unwrap();
    assert_eq!((u.eintraege.len(), u.eintraege[0].zweck.as_str(), u.verbraucht), (1, ZWECK, r.kosten));
    assert!(r.kosten > 0 && u.eintraege[0].akte.is_none());
}

#[test]
fn hoechstpreis_reicht_auch_fuer_zehn_punkte() {
    let a = stelle_zusammen(&akte(14), akte(14).bericht.as_ref().unwrap(), &tinka());
    assert_eq!(a.gemeint.len(), PUNKTE);
    assert!(preise::hoechstpreis(MODELL, 3000, a.auftrag.laengste_antwort).unwrap() <= HOECHSTENS);
    assert!(a.auftrag.text.contains("\"anzahl_punkte\": 14"));
    // „Normal“ spricht nur zum fertigen Bericht.
    let mut leise = tinka();
    leise.figur.ausfuehrlichkeit = Ausfuehrlichkeit::Normal;
    assert!(stelle_zusammen(&akte(3), akte(3).bericht.as_ref().unwrap(), &leise).gemeint.is_empty());
}

#[test]
fn unbrauchbare_saetze_fallen_einzeln_weg() {
    let a = aufbau();
    let krumm = json!({ "nr": 1, "angenommen": "99 Knöpfe!", "abgelehnt": "Sieh https://x.de", "falsch_verstanden": "**Oh**", "aendere_selbst": "Fertig, genäht" });
    let fremd = json!({ "nr": 9, "angenommen": "a", "abgelehnt": "b", "falsch_verstanden": "c", "aendere_selbst": "d" });
    let text = json!({ "bericht": "Fertig genäht!", "punkte": [krumm, fremd], "begruessungen": ["x".repeat(201), "Mühle 7 grüßt."], "gestartet": [" "] });
    let r = a.hole(&Nachgestellt::mit_antworten(vec![antwort(text)]), 1).unwrap();
    // „Fertig, genäht“ ist derselbe Satz wie der zum Bericht.
    assert_eq!((r.bericht.as_deref(), r.punkte.len(), r.begruessungen, r.gestartet), (Some("Fertig genäht!"), 0, vec!["Mühle 7 grüßt.".to_string()], vec![]));
}

#[test]
fn fruehere_saetze_kommen_nicht_wieder() {
    let a = aufbau();
    let r = a.hole(&Nachgestellt::mit_antworten(vec![gute_antwort(1)]), 1).unwrap();
    lege_ab(&a.ordner, &k(BEREICH), &r).unwrap();
    assert_eq!(zu(&a.ordner, &k(BEREICH), &k(AKTE)), Some(r.clone()));
    let noch = a.hole(&Nachgestellt::mit_antworten(vec![gute_antwort(1)]), 1).unwrap();
    assert!(noch.bericht.is_none() && noch.punkte.is_empty() && noch.begruessungen.is_empty());
    assert_eq!(vorrat(&a.ordner)["wiki-lektor"], Vorrat { begruessungen: r.begruessungen, gestartet: r.gestartet });
}

/// F18: Jeder Fehler endet still, bezahlt wird nur, was hinausging.
#[test]
fn fehler_bleiben_ohne_folgen() {
    let a = aufbau();
    assert!(a.hole(&Nachgestellt::mit_fehlern(vec![Kifehler::GuthabenLeer]), 1).is_none());
    assert_eq!(a.buch.im_monat(ZWECK).unwrap(), 0);
    let r = a.hole(&Nachgestellt::neu(), 1).unwrap();
    assert!(r.bericht.is_none() && r.punkte.is_empty() && r.kosten > 0, "unbrauchbar, aber bezahlt");
}

/// F15 und F16.
#[test]
fn feste_sprueche_und_limits_senden_nichts() {
    let a = aufbau();
    let claude = Nachgestellt::neu();
    let still = |was: &str| {
        assert!(a.hole(&claude, 1).is_none(), "{was}");
        assert_eq!(claude.gesendet.load(Ordering::SeqCst) + claude.gezaehlt.lock().unwrap().len() as u32, 0, "{was}");
    };
    let r = Reaktionen { format: FORMAT, akte: k(AKTE), profil: "wiki-lektor".into(), wann: a.buch.jetzt(), kosten: 2 * DOLLAR + 95 * CENT, bericht: Some("Da!".into()), punkte: vec![], begruessungen: vec!["Hu!".into()], gestartet: vec![] };
    // Von einem anderen Gerät, hier steht davon nichts im Buch.
    lege_ab(&a.ordner, &k(BEREICH), &r).unwrap();
    still("eigenes Limit");
    stelle_ein(&a.ordner, Quelle::Fest, 9 * DOLLAR).unwrap();
    still("feste Sprüche");
    assert!(zu(&a.ordner, &k(BEREICH), &k(AKTE)).is_none() && vorrat(&a.ordner).is_empty());
    assert_eq!(stelle_ein(&a.ordner, Quelle::Claude, u64::MAX).unwrap().limit, HOECHSTES_LIMIT);
    assert!(zu(&a.ordner, &k(BEREICH), &k(AKTE)).is_some());
    // Der nächste Auftrag muss danach noch ganz ins Monatslimit passen.
    let limits = |monat| a.buch.setze_limits(super::super::kosten::Limits { monat, auftrag: DOLLAR }).unwrap();
    limits(DOLLAR + HOECHSTENS - 1);
    still("Monatslimit");
    limits(DOLLAR + HOECHSTENS);
    assert_eq!(vorgesehen(&a.ordner, &a.buch, &tinka()), Some(HOECHSTENS));
    // Ein Profil ohne eigene Figur bleibt still, ein knappes auch.
    assert!(vorgesehen(&a.ordner, &a.buch, &profile::finde(None, "wiki-lektor").unwrap()).is_none());
    std::fs::write(einstellungsdatei(&a.ordner), "{").unwrap();
    still("unlesbare Einstellung");
}

/// Reaktionen und Aufträge nehmen einander keinen Platz weg.
#[test]
fn belegt_keinen_platz() {
    let a = aufbau();
    let platz = |zweck| a.buch.reserviere(a.buch.jetzt(), zweck, MODELL, CENT, None);
    let _r = (platz(ZWECK).unwrap(), platz(ZWECK).unwrap());
    let _auftraege = (platz("x").unwrap(), platz("x").unwrap());
    assert!(platz("x").is_err());
    assert!(platz(ZWECK).is_ok());
}
