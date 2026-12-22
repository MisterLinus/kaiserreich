//! Abnahme 12f von Ende zu Ende: ein echter Dienst auf diesem PC und die
//! App der Spielleitung auf zwei oder drei Geräten, jeweils mit eigenem
//! Datenordner. Alle Inhalte und Passwörter sind erfunden.

use super::*;
use crate::archivbefehle::tests::{K, Welt, alles, jetzt, starte};
use kaiserreich_kern::ablage;
use kaiserreich_kern::datenordner::Datenordner;

const PASSWORT: &str = "Admin Passwort 1";

/// Die Spielleitung auf ihrem ersten PC, bereit für den Abgleich. Liefert
/// die Notfall-Codes dazu.
fn erster_pc(w: &Welt) -> (Lage, Vec<String>) {
    let d = w.spielleitung.clone();
    let haupt = d.hauptschluessel().expect("angemeldet");
    d.speichere_dienstzugang(&w.zugang).unwrap();
    let codes = d.erneuere_notfallcodes(&haupt).unwrap();
    d.merke_codes_fuer_kasten(&codes).unwrap();
    assert!(d.merke_passwort_fuer_kasten(PASSWORT, KASTENKOSTEN, true).unwrap());
    (Lage { daten: d, fern: w.fern(), zugang: w.zugang.clone(), haupt }, codes)
}

/// „Von meinem anderen PC holen“ auf einem frischen PC.
fn neuer_pc(w: &Welt, name: &str, eingabe: &str, neues: Option<&str>) -> Result<Lage, kaiserreich_kern::Fehler> {
    let d = Datenordner::neu(w._tmp.path().join(name));
    let inhalt = hole_kasten(&w.fern(), eingabe, KASTENKOSTEN)?;
    let versiegelt = d.richte_aus_kasten_ein(&inhalt)?;
    let a = match neues {
        Some(n) => d.setze_passwort_zurueck(eingabe, None, n, jetzt())?,
        None => d.melde_an(eingabe, None, jetzt())?,
    };
    d.schliesse_auf(&a);
    let zugang = d.uebernimm_zugang_aus_kasten(&a.schluessel, &versiegelt)?;
    Ok(Lage { daten: d, fern: w.fern(), zugang, haupt: a.schluessel })
}

fn ab(l: &Lage) -> Abgleich {
    gleiche_ab_mit(l, jetzt(), &mut |_, _| {}).unwrap()
}

fn hafen(l: &Lage) -> std::path::PathBuf {
    let b = l.daten.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist da");
    b.artikel_ordner().join("Welt/Hafen.md")
}

fn text(p: &std::path::Path) -> String {
    ablage::lies_text(p).unwrap()
}

fn schreibe(p: &std::path::Path, t: &str) {
    ablage::schreibe_atomar(p, t.as_bytes()).unwrap();
}

#[test]
fn eine_aenderung_auf_pc_a_ist_nach_dem_abgleich_auf_pc_b_und_der_server_liest_nichts() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    let a = ab(&pc1);
    assert!(a.hochgeladen > 0 && a.kasten, "alles geht hinauf, der Kasten auch");

    // Auf dem Server steht nichts lesbar: kein Geheimes, kein Passwort.
    let server = alles(&w.dienstdaten);
    for wort in ["schattenkrone", "nachtbild", "geheimer absatz", "Hafen ist offen", "Admin Passwort", "kaiserreich.test"] {
        assert!(!server.contains(wort), "„{wort}“ steht lesbar auf dem Server");
    }

    // Ein neuer PC mit dem Passwort bekommt das ganze Wiki, auch Geheimes.
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    assert_eq!(pc2.zugang.schluessel, w.zugang.schluessel, "der Zugang zum Dienst kommt mit");
    let a = ab(&pc2);
    assert!(a.angewandt.geholt.iter().any(|r| r.ends_with("Welt/Krone.md")), "{:?}", a.angewandt.geholt);
    assert_eq!(text(&hafen(&pc2)), text(&hafen(&pc1)));
    // Was zum Gerät gehört, kam nicht mit.
    assert_ne!(std::fs::read(pc2.daten.wurzel.join("kaiserreich.toml")).ok(), std::fs::read(pc1.daten.wurzel.join("kaiserreich.toml")).ok());

    // Eine Änderung auf PC A ist nach dem Abgleich auf PC B.
    let t = text(&hafen(&pc1)).replace("Der Hafen ist offen.", "Der Hafen ist gesperrt.");
    schreibe(&hafen(&pc1), &t);
    ab(&pc1);
    let a = ab(&pc2);
    assert_eq!(a.angewandt.geholt.len(), 1, "{:?}", a.angewandt.geholt);
    assert!(text(&hafen(&pc2)).contains("Der Hafen ist gesperrt."));

    // Gelöschtes verschwindet auch auf dem anderen Gerät.
    let krone = hafen(&pc2).with_file_name("Krone.md");
    ablage::entferne(&krone).unwrap();
    ab(&pc2);
    let a = ab(&pc1);
    assert!(a.angewandt.geloescht.iter().any(|r| r.ends_with("Welt/Krone.md")));
    assert!(!hafen(&pc1).with_file_name("Krone.md").exists());

    // Ohne Änderung tut ein Abgleich nichts.
    let a = ab(&pc1);
    assert_eq!((a.hochgeladen, a.angewandt.geholt.len(), a.kasten), (0, 0, false));
}

#[test]
fn zwei_offline_aenderungen_am_selben_artikel_verlieren_nichts() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);

    let alt = text(&hafen(&pc1));
    let fassung_a = alt.replace("Der Hafen ist offen.", "Fassung vom Haupt-PC.");
    let fassung_b = alt.replace("Der Hafen ist offen.", "Fassung vom Zweit-PC.");
    schreibe(&hafen(&pc1), &fassung_a);
    schreibe(&hafen(&pc2), &fassung_b);
    ab(&pc1);
    let a = ab(&pc2);
    assert_eq!(a.angewandt.konflikte.len(), 1, "die Konfliktansicht kommt");
    // Die Fassung dieses Geräts bleibt stehen, die andere wartet.
    assert_eq!(text(&hafen(&pc2)), fassung_b);
    let k = pc2.daten.geraetekonflikte();
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].fern, fassung_a);

    // Die Spielleitung wählt die Fassung vom Haupt-PC; danach gilt sie überall.
    pc2.daten.loese_geraetekonflikt(&k[0].id, Some(&k[0].fern)).unwrap();
    assert!(pc2.daten.geraetekonflikte().is_empty());
    ab(&pc2);
    ab(&pc1);
    assert_eq!(text(&hafen(&pc1)), fassung_a);
    assert_eq!(text(&hafen(&pc2)), fassung_a);
}

#[test]
fn bei_anderen_dateien_gewinnt_die_neuere_und_die_aeltere_bleibt_erhalten() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);

    let datei = |l: &Lage| hafen(l).parent().unwrap().parent().unwrap().parent().unwrap().join("kalender.toml");
    schreibe(&datei(&pc1), "monat = 'alt'");
    let vorher = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::File::options().write(true).open(datei(&pc1)).unwrap().set_modified(vorher).unwrap();
    schreibe(&datei(&pc2), "monat = 'neu'");
    ab(&pc1);
    let a = ab(&pc2);
    assert_eq!(a.angewandt.ersetzt, 1);
    assert_eq!(text(&datei(&pc2)), "monat = 'neu'", "die neuere bleibt");
    let e = pc2.daten.geraete_ersetzt();
    assert_eq!(e.len(), 1);
    assert_eq!(text(&pc2.daten.wurzel.join(&e[0].ablage)), "monat = 'alt'", "die ältere ist beiseitegelegt");
    ab(&pc1);
    assert_eq!(text(&datei(&pc1)), "monat = 'neu'");
}

#[test]
fn ein_neuer_pc_kommt_mit_notfallcode_herein_aber_nicht_mit_falschem_passwort() {
    let w = starte();
    let (pc1, codes) = erster_pc(&w);
    ab(&pc1);

    assert!(neuer_pc(&w, "falsch", "Falsches Passwort", None).is_err());
    // Ein Notfall-Code öffnet den Kasten; dann gilt ein neues Passwort.
    let pc3 = neuer_pc(&w, "stick", &codes[0].to_lowercase(), Some("Neues Passwort 2")).unwrap();
    let a = ab(&pc3);
    assert!(a.angewandt.geholt.iter().any(|r| r.ends_with("Welt/Hafen.md")));
    assert_eq!(text(&hafen(&pc3)), text(&hafen(&pc1)));
    // Ein schon eingerichteter Ordner nimmt keinen Kasten an.
    let inhalt = hole_kasten(&w.fern(), PASSWORT, KASTENKOSTEN).unwrap();
    assert!(pc1.daten.richte_aus_kasten_ein(&inhalt).is_err());
}

#[test]
fn ein_abgebrochener_erster_download_macht_beim_naechsten_mal_weiter() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();

    // Erster Versuch: Nach zwei Teilen reißt die Verbindung ab.
    let gs = kaiserreich_kern::geraete::Geraeteschluessel::aus(&pc2.haupt);
    let (s, t) = pc2.fern.rufe_roh("GET", "/admin/geraete/bund", bearer(&pc2.zugang), None).unwrap();
    let v: Value = antwort(s, &t).unwrap();
    let bund = gs.oeffne_bund(v["bund"].as_str().unwrap()).unwrap();
    let plan = pc2.daten.plane_geraeteabgleich(&gs, v["version"].as_u64().unwrap(), &bund).unwrap();
    let gesamt = plan.holen.len();
    assert!(gesamt > 3);
    let mut n = 0;
    let r = pc2.daten.wende_geraeteplan_an(&plan, jetzt(), &mut |id| {
        n += 1;
        if n > 2 {
            return Err(kaiserreich_kern::Fehler::ServerWeg { grund: "abgerissen".into() });
        }
        Ok(crate::fernkonten::hole_sicherungsteil(&pc2.fern, &pc2.zugang, id)?.unwrap())
    });
    assert!(r.is_err());
    assert!(!pc2.daten.geraeteabgleich_eingerichtet(), "noch nicht als fertig vermerkt");

    // Der nächste Abgleich holt nur noch den Rest.
    let mut geholt = 0;
    let a = gleiche_ab_mit(&pc2, jetzt(), &mut |f, _| geholt = f).unwrap();
    assert_eq!(a.angewandt.geholt.len(), gesamt - 2, "die zwei schon geholten kommen nicht noch einmal");
    assert_eq!(text(&hafen(&pc2)), text(&hafen(&pc1)));
    assert!(pc2.daten.geraeteabgleich_eingerichtet());
}

#[test]
fn spieler_merken_nichts_und_kommen_an_nichts_heran() {
    let w = starte();
    let s = w.spieler("bena");
    w.hochladen();
    w.hole(&s);
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let teile = kaiserreich_dienst::geraete::teile(&w.dienstdaten);
    assert!(!teile.is_empty());

    // Das Hochladen für Spieler räumt die Teile der Geräte nicht weg.
    w.hochladen();
    assert_eq!(kaiserreich_dienst::geraete::teile(&w.dienstdaten), teile);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);
    assert_eq!(text(&hafen(&pc2)), text(&hafen(&pc1)));

    // Für den Spieler gibt es nichts Neues, und an die Teile der Geräte kommt er nicht.
    assert!(w.hole(&s).0.is_none());
    let id = teile.iter().next().unwrap();
    assert!(!matches!(crate::fernkonten::hole_teil(&w.fern(), &s.sitzung, id), Ok(Some(_))));
    let (st, _) = w.fern().rufe_roh("GET", "/admin/geraete/bund", format!("Sitzung {}", s.sitzung), None).unwrap();
    assert_eq!(st, 401);
    // Ein Spieler-Schlüssel öffnet den Bund nicht.
    let (_, t) = pc1.fern.rufe_roh("GET", "/admin/geraete/bund", bearer(&pc1.zugang), None).unwrap();
    let v: Value = serde_json::from_str(&t).unwrap();
    let fremd = kaiserreich_kern::geraete::Geraeteschluessel::aus(&s.anmeldung.schluessel);
    assert!(fremd.oeffne_bund(v["bund"].as_str().unwrap()).is_none());
}

#[test]
fn ein_getrennt_eingerichtetes_geraet_ueberschreibt_nichts() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    // Ein Gerät mit eigenem Admin-Schutz, aber demselben Server.
    let d = Datenordner::neu(w._tmp.path().join("eigener"));
    let (a, _) = d.richte_schutz_ein_mit("Anderes Passwort 1", K, K).unwrap();
    d.schliesse_auf(&a);
    let fremd = Lage { daten: d, fern: w.fern(), zugang: w.zugang.clone(), haupt: a.schluessel };
    let f = gleiche_ab_mit(&fremd, jetzt(), &mut |_, _| {}).unwrap_err();
    assert!(f.to_string().contains("anderen Admin-Schlüssel"), "{f}");
    // Der Haupt-PC gleicht weiter ab.
    let a = ab(&pc1);
    assert_eq!(a.hochgeladen, 0);
}

/// 0.4.7: Was hier gespeichert wird, während der Abgleich läuft, bleibt.
#[test]
fn waehrend_des_abgleichs_gespeichertes_wird_nicht_ueberschrieben() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);
    let alt = text(&hafen(&pc1));
    let fern = alt.replace("Der Hafen ist offen.", "Fassung vom Haupt-PC.");
    let hier = alt.replace("Der Hafen ist offen.", "Gerade eben am Zweit-PC gespeichert.");
    schreibe(&hafen(&pc1), &fern);
    let krone = |l: &Lage| hafen(l).with_file_name("Krone.md");
    let kronentext = format!("{}\n\nAm Zweit-PC ergänzt.", text(&krone(&pc2)));
    ablage::entferne(&krone(&pc1)).unwrap();
    ab(&pc1);

    // Der Fortschritt meldet sich nach dem Planen: Genau dann wird gespeichert.
    let mut einmal = true;
    let a = gleiche_ab_mit(&pc2, jetzt(), &mut |_, _| {
        if std::mem::take(&mut einmal) {
            schreibe(&hafen(&pc2), &hier);
            schreibe(&krone(&pc2), &kronentext);
        }
    })
    .unwrap();
    assert_eq!(text(&hafen(&pc2)), hier, "die eigene Fassung bleibt");
    assert_eq!(text(&krone(&pc2)), kronentext, "Geändertes wird nicht gelöscht");
    assert_eq!(a.angewandt.konflikte.len(), 1);
    let k = pc2.daten.geraetekonflikte();
    assert_eq!((k.len(), k[0].fern.as_str()), (1, fern.as_str()), "die andere wartet");
    let gs = kaiserreich_kern::geraete::Geraeteschluessel::aus(&pc2.haupt);
    assert!(pc2.daten.geraete_abweichung(&gs).unwrap(), "ein weiterer Abgleich steht an");
    ab(&pc2);
    assert!(!pc2.daten.geraete_abweichung(&gs).unwrap());
    ab(&pc1);
    assert_eq!(text(&hafen(&pc1)), hier);
    assert_eq!(text(&krone(&pc1)), kronentext);
}

/// Auch beim Hochladen: Die neue Fassung geht gleich mit hinaus.
#[test]
fn beim_hochladen_geaendertes_plant_neu_statt_zu_scheitern() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let alt = text(&hafen(&pc1));
    schreibe(&hafen(&pc1), &alt.replace("ist offen", "ist zu"));
    let neu = alt.replace("ist offen", "ist wieder offen");
    let mut einmal = true;
    gleiche_ab_mit(&pc1, jetzt(), &mut |_, _| {
        if std::mem::take(&mut einmal) {
            schreibe(&hafen(&pc1), &neu);
        }
    })
    .unwrap();
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);
    assert_eq!(text(&hafen(&pc2)), neu);
}

/// 0.4.7: „Nicht als Rätsel verwenden“ von zwei Geräten bleibt beides stehen,
/// gleich welcher Plan gewinnt.
#[test]
fn raetselhaken_von_zwei_geraeten_bleiben_alle() {
    for pc1_aelter in [true, false] {
        let w = starte();
        let (pc1, _) = erster_pc(&w);
        let bereich = |l: &Lage| l.daten.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap();
        let haken = |l: &Lage, k: &str, an: bool| {
            std::thread::sleep(std::time::Duration::from_millis(3));
            l.daten.schliesse_raetsel_aus(&bereich(l), k, an).unwrap();
        };
        let stand = |l: &Lage| bereich(l).raetselplan().unwrap().ausgeschlossen.into_iter().collect::<Vec<_>>();
        haken(&pc1, "alt", true);
        ab(&pc1);
        let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
        ab(&pc2);
        haken(&pc1, "eins", true);
        haken(&pc2, "zwei", true);
        haken(&pc2, "alt", false);
        let aelter = if pc1_aelter { &pc1 } else { &pc2 };
        let datei = bereich(aelter).ordner.join(kaiserreich_kern::raetsel::PLANDATEI);
        std::fs::File::options().write(true).open(datei).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600)).unwrap();
        for l in [&pc1, &pc2, &pc1, &pc2, &pc1] {
            ab(l);
        }
        assert_eq!(stand(&pc1), ["eins", "zwei"]);
        assert_eq!(stand(&pc2), ["eins", "zwei"]);
        assert_eq!(ab(&pc1).hochgeladen, 0, "danach ist Ruhe");
    }
}
