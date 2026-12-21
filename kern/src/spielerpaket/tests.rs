//! Prüfungen für das Spielerpaket (Schritt 10). Alle Daten sind erfunden.

use std::fs;
use std::io::Read;
use std::path::Path;

use super::*;
use crate::datenordner::Art;
use crate::krypto::Kosten;
use crate::wiki::tests::{CODEWORT, artikel, codewortwelt};

pub(crate) const JETZT: u64 = 1_800_000_000;
pub(crate) const ADMIN: &str = "Admin Passwort 1";
const SPIELER: &str = "Bena Passwort 1";

fn kopiere(von: &Path, nach: &Path) {
    fs::create_dir_all(nach).unwrap();
    for e in fs::read_dir(von).unwrap().flatten() {
        let ziel = nach.join(e.file_name());
        if e.path().is_dir() {
            kopiere(&e.path(), &ziel);
        } else {
            fs::copy(e.path(), ziel).unwrap();
        }
    }
}

pub(crate) struct Welt {
    pub(crate) _tmp: tempfile::TempDir,
    pub(crate) daten: Datenordner,
    pub(crate) bereich: Arbeitsbereich,
    pub(crate) konto: Kennung,
    pub(crate) startkennwort: String,
}

/// Die Codewort-Welt aus Schritt 4c als verschlüsselter Datenordner der
/// Spielleitung, mit Bildern und einem Konto „bena“.
pub(crate) fn welt() -> Welt {
    let (artikelort, _v, aufbau) = codewortwelt();
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Spielleitung"));
    let bereich = daten.lege_arbeitsbereich_an("Testwelt", Art::Welt).unwrap();
    kopiere(artikelort.path(), &bereich.artikel_ordner());
    let mut aufbau = aufbau;
    aufbau.staende = vec!["Altstand".into(), "Neu".into()];
    fs::write(
        bereich.ordner.join(crate::aufbau::DATEI),
        toml::to_string(&aufbau).unwrap(),
    )
    .unwrap();
    // Ein offenes Bild, ein geheimes (nur die geheime Karte nennt es) und
    // eines, das niemand benutzt.
    fs::write(
        bereich.artikel_ordner().join("Welt/Bildort.md"),
        artikel(
            "bildort01",
            "Bildort",
            "welt",
            "Orte",
            "bild: orte/offen.png\n",
            "Ein offener Ort.",
        ),
    )
    .unwrap();
    let medien = bereich.medien_ordner();
    fs::create_dir_all(medien.join("karten")).unwrap();
    fs::create_dir_all(medien.join("orte")).unwrap();
    fs::write(
        medien.join("karten/xylofant.png"),
        b"geheimes Bild vom xylofant",
    )
    .unwrap();
    fs::write(medien.join("orte/offen.png"), b"offenes Bild").unwrap();
    fs::write(medien.join("unbenutzt.png"), b"niemand braucht mich").unwrap();

    let (anmeldung, _) = daten
        .richte_schutz_ein_mit(ADMIN, Kosten::PROBE, Kosten::PROBE)
        .unwrap();
    daten.schliesse_auf(&anmeldung);
    daten
        .setze_verschluesselung(&anmeldung, true, &mut |_, _| {})
        .unwrap();
    assert!(
        krypto::datei_ist_verschluesselt(&medien.join("orte/offen.png")),
        "die Welt der Spielleitung ist verschlüsselt"
    );
    let brief = daten
        .lege_konto_an_mit("bena", "Bena", &[], JETZT, Kosten::PROBE, Kosten::PROBE)
        .unwrap();
    Welt {
        _tmp: tmp,
        daten,
        bereich,
        konto: brief.konto.kennung,
        startkennwort: brief.startkennwort,
    }
}

/// Öffnet ein Paket mit dem Kontoschlüssel und liefert jeden Eintrag mit Inhalt.
fn auspacken(w: &Welt, paket: &Path) -> Vec<(String, Vec<u8>)> {
    let pk = w.daten.paketkonto(&w.konto).unwrap();
    let (_, start) = lies_kopf(paket).unwrap();
    let roh = fs::read(paket).unwrap();
    krypto::merke_schluessel(schluessel_id(&w.konto, 0), pk.schluessel.clone());
    let zip = krypto::entschluessle(&roh[start as usize..], paket).unwrap();
    let mut archiv = ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    (0..archiv.len())
        .map(|i| {
            let mut e = archiv.by_index(i).unwrap();
            let mut bytes = Vec::new();
            e.read_to_end(&mut bytes).unwrap();
            (e.name().to_string(), bytes)
        })
        .collect()
}

fn als_text(eintraege: &[(String, Vec<u8>)]) -> String {
    eintraege
        .iter()
        .map(|(n, b)| format!("== {n}\n{}\n", String::from_utf8_lossy(b)))
        .collect::<String>()
        .to_lowercase()
}

#[test]
fn im_ausgepackten_paket_steht_kein_einziges_geheimnis() {
    let w = welt();
    let ziel = w._tmp.path().join("Pakete");
    let erstellt = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT)
        .unwrap();
    assert!(erstellt.ganz);
    assert_eq!(
        erstellt.datei.file_name().unwrap().to_string_lossy(),
        "Bena.kaiserreich-paket"
    );
    let eintraege = auspacken(&w, &erstellt.datei);
    let alles = als_text(&eintraege);

    // Die Gegenprobe: In den Daten der Spielleitung steckt das Codewort.
    let quelle =
        fs::read_to_string(w.bereich.artikel_ordner().join("Geheim/Rat.md")).unwrap_or_default();
    assert!(
        quelle.is_empty() || !quelle.contains(CODEWORT),
        "die Quelle ist verschlüsselt"
    );
    let offen = ablage::lies_text(&w.bereich.artikel_ordner().join("Geheim/Rat.md")).unwrap();
    assert!(offen.to_lowercase().contains(CODEWORT));

    if let Some(stelle) = alles.find(CODEWORT) {
        panic!(
            "Das Codewort steht im Paket:\n{}",
            &alles[stelle.saturating_sub(300)..(stelle + 100).min(alles.len())]
        );
    }
    // Was der Spieler sehen darf, ist da, als Fließtext ohne Link.
    assert!(alles.contains("er dient dem rat der nacht treu"), "{alles}");
    assert!(alles.contains("graf offen"));
    // Bearbeitungsstände, die Lese-Ecke der Spielleitung und unbenutzte Bilder fehlen.
    assert!(!alles.contains("altstand"));
    assert!(
        !eintraege
            .iter()
            .any(|(n, _)| n.contains("unbenutzt") || n.contains("lese-ecke"))
    );
    // Das offene Bild liegt offen bei, das geheime nur verschlossen und ohne Namen.
    assert!(
        eintraege
            .iter()
            .any(|(n, b)| n.ends_with("medien/orte/offen.png") && b == b"offenes Bild")
    );
    let gesperrt: Vec<_> = eintraege
        .iter()
        .filter(|(n, _)| n.starts_with("gesperrt/"))
        .collect();
    assert_eq!(gesperrt.len(), 1);
    assert!(krypto::ist_verschluesselt(&gesperrt[0].1));
    assert_eq!((erstellt.bilder, erstellt.gesperrte_bilder), (2, 1));
}

#[test]
fn ohne_passwort_ist_das_paket_nicht_lesbar() {
    let w = welt();
    let ziel = w._tmp.path().join("Pakete");
    let erstellt = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT)
        .unwrap();
    let roh = fs::read(&erstellt.datei).unwrap();
    let text = String::from_utf8_lossy(&roh).to_lowercase();
    assert!(
        !text.contains("graf offen") && !text.contains("offenes bild"),
        "nichts aus der Welt steht offen in der Datei"
    );
    // Der Kontoschlüssel ist nicht im Bund: Nur das Passwort öffnet das Paket.
    krypto::vergiss_schluessel(schluessel_id(&w.konto, 0));
    let spieler = Datenordner::neu(w._tmp.path().join("Bei Bena"));
    assert!(matches!(
        spieler.lies_spielerpaket_ein(&erstellt.datei, None, JETZT),
        Err(Fehler::FalschesPasswort)
    ));
    assert!(matches!(
        spieler.lies_spielerpaket_ein(&erstellt.datei, Some("falsch geraten 1"), JETZT),
        Err(Fehler::FalschesPasswort)
    ));
    assert!(
        !spieler.wurzel.join(konten::SPIELERKONTO).exists(),
        "ein gescheitertes Einlesen legt nichts an"
    );
    // Ein verändertes Paket fällt auf.
    let mut kaputt = roh.clone();
    let n = kaputt.len() - 40;
    kaputt[n] ^= 1;
    let kaputt_datei = ziel.join("kaputt.kaiserreich-paket");
    fs::write(&kaputt_datei, kaputt).unwrap();
    assert!(
        spieler
            .lies_spielerpaket_ein(&kaputt_datei, Some(&w.startkennwort), JETZT)
            .is_err()
    );
    // Und die Spielleitung kann ihren eigenen Datenordner nicht damit füllen.
    assert!(matches!(
        w.daten
            .lies_spielerpaket_ein(&erstellt.datei, Some(&w.startkennwort), JETZT),
        Err(Fehler::KeinSpielerordner(_))
    ));
}

#[test]
fn ein_neues_paket_bringt_nur_aenderungen_und_laesst_eigenes_stehen() {
    let w = welt();
    let ziel = w._tmp.path().join("Pakete");
    let erstes = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT)
        .unwrap();
    krypto::vergiss_schluessel(schluessel_id(&w.konto, 0));

    // Beim Spieler: erstes Einlesen mit dem Startkennwort, dann Anmelden mit eigenem Passwort.
    let spieler = Datenordner::neu(w._tmp.path().join("Bei Bena").join("Kaiserreich-Daten"));
    let ein = spieler
        .lies_spielerpaket_ein(&erstes.datei, Some(&w.startkennwort), JETZT)
        .unwrap();
    assert_eq!(
        (ein.anzeigename.as_str(), ein.welten.clone()),
        ("Bena", vec!["Testwelt".to_string()])
    );
    assert!(spieler.ist_spielerordner());
    assert!(
        spieler.ist_geschuetzt(),
        "ohne Anmeldung gibt die App beim Spieler nichts heraus"
    );
    assert!(spieler.schutzstand().unwrap().verschluesselung);
    let anmeldung = spieler
        .melde_spieler_an("bena", &w.startkennwort, None, Some(SPIELER), JETZT)
        .unwrap();
    spieler.schliesse_spielerordner_auf(&anmeldung);
    let bereich = spieler
        .arbeitsbereiche()
        .unwrap()
        .into_iter()
        .find_map(|e| e.ergebnis.ok())
        .unwrap();
    let graf = bereich.artikel_ordner().join("graf00001.md");
    assert!(
        krypto::datei_ist_verschluesselt(&graf),
        "beim Spieler liegt alles verschlüsselt"
    );
    assert!(ablage::lies_text(&graf).unwrap().contains("Graf Offen"));
    assert_eq!(
        ablage::lies_bytes(&bereich.medien_ordner().join("orte/offen.png")).unwrap(),
        b"offenes Bild"
    );
    assert!(
        !bereich.medien_ordner().join("karten/xylofant.png").exists(),
        "das geheime Bild liegt nur verschlossen da"
    );

    // Eigenes des Spielers: Lese-Ecke mit Notiz, Einstellungen.
    let ecke = bereich.ordner.join("lese-ecke").join("eigenes.toml");
    fs::create_dir_all(ecke.parent().unwrap()).unwrap();
    ablage::schreibe_atomar(&ecke, b"formatversion = 1\nfavoriten = [\"graf00001\"]\n").unwrap();
    ablage::schreibe_atomar(
        &spieler.wurzel.join("einstellungen.toml"),
        b"formatversion = 1\n# mein Aussehen\n",
    )
    .unwrap();
    let vorher_ecke = ablage::lies_bytes(&ecke).unwrap();

    // Die Spielleitung ändert: einen Text, gibt den Rat und die Karte frei, entfernt einen Artikel.
    let quelle = w.bereich.artikel_ordner();
    let aendere = |rel: &str, von: &str, nach: &str| {
        let pfad = quelle.join(rel);
        let text = ablage::lies_text(&pfad).unwrap();
        assert!(text.contains(von), "{rel}");
        ablage::schreibe_atomar(&pfad, text.replace(von, nach).as_bytes()).unwrap();
    };
    aendere(
        "Lebewesen/NPC/Graf.md",
        "treu und kennt",
        "treu und fürchtet",
    );
    aendere("Geheim/Rat.md", "sicht: spielleiter", "sicht: alle");
    aendere("Geheim/Karte.md", "sicht: spielleiter", "sicht: alle");
    ablage::entferne(&quelle.join("Welt/Bildort.md")).unwrap();
    let stand = w.daten.paketstand(&w.konto).unwrap();
    assert_eq!(stand.letztes, Some(JETZT));
    assert!(stand.geaendert >= 4, "{stand:?}");
    assert!(!stand.braucht_neues);

    let zweites = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT + 100)
        .unwrap();
    assert!(!zweites.ganz);
    assert_eq!(
        zweites.freigegebene_bilder, 1,
        "die Karte reist nur als Schlüssel"
    );
    assert!(zweites.bytes < erstes.bytes);
    let namen: Vec<String> = auspacken(&w, &zweites.datei)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert!(
        !namen.iter().any(|n| n.ends_with("/eisvolk01.md")),
        "Unverändertes reist nicht mit: {namen:?}"
    );

    // Ein Änderungspaket passt nicht in einen leeren Ordner.
    let fremd = Datenordner::neu(w._tmp.path().join("Leer"));
    assert!(matches!(
        fremd.lies_spielerpaket_ein(&zweites.datei, Some(SPIELER), JETZT),
        Err(Fehler::PaketPasstNicht)
    ));

    let ein = spieler
        .lies_spielerpaket_ein(&zweites.datei, None, JETZT + 200)
        .unwrap();
    assert_eq!(ein.entfernt, 2, "Bildort und sein Bild");
    assert_eq!(
        ablage::lies_bytes(&ecke).unwrap(),
        vorher_ecke,
        "die Lese-Ecke bleibt"
    );
    assert!(
        ablage::lies_text(&spieler.wurzel.join("einstellungen.toml"))
            .unwrap()
            .contains("mein Aussehen")
    );
    assert!(
        ablage::lies_text(&graf)
            .unwrap()
            .contains("treu und fürchtet")
    );
    assert!(!bereich.artikel_ordner().join("bildort01.md").exists());
    assert_eq!(
        ablage::lies_bytes(&bereich.medien_ordner().join("karten/xylofant.png")).unwrap(),
        b"geheimes Bild vom xylofant",
        "die freigegebene Karte ist jetzt lesbar"
    );
    let neu = spieler.neu_fuer_dich();
    assert!(
        neu.eintraege
            .iter()
            .any(|n| n.titel == "Xylofant-Rat" && n.art == "neu"),
        "{neu:?}"
    );
    assert!(
        neu.eintraege
            .iter()
            .any(|n| n.titel == "Graf Offen" && n.art == "geaendert"),
        "{neu:?}"
    );
    // Der Graf verweist jetzt sichtbar auf den freigegebenen Rat.
    assert!(
        ablage::lies_text(&graf)
            .unwrap()
            .contains("artikel:xylofantrat")
    );
}

#[test]
fn nach_einem_zwangs_reset_braucht_der_spieler_ein_ganzes_neues_paket() {
    let w = welt();
    let ziel = w._tmp.path().join("Pakete");
    let erstes = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT)
        .unwrap();
    assert!(!w.daten.paketstand(&w.konto).unwrap().braucht_neues);
    krypto::vergiss_schluessel(schluessel_id(&w.konto, 0));
    let spieler = Datenordner::neu(w._tmp.path().join("Bei Bena"));
    spieler
        .lies_spielerpaket_ein(&erstes.datei, Some(&w.startkennwort), JETZT)
        .unwrap();
    let anmeldung = spieler
        .melde_spieler_an("bena", &w.startkennwort, None, Some(SPIELER), JETZT)
        .unwrap();
    spieler.schliesse_spielerordner_auf(&anmeldung);
    let bereich = spieler
        .arbeitsbereiche()
        .unwrap()
        .into_iter()
        .find_map(|e| e.ergebnis.ok())
        .unwrap();
    let ecke = bereich.ordner.join("lese-ecke").join("eigenes.toml");
    fs::create_dir_all(ecke.parent().unwrap()).unwrap();
    ablage::schreibe_atomar(&ecke, b"meine Ecke").unwrap();
    let brief = w.daten.setze_konto_zurueck(&w.konto, JETZT + 10).unwrap();
    let stand = w.daten.paketstand(&w.konto).unwrap();
    assert!(stand.braucht_neues && stand.moeglich, "{stand:?}");
    let neu = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT + 20)
        .unwrap();
    assert!(neu.ganz, "nach dem Reset kommt ein ganzes Paket");
    assert!(!w.daten.paketstand(&w.konto).unwrap().braucht_neues);
    assert!(
        matches!(
            spieler.lies_spielerpaket_ein(&neu.datei, Some(&w.startkennwort), JETZT + 30),
            Err(Fehler::FalschesPasswort)
        ),
        "das alte Startkennwort gilt nicht mehr"
    );
    // Der Spieler ist mit seinem alten Passwort angemeldet und liest das neue
    // Paket mit dem neuen Startkennwort ein. Seine Lese-Ecke bekommt den
    // neuen Schlüssel und bleibt lesbar.
    spieler
        .lies_spielerpaket_ein(&neu.datei, Some(&brief.startkennwort), JETZT + 30)
        .unwrap();
    krypto::vergiss_schluessel(schluessel_id(&w.konto, 0));
    assert_eq!(
        ablage::lies_text(&ecke).unwrap(),
        "meine Ecke",
        "die Lese-Ecke ist mit dem neuen Schlüssel lesbar"
    );
    assert!(
        matches!(
            spieler.melde_spieler_an("bena", SPIELER, None, None, JETZT + 40),
            Err(Fehler::SpielerOderPasswort)
        ),
        "das alte Passwort gilt nach dem Reset nicht mehr"
    );
    spieler
        .melde_spieler_an(
            "bena",
            &brief.startkennwort,
            None,
            Some("Neues Passwort 2"),
            JETZT + 40,
        )
        .unwrap();
}

#[test]
fn ohne_angemeldete_spielleitung_gibt_es_kein_paket() {
    let w = welt();
    w.daten.schliesse_ab();
    assert!(
        w.daten
            .erstelle_spielerpaket(&w.konto, &w._tmp.path().join("Pakete"), false, JETZT)
            .is_err()
    );
}

/// Öffnet eine PowerPoint-Datei (ein ZIP) und liefert alle Teile als Text.
fn pptx_text(daten: &[u8]) -> String {
    let mut archiv = ZipArchive::new(std::io::Cursor::new(daten)).unwrap();
    (0..archiv.len())
        .map(|i| {
            let mut e = archiv.by_index(i).unwrap();
            let mut bytes = Vec::new();
            e.read_to_end(&mut bytes).unwrap();
            format!("== {}\n{}\n", e.name(), String::from_utf8_lossy(&bytes))
        })
        .collect::<String>()
        .to_lowercase()
}

#[test]
fn praesentationen_kommen_ohne_geheimes_ins_paket() {
    use crate::praesentationen::Folienverweis;
    use crate::praesentationen::spielerkopie::tests::{CODEWORT as PPTX_CODEWORT, beispiel};
    let w = welt();
    let b = &w.bereich;
    let verweis = |folie, artikel: &str| Folienverweis {
        folie,
        artikel: artikel.into(),
        x: 10.0,
        y: 10.0,
    };
    // Offen: eine PowerPoint mit ausgeblendeter Folie, Sprechernotiz,
    // Kommentar und Links auf einen geheimen und einen offenen Artikel.
    let offen = b
        .lege_praesentation_ab(
            "Abend 1.pptx",
            &beispiel("xylofantrat", "graf00001"),
            Some("Sitzungen"),
        )
        .unwrap();
    b.aendere_praesentation(
        &offen,
        "Abend 1",
        false,
        vec![
            verweis(0, "xylofantrat"),
            verweis(1, "graf00001"),
            verweis(2, "graf00001"),
        ],
    )
    .unwrap();
    let karte = b
        .lege_praesentation_ab("Karte.pdf", b"%PDF-1.7 offene Karte", None)
        .unwrap();
    b.aendere_praesentation(&karte, "Karte", false, vec![])
        .unwrap();
    // Angaben, die die App (noch) nicht kennt, etwa aus einer neueren
    // Fassung, bleiben bei der Spielleitung, kommen aber nicht ins Paket.
    let angaben = b
        .praesentationen_ordner()
        .join(&karte)
        .join("praesentation.toml");
    let mut text = crate::ablage::lies_text(&angaben).unwrap();
    text.push_str("\nkuenftige_angabe = \"xylofant hinter der Karte\"\n");
    crate::ablage::schreibe_atomar(&angaben, text.as_bytes()).unwrap();
    assert!(
        b.lies_angaben(&karte)
            .unwrap()
            .weitere
            .contains_key("kuenftige_angabe")
    );
    // Geheim (so ist jede neue), in einem Ordner, der nur sie enthält.
    b.lege_praesentation_ab(
        "Plan des Xylofant.pdf",
        b"%PDF-1.7 xylofant",
        Some("Xylofant-Ordner"),
    )
    .unwrap();
    // Nur für Anna freigegeben.
    let anna = b
        .lege_praesentation_ab("Anna.pdf", b"%PDF-1.7 xylofant fuer anna", None)
        .unwrap();
    b.aendere_praesentation_frei(
        &anna,
        "Xylofant für Anna",
        true,
        Some(&crate::sicht::Freigabe {
            spieler: vec![Kennung::parse("annaanna").unwrap()],
            gruppen: vec![],
        }),
        vec![],
    )
    .unwrap();

    let ziel = w._tmp.path().join("Pakete");
    let erstellt = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT)
        .unwrap();
    assert_eq!(erstellt.praesentationen, 2);
    let eintraege = auspacken(&w, &erstellt.datei);
    let mut alles = als_text(&eintraege);
    let kopie = eintraege
        .iter()
        .find(|(n, _)| n.ends_with(&format!("praesentationen/{offen}/praesentation.pptx")))
        .expect("die offene Präsentation ist dabei");
    alles.push_str(&pptx_text(&kopie.1));
    // Gegenprobe: In der Datei der Spielleitung stehen beide Codewörter.
    let original = pptx_text(
        &ablage::lies_bytes(
            &b.praesentationen_ordner()
                .join(&offen)
                .join("praesentation.pptx"),
        )
        .unwrap(),
    );
    for wort in [CODEWORT, &PPTX_CODEWORT.to_lowercase()] {
        assert!(original.contains(wort), "Gegenprobe: {wort}");
        if let Some(stelle) = alles.find(wort) {
            panic!(
                "„{wort}“ steht im Paket:\n{}",
                &alles[stelle.saturating_sub(300)..(stelle + 100).min(alles.len())]
            );
        }
    }
    assert!(
        alles.contains("graf00001"),
        "der Link auf den offenen Artikel bleibt"
    );
    assert!(!alles.contains("anna"), "auch die Freigaben anderer fehlen");

    // Beim Spieler: zwei Präsentationen, der Verweis der zweiten Folie
    // rückt auf Folie 2 (ab 0: 1), der auf die ausgeblendete fällt weg.
    krypto::vergiss_schluessel(schluessel_id(&w.konto, 0));
    let spieler = Datenordner::neu(w._tmp.path().join("Bei Bena").join("Kaiserreich-Daten"));
    spieler
        .lies_spielerpaket_ein(&erstellt.datei, Some(&w.startkennwort), JETZT)
        .unwrap();
    let anmeldung = spieler
        .melde_spieler_an("bena", &w.startkennwort, None, Some(SPIELER), JETZT)
        .unwrap();
    spieler.schliesse_spielerordner_auf(&anmeldung);
    let bereich = spieler
        .arbeitsbereiche()
        .unwrap()
        .into_iter()
        .find_map(|e| e.ergebnis.ok())
        .unwrap();
    let u = bereich.praesentationen().unwrap();
    assert_eq!(
        u.ordner.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(),
        ["Sitzungen"]
    );
    assert_eq!(
        u.ohne_ordner
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["Karte"]
    );
    let p = &u.ordner[0].praesentationen[0];
    assert!(!p.nur_spielleitung);
    assert_eq!(
        p.verweise
            .iter()
            .map(|v| (v.folie, v.artikel.as_str()))
            .collect::<Vec<_>>(),
        [(1, "graf00001")]
    );
    assert!(
        krypto::datei_ist_verschluesselt(&p.datei),
        "beim Spieler verschlüsselt"
    );
    assert!(ablage::lies_bytes(&p.datei).unwrap().starts_with(b"PK"));
    assert_eq!(
        bereich
            .praesentationsnamen(&crate::sicht::Betrachter::Spieler {
                konto: w.konto.clone(),
                gruppen: vec![]
            })
            .len(),
        2
    );
}

#[test]
fn die_vorgaben_fuer_den_spieler_assistenten_reisen_im_paket_mit() {
    // Schritt 15: Hat die Spielleitung den Spieler-Assistenten angepasst,
    // liest die App des Spielers das aus seiner Welt; sonst gilt der
    // Werkszustand.
    use crate::einrichtung::{Anpassung, Empfehlung, Nachtragsart};
    let w = welt();
    let ziel = w._tmp.path().join("Pakete");
    let ohne = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, false, JETZT)
        .unwrap();
    let eintraege = auspacken(&w, &ohne.datei);
    assert!(
        !eintraege.iter().any(|(n, _)| n.ends_with("einrichtung-spieler.toml")),
        "im Werkszustand geht nichts mit"
    );
    krypto::vergiss_schluessel(schluessel_id(&w.konto, 0));

    let spieler_vorgabe = Anpassung {
        gross: Some(vec!["fenster.modus".into()]),
        empfehlungen: [(
            "hinweise.dauer".to_string(),
            Empfehlung {
                aus: false,
                wert: Some(toml::Value::Integer(10)),
                text: Some("Lies in Ruhe.".into()),
            },
        )]
        .into(),
        willkommen: Some("Willkommen in Augustien!".into()),
        ..Default::default()
    };
    w.daten
        .passe_einrichtung_an(
            Anpassung::default(),
            spieler_vorgabe.clone(),
            Nachtragsart::Automatisch,
        )
        .unwrap();
    let mit = w
        .daten
        .erstelle_spielerpaket(&w.konto, &ziel, true, JETZT)
        .unwrap();
    krypto::vergiss_schluessel(schluessel_id(&w.konto, 0));

    let spieler = Datenordner::neu(w._tmp.path().join("Bei Bena").join("Kaiserreich-Daten"));
    spieler
        .lies_spielerpaket_ein(&mit.datei, Some(&w.startkennwort), JETZT)
        .unwrap();
    let anmeldung = spieler
        .melde_spieler_an("bena", &w.startkennwort, None, Some(SPIELER), JETZT)
        .unwrap();
    spieler.schliesse_spielerordner_auf(&anmeldung);
    assert_eq!(spieler.spielervorgabe(), Some(spieler_vorgabe));
    // Die Anpassung des Admin-Assistenten der Spielleitung bleibt bei ihr.
    assert_eq!(spieler.lies_einrichtung().unwrap().admin, Anpassung::default());
}
