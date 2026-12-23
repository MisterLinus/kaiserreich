use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use jiff::Timestamp;

use super::ablauf::{self, Rahmen};
use super::kosten::{Ausgang, Buchfehler, HOECHSTES_AUFTRAGSLIMIT, HOECHSTES_MONATSLIMIT, Kostenbuch, Limitgrund, Limits};
use super::preise::{CENT, DOLLAR, MODELLE, hoechstpreis, in_dollar, kosten, preis};
use super::probe::{Nachgestellt, probelauf};
use super::*;

fn zeit(s: &str) -> Timestamp {
    s.parse().unwrap()
}

/// Ohne Zusage, Deckel und Abbruch, wie bei der Testfrage.
fn fuehre_aus(anbieter: &dyn Anbieter, buch: &Kostenbuch, zweck: &str, auftrag: &Auftrag, warte: &dyn Fn(Duration)) -> Result<ablauf::Ergebnis, Kifehler> {
    ablauf::fuehre_aus(anbieter, buch, auftrag, &Rahmen { zweck, zugesagt: None, deckel: None, geduldig: false, abbruch: &AtomicBool::new(false), warte })
}

/// Erfunden, und so zusammengesetzt, dass er nirgends im Quelltext steht.
fn erfunden() -> String {
    erfunden_als("usr")
}

fn erfunden_als(art: &str) -> String {
    format!("sk-ant-{art}-{}WXYZ", "a1B2_-".repeat(12))
}

#[test]
fn preise_gehen_genau_auf() {
    let v = Verbrauch { eingabe: 1_000_000, ausgabe: 1_000_000, ..Default::default() };
    assert_eq!(kosten("claude-sonnet-5-6", &v), Some(12 * DOLLAR));
    assert_eq!(kosten("claude-opus-5-6", &v), Some(24 * DOLLAR));
    assert_eq!(kosten("claude-haiku-5-5", &v), Some(3 * DOLLAR), "lange Eingaben kosten bei Haiku mehr");
    assert_eq!(kosten("claude-haiku-5-5", &Verbrauch { eingabe: 100_000, ..Default::default() }), Some(CENT));
    // Auch Gelesenes aus dem Zwischenspeicher zählt für die Länge.
    assert_eq!(kosten("claude-haiku-5-5", &Verbrauch { eingabe: 1, zwischenspeicher_gelesen: 100_000, ..Default::default() }), Some(500 + 100_000 * 50));
    assert_eq!(kosten("claude-sonnet-5-6", &Verbrauch { zwischenspeicher_geschrieben: 10, zwischenspeicher_gelesen: 10, ..Default::default() }), Some(26_000));
    assert_eq!(kosten("gibt-es-nicht", &v), None);
    assert_eq!([in_dollar(0), in_dollar(1), in_dollar(4_210_000), in_dollar(12 * DOLLAR + 50 * CENT)], ["0,00 $", "0,0001 $", "0,0043 $", "12,50 $"]);
}

#[test]
fn testfrage_kostet_bei_jedem_modell_hoechstens_etwa_einen_cent() {
    for (modell, _) in MODELLE {
        let a = testfrage(modell).unwrap();
        let hoechstens = hoechstpreis(modell, 40, a.laengste_antwort).unwrap();
        assert!(hoechstens <= CENT + CENT / 10, "{modell}: {}", in_dollar(hoechstens));
        assert!(a.laengste_antwort >= 400, "{modell}: Platz zum Antworten");
        assert!(preis(modell, 0).is_some());
    }
}

#[test]
fn die_antwort_wird_so_lang_wie_der_deckel_erlaubt() {
    let laenge = |deckel| preise::passende_laenge("claude-sonnet-5-6", 10_000, deckel, 32_000);
    assert_eq!(laenge(DOLLAR), Some(32_000));
    let knapp = laenge(20 * CENT).unwrap();
    assert!((8_000..32_000).contains(&knapp));
    assert!(hoechstpreis("claude-sonnet-5-6", 10_000, knapp).unwrap() <= 20 * CENT);
    assert!(hoechstpreis("claude-sonnet-5-6", 10_000, knapp + 1).unwrap() > 20 * CENT);
    assert_eq!((laenge(CENT), preise::passende_laenge("gibt-es-nicht", 1, DOLLAR, 1)), (None, None));
}

#[test]
fn ein_auftrag_wird_reserviert_und_abgerechnet() {
    let tmp = tempfile::tempdir().unwrap();
    let buch = Kostenbuch::neu(&tmp.path().join("KI-Kosten"));
    assert_eq!(buch.uebersicht_jetzt().unwrap().limits.monat, 10 * DOLLAR, "voreingestellt");
    buch.setze_limits(Limits { monat: HOECHSTES_MONATSLIMIT, auftrag: HOECHSTES_AUFTRAGSLIMIT }).unwrap();
    let a = testfrage(MODELLE[0].0).unwrap();
    let e = fuehre_aus(&Nachgestellt::neu(), &buch, "Testfrage", &a, &|_| {}).unwrap();
    let u = buch.uebersicht(Timestamp::now()).unwrap();
    assert!(e.kosten > 0 && e.kosten < e.hoechstens);
    assert_eq!((u.verbraucht, u.reserviert, u.frei), (e.kosten, 0, HOECHSTES_MONATSLIMIT - e.kosten));
    assert_eq!((u.eintraege[0].ausgang, u.eintraege[0].zweck.as_str()), (Ausgang::Fertig, "Testfrage"));
}

#[test]
fn absturz_zaehlt_den_hoechstpreis_und_macht_den_platz_wieder_frei() {
    let tmp = tempfile::tempdir().unwrap();
    let buch = Kostenbuch::neu(tmp.path());
    let jetzt = zeit("2026-12-22T12:00:00Z");
    buch.setze_limits(Limits { monat: 10 * CENT, auftrag: 5 * CENT }).unwrap();
    // Ein Absturz räumt nichts auf.
    for _ in 0..2 {
        std::mem::forget(buch.reserviere(jetzt, "x", "claude-sonnet-5-6", 4 * CENT, None).unwrap());
    }
    assert!(matches!(buch.reserviere(jetzt, "x", "claude-sonnet-5-6", CENT, None), Err(Buchfehler::Limit(Limitgrund::Gleichzeitig))));
    let neu = Kostenbuch::neu(tmp.path());
    assert_eq!(neu.uebersicht(jetzt).unwrap().reserviert, 8 * CENT);
    neu.raeume_auf().unwrap();
    let u = neu.uebersicht(jetzt).unwrap();
    assert_eq!((u.verbraucht, u.reserviert, u.frei), (8 * CENT, 0, 2 * CENT));
    assert!(matches!(neu.reserviere(jetzt, "x", "claude-sonnet-5-6", 3 * CENT, None), Err(Buchfehler::Limit(Limitgrund::Monat { frei, .. })) if frei == 2 * CENT));
    // Geht eine Reservierung im Betrieb verloren, gilt dasselbe.
    drop(neu.reserviere(jetzt, "x", "claude-sonnet-5-6", CENT, None).unwrap());
    assert_eq!(neu.uebersicht(jetzt).unwrap().verbraucht, 9 * CENT);
}

#[test]
fn viele_zugleich_kommen_nie_ueber_das_limit() {
    let tmp = tempfile::tempdir().unwrap();
    let buch = Kostenbuch::neu(tmp.path());
    let jetzt = Timestamp::now();
    buch.setze_limits(Limits { monat: 10 * CENT, auftrag: 5 * CENT }).unwrap();
    let durch = AtomicU32::new(0);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..5 {
                    if let Ok(mut r) = buch.reserviere(jetzt, "x", "claude-sonnet-5-6", 3 * CENT, None) {
                        durch.fetch_add(1, Ordering::SeqCst);
                        assert!(buch.uebersicht(jetzt).unwrap().eintraege.iter().map(|e| e.kosten).sum::<u64>() <= 10 * CENT);
                        r.fertig(3 * CENT).unwrap();
                    }
                }
            });
        }
    });
    assert_eq!(durch.load(Ordering::SeqCst), 3, "drei zu je 3 Cent passen in 10 Cent");
    assert_eq!(buch.uebersicht(jetzt).unwrap().verbraucht, 9 * CENT);
}

#[test]
fn der_monat_beginnt_neu_und_hinweise_kommen_der_reihe_nach() {
    let tmp = tempfile::tempdir().unwrap();
    let buch = Kostenbuch::neu(tmp.path());
    buch.setze_limits(Limits { monat: 20 * DOLLAR, auftrag: DOLLAR }).unwrap();
    let (alt, neu) = (zeit("2026-12-31T23:59:59Z"), zeit("2027-01-01T00:00:00Z"));
    for (bis, hinweis) in [(9, None), (10, Some(10)), (15, Some(15)), (17, Some(15)), (18, Some(18))] {
        while buch.uebersicht(alt).unwrap().verbraucht < bis * DOLLAR {
            buch.reserviere(alt, "x", "claude-opus-5-6", DOLLAR, None).unwrap().fertig(DOLLAR).unwrap();
        }
        assert_eq!(buch.uebersicht(alt).unwrap().hinweis, hinweis.map(|h: u64| h * DOLLAR), "{bis} $");
    }
    // Die Hinweise richten sich nach dem eingestellten Limit.
    buch.setze_limits(Limits { monat: 19 * DOLLAR, auftrag: DOLLAR }).unwrap();
    assert_eq!(buch.uebersicht(alt).unwrap().hinweis, Some(17 * DOLLAR + 10 * CENT));
    buch.setze_limits(Limits { monat: 20 * DOLLAR, auftrag: DOLLAR }).unwrap();
    let u = buch.uebersicht(neu).unwrap();
    assert_eq!((u.verbraucht, u.frei, u.eintraege.len()), (0, 20 * DOLLAR, 0));
    assert!(buch.setze_limits(Limits { monat: 21 * DOLLAR, auftrag: CENT }).is_err());
    assert!(buch.setze_limits(Limits { monat: DOLLAR, auftrag: 2 * DOLLAR }).is_err());
}

#[test]
fn ohne_lesbares_buch_geht_nichts_hinaus() {
    let tmp = tempfile::tempdir().unwrap();
    for name in ["kosten.json", "limits.json"] {
        let ordner = tmp.path().join(name);
        std::fs::create_dir_all(&ordner).unwrap();
        std::fs::write(ordner.join(name), "{ kaputt").unwrap();
        let anbieter = Nachgestellt::neu();
        let e = fuehre_aus(&anbieter, &Kostenbuch::neu(&ordner), "x", &testfrage(MODELLE[0].0).unwrap(), &|_| {});
        assert!(matches!(e, Err(Kifehler::Kostenbuch(_))), "{name}: {e:?}");
        assert_eq!(anbieter.gesendet.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn wartet_nur_kurz_und_hoechstens_zweimal() {
    let tmp = tempfile::tempdir().unwrap();
    let a = testfrage(MODELLE[0].0).unwrap();
    for (warten, nochmal, sendungen) in [(None, true, 3), (Some(3), true, 3), (Some(600), true, 1), (None, false, 1)] {
        let f = Kifehler::Ueberlastet { warten: warten.map(Duration::from_secs), nochmal };
        let anbieter = Nachgestellt::mit_fehlern(vec![f.clone(); 5]);
        let gewartet = std::sync::Mutex::new(Duration::ZERO);
        let e = fuehre_aus(&anbieter, &Kostenbuch::neu(tmp.path()), "x", &a, &|d| *gewartet.lock().unwrap() += d);
        assert_eq!(e.unwrap_err(), f);
        assert_eq!(anbieter.gesendet.load(Ordering::SeqCst), sendungen, "{warten:?} {nochmal}");
        assert!(*gewartet.lock().unwrap() <= Duration::from_secs(30));
    }
    assert_eq!(Kostenbuch::neu(tmp.path()).uebersicht(Timestamp::now()).unwrap().verbraucht, 0);
}

#[test]
fn der_probelauf_geht_ganz_durch_und_laesst_nichts_liegen() {
    let tmp = tempfile::tempdir().unwrap();
    let ordner = tmp.path().join("Probelauf");
    for _ in 0..2 {
        let zeilen = probelauf(&ordner).unwrap();
        assert_eq!(zeilen.len(), 20);
        for z in &zeilen {
            assert!(z.gut, "{}: {}", z.was, z.meldung);
        }
        assert!(!ordner.exists());
    }
}

#[test]
fn der_nachgestellte_anbieter_merkt_sich_was_ankam() {
    let tmp = tempfile::tempdir().unwrap();
    let absatz = Materialabsatz { nr: 1, geheim: Some(true), text: "Odila regiert Ebrunn.".into() };
    let material = Material { art: Materialart::Artikel, kennung: "messodila0001".into(), titel: "Odila Varn".into(), geprueft: true, angaben: Vec::new(), absaetze: vec![absatz] };
    let mit = Auftrag { material: vec![material], form: Some(Form { name: "befunde", schema: serde_json::json!({}) }), ..testfrage(MODELLE[0].0).unwrap() };
    let ohne = Auftrag { material: Vec::new(), ..mit.clone() };
    let vorbereitet = Antwort { text: "{}".into(), ende: Ende::Fertig, modell: mit.modell.clone(), grund: None, verbrauch: Verbrauch { eingabe: 7, ausgabe: 1, ..Default::default() } };
    let anbieter = Nachgestellt::mit_antworten(vec![vorbereitet.clone()]);
    assert!(anbieter.zaehle(&mit).unwrap() > anbieter.zaehle(&ohne).unwrap(), "das Material zählt mit");
    anbieter.gezaehlt.lock().unwrap().clear();

    let frage = |a| fuehre_aus(&anbieter, &Kostenbuch::neu(tmp.path()), "x", a, &|_| {}).unwrap().antwort;
    assert_eq!(frage(&mit), vorbereitet);
    // Danach ist nichts mehr vorbereitet, und die Form errät er nicht.
    assert_eq!((frage(&ohne).ende, frage(&testfrage(MODELLE[0].0).unwrap()).ende), (Ende::FormVerfehlt, Ende::Fertig));
    let erhalten = anbieter.erhalten.lock().unwrap().clone();
    assert_eq!((&erhalten[0], &erhalten[1], erhalten.len()), (&mit, &ohne, 3));
    assert_eq!(*anbieter.gezaehlt.lock().unwrap(), erhalten, "gezählt wird genau das, was hinausgeht");

    let schon = AtomicBool::new(true);
    assert_eq!(anbieter.sende(&ohne, &schon), Err(Kifehler::Abgebrochen { unterwegs: true }));
}

#[test]
fn bilder_zaehlen_beim_reservieren_und_bei_den_kosten() {
    let tmp = tempfile::tempdir().unwrap();
    let buch = Kostenbuch::neu(tmp.path());
    let ohne = testfrage(MODELLE[0].0).unwrap();
    let mit = Auftrag { bilder: vec![Bild { name: "a.png".into(), art: "image/png", daten: vec![1], breite: 280, hoehe: 280 }], ..ohne.clone() };
    let lauf = |a: &Auftrag| fuehre_aus(&Nachgestellt::neu(), &buch, "Probe", a, &|_| {}).unwrap();
    let (ohne, mit) = (lauf(&ohne), lauf(&mit));
    // Zehn mal zehn Kacheln zu 28 Punkten.
    let bild = 100 * preis(MODELLE[0].0, 0).unwrap().eingabe;
    assert_eq!(mit.kosten - ohne.kosten, bild);
    assert!(mit.hoechstens - ohne.hoechstens >= bild);
}

#[test]
fn claude_wird_richtig_gefragt_und_verstanden() {
    let a = testfrage("claude-sonnet-5-6").unwrap();
    let v = claude::anfrage(&a);
    assert_eq!((v["model"].as_str(), v["max_tokens"].as_u64(), v["messages"][0]["content"].as_str()), (Some("claude-sonnet-5-6"), Some(a.laengste_antwort), Some(TESTFRAGE)));
    assert!(claude::zaehlanfrage(&a).get("max_tokens").is_none(), "das Zählen kennt dieses Feld nicht");
    for weg in ["temperature", "top_p", "top_k", "thinking"] {
        assert!(v.get(weg).is_none(), "{weg}");
    }
    let antwort = claude::lies_antwort(r#"{"type":"message","model":"claude-sonnet-5-6","content":[{"type":"thinking","thinking":"","signature":"x"},{"type":"text","text":"Zwölf. "}],"stop_reason":"end_turn","usage":{"input_tokens":31,"output_tokens":9,"cache_creation_input_tokens":null,"cache_read_input_tokens":2,"neu":{}}}"#).unwrap();
    assert_eq!(antwort, Antwort { text: "Zwölf.".into(), ende: Ende::Fertig, modell: "claude-sonnet-5-6".into(), grund: None, verbrauch: Verbrauch { eingabe: 31, zwischenspeicher_gelesen: 2, ausgabe: 9, ..Default::default() } });
    let ende = |grund: &str| claude::lies_antwort(&format!(r#"{{"content":[],"stop_reason":"{grund}","usage":{{"input_tokens":1,"output_tokens":0}}}}"#)).unwrap().ende;
    assert_eq!([ende("max_tokens"), ende("refusal")], [Ende::Abgeschnitten, Ende::Abgelehnt]);
    assert_eq!(claude::lies_antwort("halb"), Err(Kifehler::Abgerissen));
    assert_eq!(claude::lies_zaehlung(r#"{"input_tokens":14}"#), Ok(14));
    assert_eq!(claude::lies_modelle(r#"{"data":[{"id":"a","display_name":"A"},{"id":"b"}],"has_more":false}"#).unwrap(), ["a", "b"]);
}

#[test]
fn jeder_fehler_bekommt_seinen_eigenen_grund() {
    let f = |status: u16, art: &str, meldung: &str, kennung: &str| {
        let text = serde_json::json!({ "type": "error", "error": { "type": art, "message": meldung, "details": { "error_code": kennung } }, "request_id": "req_1" }).to_string();
        claude::lies_fehler(status, claude::Kopf::default(), "m", &text)
    };
    assert_eq!(f(401, "authentication_error", "invalid x-api-key", ""), Kifehler::SchluesselUngueltig);
    // Der Satz steht auch dort, wo es kein Feld für den Schlüssel gibt.
    assert!(Kifehler::SchluesselUngueltig.to_string().ends_with("trage ihn in den Einstellungen unter „KI: Zugang und Kosten“ ein."));
    assert_eq!(f(402, "billing_error", "…", ""), Kifehler::GuthabenLeer);
    assert_eq!(f(400, "invalid_request_error", "Your credit balance is too low to access the Anthropic API.", ""), Kifehler::GuthabenLeer);
    assert_eq!(f(400, "invalid_request_error", "You have reached your specified API usage limits.", ""), Kifehler::LimitBeiAnthropic);
    assert_eq!(f(400, "invalid_request_error", "You have reached your specified workspace API usage limits.", ""), Kifehler::LimitBeiAnthropic);
    assert_eq!(f(429, "rate_limit_error", "You have reached your API usage limits: ...", "enforced_spend_limit_reached"), Kifehler::LimitBeiAnthropic);
    assert_eq!(f(400, "invalid_request_error", "This API key is not scoped to a workspace, so this request must include the anthropic-workspace-id header with the ID of the workspace to use.", ""), Kifehler::SchluesselOhneBereich);
    assert!(!f(400, "invalid_request_error", &format!("bad key {}", erfunden()), "").to_string().contains("a1B2"));
    assert_eq!(f(403, "permission_error", "", ""), Kifehler::KeinZugriff);
    assert_eq!(f(404, "not_found_error", "", ""), Kifehler::ModellUnbekannt("m".into()));
    for status in [429, 503, 529] {
        assert!(matches!(f(status, "", "", ""), Kifehler::Ueberlastet { nochmal: true, .. }), "{status}");
    }
    assert!(matches!(f(500, "overloaded_error", "", ""), Kifehler::Ueberlastet { .. }));
    for status in [500, 502, 504] {
        assert_eq!(f(status, "api_error", "", ""), Kifehler::Abgerissen, "{status}");
    }
    assert_eq!(f(400, "invalid_request_error", "max_tokens: zu groß", ""), Kifehler::Unklar("max_tokens: zu groß".into()));
    assert_eq!(claude::lies_fehler(307, Default::default(), "m", ""), Kifehler::Unklar("Antwort 307".into()));
    let kopf = claude::Kopf { warten: Some(Duration::from_secs(7)), nochmal: Some(false) };
    assert_eq!(claude::lies_fehler(529, kopf, "m", ""), Kifehler::Ueberlastet { warten: kopf.warten, nochmal: false });
}

#[test]
fn der_schluessel_zeigt_sich_nicht() {
    // Persönlich, Bereich, Dienstkonto und eine Art, die es noch nicht gibt.
    for art in ["usr", "usr01", "api03", "svc", "neu99"] {
        let klar = erfunden_als(art);
        assert_eq!(Schluessel::neu(&klar).unwrap().klartext(), klar);
        assert_eq!(schwaerze(&format!("vor „{klar}“, {klar}\nnach")), "vor „(Schlüssel entfernt)“, (Schlüssel entfernt)\nnach");
    }
    assert_eq!(schwaerze("nichts dergleichen"), "nichts dergleichen");
    let klar = erfunden();
    let s = Schluessel::neu(&format!("  {klar}\n")).unwrap();
    assert_eq!((s.klartext(), s.ende()), (klar.as_str(), "WXYZ"));
    assert_eq!(format!("{s:?}"), "Schluessel(…)");
    for falsch in ["", "abc", "sk-ant-usr-kurz", "ein-anderer-dienst-mit-langem-schluessel", &erfunden_als("admin01"), &erfunden_als("oat01"), &erfunden_als("ort01"), &format!("{klar} {klar}"), &klar.replace("B2", "ü2")] {
        let grund = Schluessel::neu(falsch).unwrap_err();
        assert!(falsch.is_empty() || !grund.contains(falsch), "die Meldung wiederholt die Eingabe nicht");
    }
}

#[test]
fn jede_fassung_nennt_ihren_bereich_in_der_console() {
    assert_eq!(super::bereich_in_der_console("0.5.0-test.6"), "Kaiserreich Testversion");
    assert_eq!(super::bereich_in_der_console("0.5.0"), "Kaiserreich");
    assert!(Kifehler::SchluesselOhneBereich.to_string().contains(&format!("„{}“", super::bereich_in_der_console(crate::APP_VERSION))));
}

#[test]
fn auf_voller_platte_wird_nichts_gesendet() {
    let tmp = tempfile::tempdir().unwrap();
    let buch = Kostenbuch::neu(tmp.path());
    let anbieter = Nachgestellt::neu();
    crate::ablage::scheitere_nach(Some(0));
    let e = fuehre_aus(&anbieter, &buch, "x", &testfrage(MODELLE[0].0).unwrap(), &|_| {});
    crate::ablage::scheitere_nach(None);
    assert!(matches!(e, Err(Kifehler::Kostenbuch(_))), "{e:?}");
    assert_eq!(anbieter.gesendet.load(Ordering::SeqCst), 0);
}

/// Eine zweite laufende App hält das Buch fest: Diese wartet, bis es frei ist.
#[test]
fn zwei_apps_schreiben_nacheinander_ins_buch() {
    let tmp = tempfile::tempdir().unwrap();
    let andere = std::fs::File::create(tmp.path().join("sperre")).unwrap();
    andere.lock().unwrap();
    let buch = Kostenbuch::neu(tmp.path());
    let (sender, empfang) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        s.spawn(|| sender.send(buch.uebersicht(Timestamp::now()).is_ok()).unwrap());
        assert!(empfang.recv_timeout(Duration::from_millis(300)).is_err(), "das Buch war noch vergeben");
        andere.unlock().unwrap();
        assert!(empfang.recv_timeout(Duration::from_secs(10)).unwrap());
    });
}
