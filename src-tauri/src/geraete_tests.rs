//! Abnahme 12f von Ende zu Ende: ein echter Dienst auf diesem PC und die
//! App der Spielleitung auf zwei oder drei Geräten, jeweils mit eigenem
//! Datenordner. Alle Inhalte und Passwörter sind erfunden.

use super::*;
use crate::archivbefehle::tests::{K, Welt, alles, jetzt, starte};
use kaiserreich_kern::ablage;
use kaiserreich_kern::datenordner::Datenordner;

pub(crate) const PASSWORT: &str = "Admin Passwort 1";

/// Die Spielleitung auf ihrem ersten PC, bereit für den Abgleich. Liefert
/// die Notfall-Codes dazu.
pub(crate) fn erster_pc(w: &Welt) -> (Lage, Vec<String>) {
    let d = w.spielleitung.clone();
    let haupt = d.hauptschluessel().expect("angemeldet");
    d.speichere_dienstzugang(&w.zugang).unwrap();
    let codes = d.erneuere_notfallcodes(&haupt).unwrap();
    d.merke_codes_fuer_kasten(&codes).unwrap();
    assert!(d.merke_passwort_fuer_kasten(PASSWORT, KASTENKOSTEN, true).unwrap());
    (Lage { daten: d, fern: w.fern(), zugang: w.zugang.clone(), haupt, wache: Wache::default() }, codes)
}

/// „Von meinem anderen PC holen“ auf einem frischen PC.
pub(crate) fn neuer_pc(w: &Welt, name: &str, eingabe: &str, neues: Option<&str>) -> Result<Lage, kaiserreich_kern::Fehler> {
    let d = Datenordner::neu(w._tmp.path().join(name));
    let inhalt = hole_kasten(&w.fern(), eingabe, KASTENKOSTEN)?;
    let versiegelt = d.richte_aus_kasten_ein(&inhalt)?;
    let a = match neues {
        Some(n) => d.setze_passwort_zurueck(eingabe, None, n, jetzt())?,
        None => d.melde_an(eingabe, None, jetzt())?,
    };
    d.schliesse_auf(&a);
    let zugang = d.uebernimm_zugang_aus_kasten(&a.schluessel, &versiegelt)?;
    Ok(Lage { daten: d, fern: w.fern(), zugang, haupt: a.schluessel, wache: Wache::default() })
}

fn ab(l: &Lage) -> Abgleich {
    gleiche_ab_mit(l, jetzt(), &mut |_, _| {}).unwrap()
}

fn hafen(l: &Lage) -> std::path::PathBuf {
    let b = l.daten.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist da");
    b.artikel_ordner().join("Welt/Hafen.md")
}

pub(crate) fn text(p: &std::path::Path) -> String {
    ablage::lies_text(p).unwrap()
}

pub(crate) fn schreibe(p: &std::path::Path, t: &str) {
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
    let plan = pc2.daten.plane_geraeteabgleich(&gs, v["version"].as_u64().unwrap(), &bund, &pc2.wache).unwrap();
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
    let fremd = Lage { daten: d, fern: w.fern(), zugang: w.zugang.clone(), haupt: a.schluessel, wache: Wache::default() };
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
    assert!(pc2.daten.geraete_abweichung(&gs, &pc2.wache).unwrap(), "ein weiterer Abgleich steht an");
    ab(&pc2);
    assert!(!pc2.daten.geraete_abweichung(&gs, &pc2.wache).unwrap());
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

/// 0.6.24: Zwei Geräte der Spielleitung beginnen den Plan der Spiele
/// getrennt. Danach haben beide denselben, ohne Rückfrage.
#[test]
fn der_spieleplan_von_zwei_geraeten_wird_einer() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);
    let bereich = |l: &Lage| l.daten.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap();
    let pflege = |l: &Lage, tag: &str| {
        l.daten.bereite_spiele_fuer(&bereich(l), &Default::default(), None, tag).unwrap();
    };
    pflege(&pc1, "2027-01-04");
    pflege(&pc2, "2027-01-03");
    let aelter = bereich(&pc2).spieleplan().unwrap();
    assert_ne!(bereich(&pc1).spieleplan().unwrap(), aelter);
    for l in [&pc1, &pc2, &pc1, &pc2, &pc1] {
        ab(l);
    }
    for l in [&pc1, &pc2] {
        assert_eq!(bereich(l).spieleplan().unwrap(), aelter);
        assert!(l.daten.geraetekonflikte().is_empty());
    }
    assert_eq!(ab(&pc1).hochgeladen, 0, "danach ist Ruhe");
}

/// Die ganze App eines Geräts, ohne Fenster: für alles, was an den Sperren
/// und an der Frage hängt, ob das Gerät auf dem Stand ist.
fn app(w: &Welt, l: &Lage) -> Zustand {
    let zugang = Dienstzugang { adresse: w.adresse.clone(), ..l.zugang.clone() };
    l.daten.speichere_dienstzugang(&zugang).unwrap();
    let ort = kaiserreich_kern::datenordner::Datenort { pfad: l.daten.wurzel.clone(), art: kaiserreich_kern::datenordner::Ortsart::Gewaehlt };
    let z = Zustand::neu(Default::default(), Some(ort), false);
    *sperre(&z.anmeldung) = Some(l.daten.melde_an(PASSWORT, None, jetzt()).unwrap());
    z
}

pub(crate) fn laufe(z: &Zustand) -> Option<Abgleich> {
    laufe_ab(z, &mut || {}).unwrap()
}

/// 0.4.9: Ein Gerät, das nicht auf dem Stand ist, schickt keine Konten und
/// keine Artikel und holt kein Feedback. Nach dem Abgleich geht es.
#[test]
fn nur_ein_abgeglichenes_geraet_schickt_den_spielern_etwas() {
    let w = starte();
    let bena = w.spieler("bena");
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    let z2 = app(&w, &pc2);
    // Frisch eingerichtet kennt es kein Konto und schickt auch nichts.
    assert!(matches!(pruefe_auf_stand(&z2), Err(Fehler::GeraeteZuerst)));
    assert!(matches!(crate::fernbefehle::gleiche_konten_ab(&z2), Err(Fehler::GeraeteZuerst)));
    laufe(&z2).unwrap();
    let k = crate::fernbefehle::gleiche_konten_ab(&z2).unwrap().unwrap();
    assert_eq!(k.konten.iter().map(|k| k.kennung.clone()).collect::<Vec<_>>(), [bena.kennung.to_string()]);

    // Der erste PC sperrt Bena und macht den Hafen geheim.
    pc1.daten.sperre_konto(&bena.kennung, true).unwrap();
    crate::fernkonten::gleiche_ab(&w.fern(), &pc1.daten, &w.zugang, None).unwrap();
    schreibe(&hafen(&pc1), &text(&hafen(&pc1)).replacen("sicht: alle", "sicht: spielleiter", 1));
    ab(&pc1);
    // Der zweite weiß davon noch nichts und merkt es, bevor etwas hinausgeht.
    assert!(ist_auf_stand(&z2));
    assert!(matches!(crate::fernbefehle::gleiche_konten_ab(&z2), Err(Fehler::GeraeteZuerst)));
    assert!(!ist_auf_stand(&z2), "der nächste Abgleich kommt gleich");
    let status = || crate::fernkonten::serverkonten(&w.fern(), &w.zugang).unwrap().konten[0].status.clone();
    assert_eq!(status(), "gesperrt");
    laufe(&z2).unwrap();
    crate::fernbefehle::gleiche_konten_ab(&z2).unwrap();
    assert_eq!(status(), "gesperrt", "die Sperre kam mit");
    assert!(!text(&hafen(&pc2)).contains("sicht: alle"));
}

/// Ändert ein Abgleich mitten im Senden etwas, gilt der alte Plan nicht mehr.
#[test]
fn ein_ueberholter_plan_erreicht_die_spieler_nicht() {
    use crate::archivbefehle::{Freigabe, lade_wiki_hoch};
    let w = starte();
    let s = w.spieler("bena");
    let n = std::cell::Cell::new(0);
    let fassung = || {
        n.set(n.get() + 1);
        Ok(Some(n.get()))
    };
    let f = Freigabe { fassung: &fassung, aufraeumen: true, wache: None };
    let r = lade_wiki_hoch(&w.fern(), &w.spielleitung, &w.zugang, jetzt(), &f, &mut |_, _| {});
    assert!(matches!(r, Err(Fehler::GeraeteZuerst)));
    assert!(w.hole(&s).0.is_none(), "beim Spieler kommt nichts an");
    assert_eq!(w.hochladen().konten, 1, "danach geht es wie immer");
}

/// Wird mitten im ersten Abgleich gesperrt, liegt nichts offen da.
#[test]
fn sperren_waehrend_des_abgleichs_laesst_nichts_offen_liegen() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    // Einmal gleich zu Beginn, einmal, wenn schon etwas da ist.
    for (name, nach) in [("sofort", 1), ("mittendrin", 3)] {
        let pc2 = neuer_pc(&w, name, PASSWORT, None).unwrap();
        let z = app(&w, &pc2);
        let mut n = 0;
        let r = laufe_ab(&z, &mut || {
            n += 1;
            std::thread::sleep(Duration::from_millis(310));
            if n == nach {
                crate::schutzbefehle::vergiss_anmeldung(&z);
            }
        });
        assert!(n >= nach, "{name}: {n}");
        assert!(matches!(r, Ok(None)), "{name}");
        assert!(laufe(&z).is_none(), "gesperrt gibt es keinen Abgleich");
        let da = alles(&pc2.daten.wurzel);
        for wort in ["schattenkrone", "hafen ist offen", "nachtbild"] {
            assert!(!da.contains(wort), "{name}: „{wort}“ liegt offen da");
        }
        // Nach der Anmeldung geht es weiter.
        let a = pc2.daten.melde_an(PASSWORT, None, jetzt()).unwrap();
        pc2.daten.schliesse_auf(&a);
        *sperre(&z.anmeldung) = Some(a);
        laufe(&z).unwrap();
        assert_eq!(text(&hafen(&pc2)), text(&hafen(&pc1)));
    }
}

/// Antwortet der Server nicht, wartet trotzdem niemand auf ihn.
#[test]
#[cfg_attr(feature = "testversion", ignore = "Die Testversion verbindet sich mit keinem Server, der Test wartete ohne Ende.")]
fn niemand_wartet_auf_einen_haengenden_download() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    let z = app(&w, &pc1);
    // Ein Server, der annimmt und schweigt.
    let stumm = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let zugang = Dienstzugang { adresse: format!("http://{}", stumm.local_addr().unwrap()), ..w.zugang.clone() };
    pc1.daten.speichere_dienstzugang(&zugang).unwrap();
    for sperren in [true, false] {
        std::thread::scope(|s| {
            let faden = s.spawn(|| laufe(&z));
            let _offen = stumm.accept().unwrap();
            let begonnen = Instant::now();
            if sperren {
                crate::schutzbefehle::vergiss_anmeldung(&z);
            } else {
                drop(halte_alles_an(&z));
            }
            assert!(faden.join().unwrap().is_none());
            assert!(begonnen.elapsed() < Duration::from_secs(5), "{:?}", begonnen.elapsed());
        });
        let a = pc1.daten.melde_an(PASSWORT, None, jetzt()).unwrap();
        pc1.daten.schliesse_auf(&a);
        *sperre(&z.anmeldung) = Some(a);
    }
}

/// 0.4.9: Nach dem Zurückspielen gilt der Stand der Sicherung auf allen Geräten.
#[test]
fn eine_zurueckgespielte_sicherung_gilt_auf_beiden_geraeten() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);
    let gut = text(&hafen(&pc1));
    let basis = w._tmp.path().join("sicherungen");
    let regeln = kaiserreich_kern::sicherung::Sicherungseinstellung::default();
    let sicherung = pc1.daten.sichere(&basis, kaiserreich_kern::sicherung::Anlass::Hand, &regeln).unwrap().neu.unwrap();

    // Danach geht etwas schief, und beide Geräte haben es.
    schreibe(&hafen(&pc2), &gut.replace("Der Hafen ist offen.", "Aus Versehen überschrieben."));
    ablage::entferne(&hafen(&pc2).with_file_name("Krone.md")).unwrap();
    ab(&pc2);
    ab(&pc1);
    assert!(text(&hafen(&pc1)).contains("Aus Versehen"));

    pc1.daten.spiele_sicherung_zurueck(&basis, &sicherung.datei, &regeln).unwrap();
    assert_eq!(text(&hafen(&pc1)), gut);
    for l in [&pc1, &pc2] {
        ab(l);
    }
    for l in [&pc1, &pc2] {
        assert_eq!(text(&hafen(l)), gut);
        assert!(hafen(l).with_file_name("Krone.md").is_file());
    }
}

/// Sendet die Artikel wie die App, mit der echten Prüfung.
fn sende_artikel(w: &Welt, z: &Zustand, l: &Lage) -> Result<crate::archivbefehle::Hochgeladen, Fehler> {
    use crate::archivbefehle::{Freigabe, lade_wiki_hoch};
    let f = Freigabe { fassung: &|| bringe_auf_stand(z), aufraeumen: true, wache: Some(wache(z)) };
    lade_wiki_hoch(&w.fern(), &l.daten, &w.zugang, jetzt(), &f, &mut |_, _| {})
}

fn hat_hafen(s: &crate::archivbefehle::tests::Spieler) -> bool {
    let welten = s.daten.arbeitsbereiche().unwrap().into_iter().filter_map(|e| e.ergebnis.ok());
    welten.map(|b| b.artikel_ordner().join("hafen0001.md")).any(|p| p.is_file())
}

/// 0.4.9: Was ein Gerät den Spielern schickt, haben vorher die anderen Geräte.
/// Sonst schickte ein zweites später wieder seinen älteren Stand.
#[test]
fn erst_die_geraete_dann_die_spieler() {
    for nur_konten in [false, true] {
        let w = starte();
        let bena = w.spieler("bena");
        let cora = w.spieler("cora");
        let (pc1, _) = erster_pc(&w);
        let z1 = app(&w, &pc1);
        laufe(&z1).unwrap();
        sende_artikel(&w, &z1, &pc1).unwrap();
        w.hole(&cora);
        assert!(hat_hafen(&cora));
        let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
        let z2 = app(&w, &pc2);
        laufe(&z2).unwrap();
        crate::fernbefehle::gleiche_konten_ab(&z2).unwrap();
        sende_artikel(&w, &z2, &pc2).unwrap();

        // PC 1 sperrt Bena, macht den Hafen geheim und sendet sofort. Danach
        // wird er gesperrt, ohne dass sein eigener Faden je abglich.
        pc1.daten.sperre_konto(&bena.kennung, true).unwrap();
        schreibe(&hafen(&pc1), &text(&hafen(&pc1)).replacen("sicht: alle", "sicht: spielleiter", 1));
        if nur_konten {
            crate::fernbefehle::gleiche_konten_ab(&z1).unwrap().unwrap();
        } else {
            sende_artikel(&w, &z1, &pc1).unwrap();
            crate::fernbefehle::gleiche_konten_ab(&z1).unwrap().unwrap();
        }
        assert!(sperre(&z1.geraete).zu_melden.is_some(), "die Oberfläche erfährt davon");
        crate::schutzbefehle::vergiss_anmeldung(&z1);

        // PC 2 startet, gleicht ab und sendet.
        let a = pc2.daten.melde_an(PASSWORT, None, jetzt()).unwrap();
        pc2.daten.schliesse_auf(&a);
        laufe(&z2).unwrap();
        crate::fernbefehle::gleiche_konten_ab(&z2).unwrap();
        sende_artikel(&w, &z2, &pc2).unwrap();
        let stand = crate::fernkonten::serverkonten(&w.fern(), &w.zugang).unwrap();
        let status = stand.konten.iter().find(|k| k.kennung == bena.kennung.to_string()).unwrap().status.clone();
        assert_eq!(status, "gesperrt");
        w.hole(&cora);
        assert!(!hat_hafen(&cora), "Cora sieht den Hafen nicht wieder");
    }
}

/// Geht der eigene Abgleich nicht, bekommen auch die Spieler nichts.
#[test]
fn ohne_eigenen_abgleich_geht_nichts_hinaus() {
    let w = starte();
    let bena = w.spieler("bena");
    let (pc1, _) = erster_pc(&w);
    let z = app(&w, &pc1);
    laufe(&z).unwrap();
    crate::fernbefehle::gleiche_konten_ab(&z).unwrap();
    pc1.daten.sperre_konto(&bena.kennung, true).unwrap();
    // Ein anderes Gerät mit eigenem Schlüssel hat den Stand ersetzt: Der
    // Abgleich scheitert, sobald er den Stand lesen will.
    let version = pc1.daten.geraetebasis().version;
    let fremd = Geraeteschluessel::aus(&Schluessel::neu()).versiegle_bund(&Bund::default());
    let (s, _) = pc1.fern.rufe_roh("PUT", "/admin/geraete/bund", bearer(&pc1.zugang), Some(json!({ "basis": version, "teile": [], "bund": fremd }))).unwrap();
    assert_eq!(s, 200);
    // Als wüsste dieses Gerät schon davon.
    let mut b = pc1.daten.geraetebasis();
    b.version = version + 1;
    pc1.daten.speichere_geraetebasis(&b).unwrap();
    assert!(pruefe_auf_stand(&z).is_ok());
    assert!(matches!(crate::fernbefehle::gleiche_konten_ab(&z), Err(Fehler::GeraeteZuerst)));
    assert!(matches!(sende_artikel(&w, &z, &pc1), Err(Fehler::GeraeteZuerst)));
    assert!(z.abgleich_noetig.load(Ordering::SeqCst) || !ist_auf_stand(&z));
    assert_eq!(crate::fernkonten::serverkonten(&w.fern(), &w.zugang).unwrap().konten[0].status, "aktiv");
    // Gesperrt ist nicht dasselbe wie „kein Abgleich eingerichtet“.
    crate::schutzbefehle::vergiss_anmeldung(&z);
    assert!(matches!(pruefe_auf_stand(&z), Err(Fehler::GeraeteZuerst)));
}

/// Was während des Sendens gespeichert wird, geht erst zu den Geräten.
#[test]
fn eine_aenderung_mitten_im_senden_kommt_zuerst_zu_den_geraeten() {
    use crate::archivbefehle::{Freigabe, lade_wiki_hoch};
    let w = starte();
    w.spieler("bena");
    let (pc1, _) = erster_pc(&w);
    let z = app(&w, &pc1);
    laufe(&z).unwrap();
    let n = std::cell::Cell::new(0);
    let fassung = || {
        n.set(n.get() + 1);
        if n.get() == 2 {
            schreibe(&hafen(&pc1), &text(&hafen(&pc1)).replacen("sicht: alle", "sicht: spielleiter", 1));
        }
        bringe_auf_stand(&z)
    };
    let f = Freigabe { fassung: &fassung, aufraeumen: true, wache: None };
    lade_wiki_hoch(&w.fern(), &pc1.daten, &w.zugang, jetzt(), &f, &mut |_, _| {}).unwrap();
    assert_eq!(n.get(), 2);
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    ab(&pc2);
    assert!(!text(&hafen(&pc2)).contains("sicht: alle"), "die Geräte wissen mindestens so viel wie die Spieler");
}

/// Wird mitten im Senden gesperrt, bleiben die Merklisten, wie sie sind.
#[test]
fn sperren_waehrend_des_sendens_schreibt_nichts_offen() {
    let w = starte();
    w.spieler("bena");
    let (pc1, _) = erster_pc(&w);
    let z = app(&w, &pc1);
    laufe(&z).unwrap();
    sende_artikel(&w, &z, &pc1).unwrap();
    let datei = pc1.daten.wurzel.join("spielerpakete/archiv.toml");
    let vorher = std::fs::read(&datei).unwrap();
    crate::schutzbefehle::vergiss_anmeldung(&z);
    assert!(pc1.daten.plane_spielerarchiv(jetzt(), &Default::default()).is_err());
    assert_eq!(std::fs::read(&datei).unwrap(), vorher);
}

/// Was eine frühere Version offen liegen ließ, wird nachträglich verschlüsselt.
#[test]
fn offen_liegendes_wird_nachtraeglich_verschluesselt() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    let z = app(&w, &pc1);
    laufe(&z).unwrap();
    let (pfad, inhalt) = (hafen(&pc1), text(&hafen(&pc1)));
    let basis = pc1.daten.wurzel.join("geraete/basis.json");
    let basistext = text(&basis);
    let alt = std::time::SystemTime::now() - Duration::from_secs(3600);
    std::fs::write(&pfad, &inhalt).unwrap();
    std::fs::File::options().write(true).open(&pfad).unwrap().set_modified(alt).unwrap();
    std::fs::write(&basis, &basistext).unwrap();
    assert!(alles(&pc1.daten.wurzel).contains("hafen ist offen"));
    // Nach der nächsten Anmeldung, mit dem ersten Abgleich.
    beende_abgleich(&z);
    let a = laufe(&z).unwrap();
    assert_eq!((a.hochgeladen, a.angewandt), (0, Angewandt::default()), "für die anderen Geräte ändert sich nichts");
    let da = alles(&pc1.daten.wurzel);
    assert!(!da.contains("hafen ist offen") && !da.contains("\"dateien\""));
    assert_eq!(text(&pfad), inhalt);
    let zeit = std::fs::metadata(&pfad).unwrap().modified().unwrap();
    assert!(zeit.duration_since(alt).unwrap_or_default() < Duration::from_secs(2), "das Datum bleibt");
    assert!(sperre(&z.geraete).offenes_geprueft);
    // Ohne eingeschaltete Verschlüsselung bleibt alles offen.
    let a = pc1.daten.melde_an(PASSWORT, None, jetzt()).unwrap();
    pc1.daten.setze_verschluesselung(&a, false, &mut |_, _| {}).unwrap();
    assert_eq!(pc1.daten.verschluessle_offene(&Wache::default()).unwrap(), (0, true));
    assert!(alles(&pc1.daten.wurzel).contains("hafen ist offen"));
}

/// Alle Artikeldateien einer Kennung auf einem Gerät.
fn dateien_zu(l: &Lage, kennung: &str) -> Vec<std::path::PathBuf> {
    let mut aus = Vec::new();
    let mut stapel = vec![l.daten.wurzel.clone()];
    while let Some(o) = stapel.pop() {
        for p in std::fs::read_dir(o).into_iter().flatten().flatten().map(|e| e.path()) {
            if p.is_dir() {
                stapel.push(p);
            } else if p.extension().is_some_and(|x| x == "md") && p.components().any(|c| c.as_os_str() == "artikel") && text(&p).contains(&format!("id: {kennung}\n")) {
                aus.push(p);
            }
        }
    }
    aus
}

/// Ein Gerät benennt einen Artikel um und macht ihn geheim, das andere hat
/// daran eine Änderung, die noch nicht abgeglichen ist. Es bleibt ein
/// Artikel, und die Spieler bekommen ihn nicht wieder.
#[test]
fn umbenannt_und_anderswo_geaendert_bleibt_ein_geheimer_artikel() {
    for (neuer_titel, erst_umbenannt) in [("Anleger", true), ("Zollhafen", true), ("hafen", true), ("Anleger", false), ("Zollhafen", false), ("hafen", false)] {
        let fall = format!("{neuer_titel}, {erst_umbenannt}");
        let w = starte();
        let cora = w.spieler("cora");
        let (pc1, _) = erster_pc(&w);
        let z1 = app(&w, &pc1);
        laufe(&z1).unwrap();
        sende_artikel(&w, &z1, &pc1).unwrap();
        w.hole(&cora);
        assert!(hat_hafen(&cora), "{fall}");
        let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
        let z2 = app(&w, &pc2);
        laufe(&z2).unwrap();

        // PC 1 benennt um und macht geheim, PC 2 ändert den Text.
        let alt = text(&hafen(&pc1));
        let titel = alt.lines().find(|z| z.starts_with("titel: ")).unwrap().to_string();
        let geheim = alt.replacen("sicht: alle", "sicht: spielleiter", 1).replacen(&titel, &format!("titel: {neuer_titel}"), 1);
        ablage::entferne(&hafen(&pc1)).unwrap();
        schreibe(&hafen(&pc1).with_file_name(format!("{neuer_titel}.md")), &geheim);
        schreibe(&hafen(&pc2), &alt.replace("Der Hafen ist offen.", "Der Hafen hat einen Kran."));

        let reihe = if erst_umbenannt { [(&z1, &pc1), (&z2, &pc2)] } else { [(&z2, &pc2), (&z1, &pc1)] };
        for _ in 0..2 {
            for (z, l) in reihe {
                laufe(z).unwrap();
                sende_artikel(&w, z, l).unwrap();
            }
        }
        w.hole(&cora);
        assert!(!hat_hafen(&cora), "{fall}: Cora hat den Artikel nicht mehr");
        for l in [&pc1, &pc2] {
            let da = dateien_zu(l, "hafen0001");
            assert_eq!(da.len(), 1, "{fall}: {da:?}");
            assert!(!text(&da[0]).contains("sicht: alle"), "{fall}");
        }
        let konflikte = pc1.daten.geraetekonflikte().len() + pc2.daten.geraetekonflikte().len();
        assert_eq!(konflikte, 1, "{fall}: eine Fassung wartet auf die Wahl");
    }
}

/// Zwei offene Geräte senden abwechselnd, ohne dass sich etwas ändert: Dann
/// steht auch auf dem Server nichts Neues.
#[test]
fn zwei_offene_geraete_kommen_zur_ruhe() {
    let w = starte();
    w.spieler("cora");
    let (pc1, _) = erster_pc(&w);
    let z1 = app(&w, &pc1);
    laufe(&z1).unwrap();
    sende_artikel(&w, &z1, &pc1).unwrap();
    laufe(&z1).unwrap();
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    let z2 = app(&w, &pc2);
    laufe(&z2).unwrap();
    let version = pc2.daten.geraetebasis().version;
    for runde in 0..3 {
        for (z, l) in [(&z2, &pc2), (&z1, &pc1)] {
            let r = sende_artikel(&w, z, l).unwrap();
            assert_eq!(r.konten, 0, "{runde}");
            let a = laufe(z).unwrap();
            assert_eq!((a.hochgeladen, &a.angewandt), (0, &Angewandt::default()), "{runde}");
            assert_eq!(l.daten.geraetebasis().version, version, "{runde}");
        }
    }
    let nur_listen = Angewandt { geholt: vec!["spielerpakete/archiv.toml".into()], ..Default::default() };
    assert!(!betrifft_spieler(&nur_listen));
    assert!(betrifft_spieler(&Angewandt { geloescht: vec!["Welt/artikel/a.md".into()], ..Default::default() }));
    let ki = |rel: &str| Angewandt { geholt: vec![rel.into()], geloescht: vec!["ki-verwaltung/vorlagen/v.json".into()], ..Default::default() };
    assert!(!betrifft_spieler(&ki("ki-verwaltung/bereiche/b/auftraege/a.json")));
    assert!(betrifft_spieler(&ki("Welt/artikel/a.md")));
    assert!(betrifft_spieler(&ki("ki-verwaltung/artikel/a.md")), "so hieß einmal ein Arbeitsbereich");
}

/// Berichte der KI gehen über den Dienst an das andere Gerät und werden dort
/// vereint. Den Weg zu den Spielern stören sie dabei nicht.
#[test]
fn berichte_der_ki_kommen_an_und_lassen_die_spieler_in_ruhe() {
    use kaiserreich_kern::ki::akte::{Akte, Bescheid, Punkt, Punktart};
    use kaiserreich_kern::ki::entscheidungen::setze_bescheid;
    use kaiserreich_kern::ki::ordner::{Kiordner, lies};
    let w = starte();
    w.spieler("cora");
    let (pc1, _) = erster_pc(&w);
    let z1 = app(&w, &pc1);
    laufe(&z1).unwrap();
    sende_artikel(&w, &z1, &pc1).unwrap();
    laufe(&z1).unwrap();
    let pc2 = neuer_pc(&w, "zweit-pc", PASSWORT, None).unwrap();
    let z2 = app(&w, &pc2);
    laufe(&z2).unwrap();

    let fund = |nr: u32| json!({ "nr": nr, "stufe": "unklar", "titel": "t", "erklaerung": "e", "stellen": [], "bescheid": "offen", "bescheid_am": null });
    let akte: Akte = serde_json::from_value(json!({
        "format": 1, "id": "aktea00000001", "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "m", "blick": "alles",
        "wunsch": { "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor" }, "begonnen": "2026-12-22T12:00:00Z", "beendet": "2026-12-22T12:01:00Z",
        "stand": "fertig", "hoechstens": 5, "artikel": [], "ausgelassen": [], "entscheidungen": [],
        "bericht": { "modell": "m", "zusammenfassung": "z", "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 }, "funde": [fund(1), fund(2)], "vorschlaege": [], "bilder": [] }
    }))
    .unwrap();
    let ki = |l: &Lage| Kiordner::neu(&l.daten).unwrap();
    let datei = |l: &Lage| ki(l).auftraege(&akte.wunsch.bereich).join("aktea00000001.json");
    ki(&pc1).schreibe(&datei(&pc1), &akte).unwrap();
    assert!(!pc1.daten.wartet_auf_geraete(&Geraeteschluessel::aus(&pc1.haupt), &pc1.wache).unwrap(), "das Senden wartet nicht darauf");
    laufe(&z1).unwrap();
    let fremdes = sperre(&z2.geraete).fremdes;
    let a = laufe(&z2).unwrap().angewandt;
    assert_eq!(a.geholt, ["ki-verwaltung/bereiche/bereich000001/auftraege/aktea00000001.json"]);
    assert!(!betrifft_spieler(&a));
    assert_eq!(sperre(&z2.geraete).fremdes, fremdes, "ein laufendes Senden bleibt gültig");

    for (l, nr, bescheid) in [(&pc1, 1, Bescheid::NichtWichtig), (&pc2, 2, Bescheid::Zurueckgestellt)] {
        let punkt = Punkt { akte: akte.id.clone(), was: Punktart::Fund, nr, weitere: Default::default() };
        setze_bescheid(&ki(l), &akte.wunsch.bereich, &punkt, bescheid, None).unwrap();
    }
    for z in [&z1, &z2, &z1] {
        laufe(z).unwrap();
    }
    let [da1, da2] = [&pc1, &pc2].map(|l| lies::<Akte>(&datei(l)).unwrap());
    assert_eq!(da1, da2);
    assert_eq!(da1.bericht.unwrap().funde.iter().map(|f| f.bescheid).collect::<Vec<_>>(), [Bescheid::NichtWichtig, Bescheid::Zurueckgestellt]);
    let server = alles(&w.dienstdaten);
    assert!(!server.contains("Wiki-Lektor") && !server.contains("ki-verwaltung"), "der Server liest nichts davon");
}

/// Das Planen schreibt seine Listen nur, solange niemand die Schreibsperre
/// hält und der Lauf noch gilt.
#[test]
fn das_planen_schreibt_unter_der_schreibsperre() {
    let w = starte();
    w.spieler("cora");
    let (pc1, _) = erster_pc(&w);
    let z = app(&w, &pc1);
    laufe(&z).unwrap();
    let ordner = pc1.daten.wurzel.join("spielerpakete");
    let namen = || {
        let mut l: Vec<String> = std::fs::read_dir(&ordner).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        l.sort();
        l
    };
    let vorher = namen();
    let wa = wache(&z);
    std::thread::scope(|s| {
        let halten = sperre(&z.schreibsperre);
        let faden = s.spawn(|| pc1.daten.plane_spielerarchiv(jetzt(), &wa).map(|_| ()));
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(namen(), vorher, "solange jemand schreibt, wartet das Planen");
        beende_abgleich(&z);
        drop(halten);
        assert!(matches!(faden.join().unwrap(), Err(Fehler::Abgebrochen)));
    });
    assert_eq!(namen(), vorher);
    pc1.daten.plane_spielerarchiv(jetzt(), &wache(&z)).unwrap();
    assert!(namen().contains(&"archiv-medien.json".to_string()));
}

/// Auf jedem PC trägt ein anderer Artikel denselben Dateinamen, nur anders
/// groß geschrieben: Beide kommen auf beiden an.
#[test]
fn zwei_artikel_mit_fast_gleichem_namen_bleiben_auf_beiden_pcs() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let pc2 = neuer_pc(&w, "PC 2", PASSWORT, None).unwrap();
    ab(&pc2);
    let alt = text(&hafen(&pc1));
    let kennung = kaiserreich_kern::artikel::Artikel::lies(&alt).unwrap().kopf.id.to_string();
    let neuer = alt.replace(&kennung, "neuer0001");
    let ordner = |l: &Lage| hafen(l).parent().unwrap().to_path_buf();
    std::fs::rename(hafen(&pc1), ordner(&pc1).join("haus am See.md")).unwrap();
    schreibe(&ordner(&pc2).join("Haus am See.md"), &neuer);
    for l in [&pc1, &pc2, &pc1, &pc2] {
        ab(l);
    }
    for l in [&pc1, &pc2] {
        let texte: Vec<String> = std::fs::read_dir(ordner(l)).unwrap().map(|e| text(&e.unwrap().path())).collect();
        for t in [&alt, &neuer] {
            assert_eq!(texte.iter().filter(|x| *x == t).count(), 1);
        }
        assert!(l.daten.geraetekonflikte().is_empty());
    }
}

/// 0.6.28: „Ein anderes Gerät gleicht gerade ab“ steht nur da, wenn es stimmt.
#[test]
fn die_meldung_nennt_den_wahren_grund() {
    let w = starte();
    let (pc1, _) = erster_pc(&w);
    ab(&pc1);
    let grundtext = text(&hafen(&pc1));
    let krone = hafen(&pc1).with_file_name("Krone.md");
    let kronentext = text(&krone);
    // Hier wird in jeder Runde weitergeschrieben.
    schreibe(&hafen(&pc1), &format!("{grundtext}\n\nAnfang."));
    let mut n = 0;
    let f = gleiche_ab_mit(&pc1, jetzt(), &mut |_, _| {
        n += 1;
        schreibe(&hafen(&pc1), &format!("{grundtext}\n\nRunde {n}."));
    })
    .unwrap_err();
    assert!(f.to_string().contains("hier noch etwas geändert"), "{f}");
    ab(&pc1);
    // Dort kommt in jeder Runde etwas an, hier bleibt alles stehen.
    schreibe(&krone, &format!("{kronentext}\n\nVon hier."));
    let f = gleiche_ab_mit(&pc1, jetzt(), &mut |fertig, _| {
        if fertig == 0 {
            let b = bearer(&pc1.zugang);
            let (_, t) = pc1.fern.rufe_roh("GET", "/admin/geraete/bund", b.clone(), None).unwrap();
            let v: Value = serde_json::from_str(&t).unwrap();
            let koerper = json!({ "basis": v["version"], "teile": [], "bund": v["bund"] });
            assert_eq!(pc1.fern.rufe_roh("PUT", "/admin/geraete/bund", b, Some(koerper)).unwrap().0, 200);
        }
    })
    .unwrap_err();
    assert!(f.to_string().contains("anderes Gerät"), "{f}");
}
