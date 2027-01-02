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
pub(crate) fn auspacken(w: &Welt, paket: &Path) -> Vec<(String, Vec<u8>)> {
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

pub(crate) fn als_text(eintraege: &[(String, Vec<u8>)]) -> String {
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
    for artikel in ["xylofantrat", "graf00001"] {
        b.lege_praesentation_bei(&karte, artikel, true).unwrap();
    }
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

// ---------- Geheimes bleibt geheim: Ansicht und Paket ----------

fn lege(w: &Welt, rel: &str, inhalt: &str) {
    let pfad = w.bereich.artikel_ordner().join(rel);
    fs::create_dir_all(pfad.parent().unwrap()).unwrap();
    ablage::schreibe_atomar(&pfad, inhalt.as_bytes()).unwrap();
}

/// Alles, was ein Betrachter in der App lesen kann, in Kleinbuchstaben.
fn gelesen(w: &Welt, betrachter: &crate::sicht::Betrachter) -> String {
    let mut v = Verzeichnis::neu(w.bereich.artikel_ordner());
    v.aktualisiere().unwrap();
    let sicht = v.fuer(betrachter);
    let aufbau = w.bereich.aufbau().unwrap();
    let medien = w.bereich.medien_ordner();
    let mut einst = crate::wiki::tests::kalendereinst();
    let bereich = w.daten.arbeitsbereiche().unwrap().remove(0).ergebnis.unwrap();
    einst.zufall = bereich.angaben.einstellungen.wiki.zufall.clone();
    let wiki = crate::wiki::Wiki::neu(&sicht, &aufbau, &medien).mit_einstellungen(&einst);
    let mut aus = crate::wiki::tests::alles_lesbare(&wiki, &einst);
    aus.push_str(&serde_json::to_string(&wiki.zufall(&einst.zufall, 30)).unwrap().to_lowercase());
    for e in sicht.eintraege() {
        aus.push_str(&sicht.lies(&e.kennung).unwrap().schreibe().unwrap().to_lowercase());
    }
    aus
}

/// Was Bena in der App liest und was in ihrem Paket liegt.
fn ansicht_und_paket(w: &Welt) -> [(&'static str, String); 2] {
    let bena = crate::sicht::Betrachter::Spieler { konto: w.konto.clone(), gruppen: vec![] };
    let ziel = w._tmp.path().join("Pakete");
    let paket = w.daten.erstelle_spielerpaket(&w.konto, &ziel, true, JETZT).unwrap();
    [("Ansicht", gelesen(w, &bena)), ("Paket", als_text(&auspacken(w, &paket.datei)))]
}

fn ohne(w: &Welt, worte: &[&str]) -> [(&'static str, String); 2] {
    let beide = ansicht_und_paket(w);
    for (wo, text) in &beide {
        for wort in worte {
            if let Some(p) = text.find(wort) {
                let davor: String = text[..p].chars().rev().take(200).collect::<Vec<_>>().into_iter().rev().collect();
                panic!("{wo}: „{wort}“ nach …{davor}");
            }
        }
    }
    beide
}

#[test]
fn ein_offener_codeblock_nimmt_den_geheimen_absatz_danach_nicht_mit() {
    let w = welt();
    let kopf = "absaetze:\n  cb0002:\n    sicht: spielleiter\n";
    for (nr, code) in ["```\nOffener Code", "```Code``` und Text"].into_iter().enumerate() {
        lege(
            &w,
            "Welt/Code.md",
            &artikel("codeort01", "Codeort", "welt", "Orte", kopf, &format!("<!--^cb0001-->\n{code}\n\n<!--^cb0002-->\nDer Kanzler plant Verrat.\n\n<!--^cb0003-->\nDer Marktplatz ist offen.")),
        );
        assert!(gelesen(&w, &crate::sicht::Betrachter::Spielleiter).contains("kanzler"), "{nr}: die Spielleitung liest ihn");
        for (wo, text) in ohne(&w, &["kanzler", "cb0002"]) {
            assert!(text.contains("marktplatz ist offen"), "{nr} {wo}: Offenes bleibt");
        }
    }
    // Ein geschlossener Block mit einer Leerzeile bleibt ein Absatz.
    lege(&w, "Welt/Code.md", &artikel("codeort01", "Codeort", "welt", "Orte", "", "<!--^cb0001-->\n```\nZeile A\n\nZeile B\n```\n\n<!--^cb0003-->\nDer Marktplatz ist offen."));
    let paket = &ansicht_und_paket(&w)[1].1;
    assert!(paket.contains("<!--^cb0001-->\n```\nzeile a\n\nzeile b\n```\n\n<!--^cb0003-->"), "unverändert");
}

#[test]
fn verweise_auf_geloeschtes_hinterlassen_bei_spielern_nichts() {
    let w = welt();
    let ordner = w.bereich.artikel_ordner();
    lege(
        &w,
        "Lebewesen/NPC/Zeuge.md",
        &artikel(
            "zeuge0001",
            "Zeuge",
            "lebewesen",
            "NPC",
            "felder:\n  volk: xylofantvolk\n  mitgliedschaft:\n  - wert: xylofantvolk\n    rolle: Schattenbote\nbeziehungen:\n- art: ehe\n  ziel: xylofantkind\n  name: Schattenbund\n",
            "<!--^ze0001-->\nEr kennt [den Fremden](artikel:xylofantkind).\n\n<!--^ze0002-->\n```liste\nkategorie = \"lebewesen\"\n\n[[bedingung]]\nfeld = \"volk\"\nwert = \"xylofantvolk\"\n```",
        ),
    );
    let geheime = [("Volk", "xylofantvolk"), ("Kind", "xylofantkind"), ("Rat", "xylofantrat"), ("Vater", "xylofantvater"), ("Karte", "xylofantkarte"), ("Geheimbaum", "xylofbaum")];
    let verboten = [CODEWORT, "xylof", "schattenbote", "schattenbund", "artikel fehlt", "zeile-volk"];
    let pfad = |name: &str| if name == "Geheimbaum" { ordner.join("Familien/Geheimbaum.md") } else { ordner.join(format!("Geheim/{name}.md")) };
    ohne(&w, &verboten);
    // Im Papierkorb, danach ganz gelöscht: beides Mal bleibt nichts zurück.
    let mut korb = Vec::new();
    for (name, kennung) in geheime {
        korb.push(w.bereich.papierkorb().wirf_artikel_weg(&pfad(name), name, kennung).unwrap());
    }
    for runde in ["Papierkorb", "gelöscht"] {
        for (wo, text) in ohne(&w, &verboten) {
            assert!(text.contains("er kennt den fremden."), "{runde} {wo}: der Satz bleibt als Text");
            assert!(text.contains("offenes reich") && text.contains("platz-1"), "{runde} {wo}: Offenes bleibt");
        }
        let leitung = gelesen(&w, &crate::sicht::Betrachter::Spielleiter);
        assert!(leitung.contains("artikel fehlt") && leitung.contains("schattenbote"), "{runde}: die Spielleitung sieht die Lücke");
        for id in &korb {
            let _ = fs::remove_dir_all(w.bereich.ordner.join(crate::papierkorb::ORDNER).join(id));
        }
    }
}

/// Schlagworte verraten nicht, wie ein geheimer oder gelöschter Artikel heißt.
#[test]
fn schlagworte_verraten_nichts_geloeschtes() {
    let w = welt();
    let kult = |sicht: &str| artikel("kult00001", "Drachenkult", "lebewesen", "NPC", "namen: [Schlangenbund]\n", "Ein Kult.").replace("sicht: alle", sicht);
    lege(&w, "Welt/Kult.md", &kult("sicht: alle"));
    lege(&w, "Welt/Schenke.md", &artikel("schenke01", "Schenke", "lebewesen", "NPC", "felder:\n  volk: kult00001\n", "Hier trifft sich [eine Runde](artikel:kult00001) am Abend."));
    // Beim Einlesen der Weltdaten festgeschrieben, einmal schon mit Kennung.
    lege(&w, "Welt/Turm.md", &artikel("turm00001", "Turm", "lebewesen", "NPC", "schlagworte: [Drachenkult, Schlangenbund, kult00001, Handel, abgeschlossen]\nschlagworte_fest: true\n", "Hoch."));
    // Hier steht der Name offen im Text.
    lege(&w, "Welt/Markt.md", &artikel("markt0001", "Markt", "lebewesen", "NPC", "schlagworte: [Marktgeruecht, Zeltplatz]\n", "Ein Marktgeruecht geht um."));
    let aufbau = w.bereich.aufbau().unwrap();
    let medien = w.bereich.medien_ordner();
    let verzeichnis = || {
        let mut v = Verzeichnis::neu(w.bereich.artikel_ordner());
        v.aktualisiere().unwrap();
        v
    };
    let erzeuge = |mit_korb: bool| {
        let v = verzeichnis();
        let wiki = crate::wiki::Wiki::neu(&v, &aufbau, &medien);
        if mit_korb { wiki.mit_papierkorb(w.bereich.papierkorb()) } else { wiki }.erzeuge_schlagworte().unwrap();
    };
    let roh = |k: &str| verzeichnis().lies(&crate::kennung::Kennung::parse(k).unwrap()).unwrap().kopf.schlagworte;
    erzeuge(true);
    assert!(roh("schenke01").contains(&"Drachenkult".to_string()), "solange er offen ist: {:?}", roh("schenke01"));

    let verboten = ["drachenkult", "schlangenbund", "kult00001"];
    lege(&w, "Welt/Kult.md", &kult("sicht: spielleiter"));
    ohne(&w, &verboten);
    let eintrag = w.bereich.papierkorb().wirf_artikel_weg(&w.bereich.artikel_ordner().join("Welt/Kult.md"), "Drachenkult", "kult00001").unwrap();
    for (wo, text) in ohne(&w, &verboten) {
        assert!(text.contains("handel") && text.contains("abgeschlossen") && text.contains("marktgeruecht"), "{wo}: andere bleiben");
    }
    // Endgültig gelöscht: Den Namen kennt danach niemand mehr.
    let v = verzeichnis();
    let kopie = Artikel::lies_datei(&w.bereich.papierkorb().inhalt_von(&eintrag).unwrap()).unwrap();
    w.bereich.papierkorb().loesche_endgueltig(&eintrag).unwrap();
    crate::wiki::Wiki::neu(&v, &aufbau, &medien).vergiss_schlagworte_von(&kopie).unwrap();
    ohne(&w, &verboten);
    assert_eq!(roh("turm00001"), ["Handel", "abgeschlossen"]);
    assert!(!roh("schenke01").contains(&"Drachenkult".to_string()));
    // Neu erzeugt wird aus der Lücke kein Schlagwort.
    for mit_korb in [true, false] {
        erzeuge(mit_korb);
        assert!(!roh("schenke01").iter().any(|w| w == "kult00001"), "{:?}", roh("schenke01"));
        ohne(&w, &verboten);
    }
    // Ein früherer Stand mit der Kennung als Schlagwort.
    lege(&w, "Welt/Schenke.md", &artikel("schenke01", "Schenke", "lebewesen", "NPC", "schlagworte: [Drachenkult, kult00001]\n", "Hier trifft sich eine Runde."));
    ohne(&w, &verboten);
}

#[test]
fn unterkategorien_ohne_sichtbaren_artikel_nennt_niemand_den_spielern() {
    let w = welt();
    let mut aufbau = w.bereich.aufbau().unwrap();
    let k = aufbau.kategorien.iter_mut().find(|k| k.kennung == "lebewesen").unwrap();
    k.unter.push("Kanzlerverrat".into());
    k.symbole.insert("Kanzlerverrat".into(), "krone".into());
    k.unter_frueher.insert("Kanzlerplan".into(), "Kanzlerverrat".into());
    w.bereich.speichere_aufbau(&aufbau).unwrap();
    lege(&w, "Geheim/Kanzler.md", &artikel("geheimk01", "Der Kanzler", "lebewesen", "Kanzlerverrat", "", "Kanzler.").replace("sicht: alle", "sicht: spielleiter"));
    let mut bereich = w.daten.arbeitsbereiche().unwrap().remove(0).ergebnis.unwrap();
    let platz = |unter: &str, frage: &str| crate::wiki::Zufallsquelle { kategorie: "lebewesen".into(), unter: Some(unter.into()), frage: Some(frage.into()) };
    bereich.angaben.einstellungen.wiki.zufall = vec![platz("Kanzlerverrat", "Wer folgt dem Kanzler?"), platz("NPC", "Wer kommt vorbei?")];
    bereich.speichere().unwrap();

    let leitung = gelesen(&w, &crate::sicht::Betrachter::Spielleiter);
    assert!(leitung.contains("kanzlerverrat") && leitung.contains("wer folgt dem kanzler?"));
    for (wo, text) in ohne(&w, &["kanzler"]) {
        assert!(text.contains("wer kommt vorbei?") && text.contains("npc"), "{wo}: belegte Plätze bleiben");
    }
}

#[test]
fn kategorien_ohne_sichtbaren_artikel_nennt_niemand_den_spielern() {
    let w = welt();
    let mut aufbau = w.bereich.aufbau().unwrap();
    aufbau.kategorien.push(crate::aufbau::Kategorie { kennung: "geheimbuende".into(), name: "Geheimbünde".into(), ..Default::default() });
    let k = aufbau.kategorien.iter_mut().find(|k| k.kennung == "lebewesen").unwrap();
    k.felder.push(crate::aufbau::Felddef { kennung: "treue".into(), name: "Treue".into(), art: crate::aufbau::Feldart::Verweis, ziel: vec!["geheimbuende".into(), "lebewesen".into()], ..Default::default() });
    w.bereich.speichere_aufbau(&aufbau).unwrap();
    lege(&w, "Geheim/Bund.md", &artikel("geheimb01", "Der Bund", "geheimbuende", "Orden", "", "Bund.").replace("sicht: alle", "sicht: spielleiter"));
    let mut bereich = w.daten.arbeitsbereiche().unwrap().remove(0).ergebnis.unwrap();
    bereich.angaben.einstellungen.wiki.ausgeblendet = vec!["geheimbuende".into()];
    bereich.angaben.einstellungen.wiki.offen = vec!["geheimbuende".into(), "lebewesen".into()];
    bereich.speichere().unwrap();

    let leitung = gelesen(&w, &crate::sicht::Betrachter::Spielleiter);
    assert!(leitung.contains("geheimbuende") && leitung.contains("geheimbünde"));
    for (wo, text) in ohne(&w, &["geheimbuende", "geheimbünde"]) {
        assert!(text.contains("lebewesen"), "{wo}: belegte Kategorien bleiben");
    }
}

#[test]
fn zwei_dateien_mit_einer_kennung_zeigen_nur_was_beide_erlauben() {
    let w = welt();
    let offen = |zeit: &str, sicht: &str, text: &str| artikel("doppel001", "Doppelort", "welt", "Orte", "", text).replace("sicht: alle", sicht).replace("2026-01-02T", zeit);
    // Die offene Datei ist einmal die neuere, einmal die ältere, und liegt
    // einmal vor, einmal hinter der geheimen.
    for (a, b) in [("2026-02-01T", "2026-03-01T"), ("2026-03-01T", "2026-02-01T"), ("2026-02-01T", "2026-02-01T")] {
        for (erste, zweite) in [("Welt/A.md", "Welt/Z.md"), ("Welt/Z.md", "Welt/A.md")] {
            lege(&w, erste, &offen(a, "sicht: alle", "Doppelmarke offen."));
            lege(&w, zweite, &offen(b, "sicht: spielleiter", "Doppelmarke geheim."));
            ohne(&w, &["doppelmarke", "doppel001", "doppelort"]);
        }
        // Und derselbe Absatz, in einer der Dateien geheim.
        let kopf = "absaetze:\n  dp0002:\n    sicht: spielleiter\n";
        let text = "<!--^dp0001-->\nOffene Doppelmarke.\n\n<!--^dp0002-->\nVerborgene Spur.";
        lege(&w, "Welt/A.md", &artikel("doppel001", "Doppelort", "welt", "Orte", "", text).replace("2026-01-02T", a));
        lege(&w, "Welt/Z.md", &artikel("doppel001", "Doppelort", "welt", "Orte", kopf, text).replace("2026-01-02T", b));
        for (wo, t) in ohne(&w, &["verborgene spur"]) {
            assert!(t.contains("offene doppelmarke"), "{wo}");
        }
    }
}

/// Ein ganzes Paket nach einem älteren: Was nicht mehr dazugehört, geht,
/// auch wenn das Paket es nicht nennt. Eigenes bleibt.
#[test]
fn nach_einem_ganzen_paket_bleibt_nichts_altes_liegen() {
    let w = welt();
    let ziel = w._tmp.path().join("Pakete");
    lege(&w, "Welt/Turm.md", &artikel("turmort01", "Turmort", "welt", "Orte", "bild: orte/turm.png\n", "Turmtext."));
    ablage::schreibe_atomar(&w.bereich.medien_ordner().join("orte/turm.png"), b"Turmbild").unwrap();
    let erstes = w.daten.erstelle_spielerpaket(&w.konto, &ziel, true, JETZT).unwrap();
    let kopie = w._tmp.path().join("erstes.kaiserreich-paket");
    fs::copy(&erstes.datei, &kopie).unwrap();
    let sp = Datenordner::neu(w._tmp.path().join("Bei Bena").join("Kaiserreich-Daten"));
    krypto::merke_schluessel(schluessel_id(&w.konto, 0), w.daten.paketkonto(&w.konto).unwrap().schluessel);
    sp.lies_spielerpaket_ein(&kopie, Some(&w.startkennwort), JETZT).unwrap();
    let bereich = sp.arbeitsbereiche().unwrap().remove(0).ergebnis.unwrap();
    let artikeldatei = bereich.artikel_ordner().join("turmort01.md");
    let bild = bereich.medien_ordner().join("orte/turm.png");
    assert!(artikeldatei.is_file() && bild.is_file());
    let eigenes = bereich.ordner.join("lese-ecke/meins.toml");
    ablage::schreibe_atomar(&eigenes, b"eigen = true").unwrap();

    fs::remove_file(w.bereich.artikel_ordner().join("Welt/Turm.md")).unwrap();
    let zweites = w.daten.erstelle_spielerpaket(&w.konto, &ziel, true, JETZT + 60).unwrap();
    assert!(zweites.ganz);
    sp.lies_spielerpaket_ein(&zweites.datei, Some(&w.startkennwort), JETZT + 60).unwrap();
    assert!(!artikeldatei.exists() && !bild.exists());
    assert!(eigenes.is_file(), "Eigenes bleibt");
    assert!(bereich.artikel_ordner().join("graf00001.md").is_file());
}

/// Geteilte Ordner (0.6.5): nur bei den Gewählten, nur mit dem, was sie
/// sehen dürfen, und nach dem Entziehen nirgends mehr.
#[test]
fn geteilte_ordner_reisen_nur_zu_den_gewaehlten_und_ohne_geheimes() {
    use crate::leseecke::{ADMIN as LESENDER, LeseEcke, Leseordner, Teilen};
    use crate::sicht::Betrachter;
    let w = welt();
    lege(&w, "Welt/Zu.md", &artikel("geheimort1", "Quarzkeller", "welt", "Orte", "sicht: spielleiter\n", "Zu."));
    let ordner = |name: &str, artikel: &[&str], teilen: Option<Teilen>| Leseordner { name: name.into(), artikel: artikel.iter().map(|a| a.to_string()).collect(), titelbild: "geheimort1".into(), teilen, ..Leseordner::default() };
    let mit = |t: Teilen| Some(t);
    let ich = w.konto.als_str().to_string();
    let setze = |liste: Vec<Leseordner>| {
        w.bereich.speichere_lese_ecke(LESENDER, LeseEcke { ordner: liste, ..LeseEcke::default() }).unwrap();
        let ziel = w._tmp.path().join("Pakete");
        let paket = w.daten.erstelle_spielerpaket(&w.konto, &ziel, true, JETZT).unwrap();
        als_text(&auspacken(&w, &paket.datei))
    };
    let text = setze(vec![
        ordner("Mein Zirkelplan", &["geheimort1", "bildort01"], mit(Teilen { spieler: vec![ich.clone()], name: "Reiseziele".into(), ..Teilen::default() })),
        ordner("Nurgeheim", &["geheimort1"], mit(Teilen { alle: true, ..Teilen::default() })),
        ordner("Fremdkram", &["bildort01"], mit(Teilen { spieler: vec!["jemandanders".into()], ..Teilen::default() })),
        ordner("Privatkram", &["bildort01"], None),
    ]);
    assert!(text.contains("reiseziele"), "{text}");
    for wort in ["zirkelplan", "nurgeheim", "fremdkram", "privatkram", "geheimort1", "quarzkeller", "jemandanders"] {
        assert!(!text.contains(wort), "„{wort}“ steht im Paket");
    }
    // Auch die Spieleransicht zeigt genau das, und niemandem sonst etwas.
    let alles = |k: &str| (k != "geheimort1").then(|| k.to_string());
    let bena = Betrachter::Spieler { konto: w.konto.clone(), gruppen: vec![] };
    let da = w.bereich.geteilte_ordner(&bena, &alles);
    assert_eq!(da.iter().map(|g| (g.name.as_str(), g.artikel.clone(), g.titelbild.as_str())).collect::<Vec<_>>(), [("Reiseziele", vec!["bildort01".to_string()], "")]);
    assert!(w.bereich.geteilte_ordner(&Betrachter::Zuschauer, &alles).is_empty());
    // Über eine Gruppe.
    let g = crate::kennung::Kennung::neu();
    setze(vec![ordner("Gruppenkram", &["bildort01"], mit(Teilen { gruppen: vec![g.als_str().into()], ..Teilen::default() }))]);
    assert!(w.bereich.geteilte_ordner(&bena, &alles).is_empty());
    assert_eq!(w.bereich.geteilte_ordner(&Betrachter::Spieler { konto: w.konto.clone(), gruppen: vec![g] }, &alles).len(), 1);
    // Entzogen: Die Datei fehlt im Paket ganz.
    assert!(!setze(vec![ordner("Mein Zirkelplan", &["bildort01"], None)]).contains("reiseziele"));
}

/// 0.6.24: Spiele und Ranglisten liegen verschlossen bei und kennen nur, was
/// alle sehen dürfen.
#[test]
fn die_spiele_im_paket_kennen_nichts_geheimes() {
    let w = welt();
    let heute = "2027-01-15";
    w.daten.bereite_raetsel(heute).unwrap();
    let paket = w.daten.erstelle_spielerpaket(&w.konto, &w._tmp.path().join("Pakete"), false, JETZT).unwrap();
    let eintraege = auspacken(&w, &paket.datei);
    let (_, bytes) = eintraege.iter().find(|(n, _)| n.ends_with(crate::spiele::SPIELERDATEI)).expect("die Spiele liegen bei");
    assert!(!eintraege.iter().any(|(n, _)| n.ends_with(crate::spiele::PLANDATEI)));
    let ort = tempfile::tempdir().unwrap();
    let mut beim_spieler = w.daten.arbeitsbereich(w.bereich.angaben.id.als_str()).unwrap();
    beim_spieler.ordner = ort.path().to_path_buf();
    fs::write(ort.path().join(crate::spiele::SPIELERDATEI), bytes).unwrap();
    let f = beim_spieler.spielefassung().unwrap();
    let mut v = Verzeichnis::neu(w.bereich.artikel_ordner());
    v.aktualisiere().unwrap();
    let offen = v.fuer(&crate::sicht::Betrachter::Zuschauer);
    let genannt: Vec<_> = f.artikel.values().flat_map(|u| u.values()).flatten().collect();
    assert!(!genannt.is_empty() && genannt.iter().all(|k| offen.finde_str(k).is_some()));
    let geheim: Vec<_> = v.eintraege().filter(|e| offen.finde(&e.kennung).is_none()).collect();
    assert!(!geheim.is_empty());
    let text = serde_json::to_string(&f).unwrap();
    assert!(geheim.iter().all(|e| !text.contains(&format!("\"{}\"", e.kennung.als_str()))));

    // Beim Spieler fehlt alles Geheime schon in den Dateien. Länge, Erwähnungen,
    // Jahre und Bilder kommen dort genauso heraus: Kein Wert zählt Geheimes mit.
    let spieler = Datenordner::neu(w._tmp.path().join("Spieler"));
    spieler.lies_spielerpaket_ein(&paket.datei, Some(&w.startkennwort), JETZT + 10).unwrap();
    let seins = spieler.arbeitsbereiche().unwrap().remove(0).ergebnis.unwrap();
    let mut dort = Verzeichnis::neu(seins.artikel_ordner());
    dort.aktualisiere().unwrap();
    let stoff = |v: &Verzeichnis, offen: &Verzeichnis, b: &Arbeitsbereich| {
        let (aufbau, medien) = (b.aufbau().unwrap(), b.medien_ordner());
        crate::spiele::stoff(&crate::wiki::Wiki::neu(v, &aufbau, &medien), offen, &aufbau)
    };
    let (hier, bei_ihm) = (stoff(&v, &offen, &w.bereich), stoff(&dort, &dort.fuer(&crate::sicht::Betrachter::Zuschauer), &seins));
    assert!(hier.values().any(|s| s.woerter > 0) && hier.values().any(|s| s.erwaehnungen > 0));
    for (k, s) in &hier {
        assert_eq!(bei_ihm.get(k), Some(s), "{k}");
    }

    // Ohne das Spiel liegt nichts bei.
    let mut e = w.bereich.angaben.einstellungen.clone();
    e.wiki.raetsel = false;
    w.daten.aendere_arbeitsbereich(w.bereich.angaben.id.als_str(), "Testwelt", Art::Welt, e).unwrap();
    let paket = w.daten.erstelle_spielerpaket(&w.konto, &w._tmp.path().join("Pakete"), false, JETZT + 60).unwrap();
    assert!(!auspacken(&w, &paket.datei).iter().any(|(n, _)| n.ends_with(".dat")));
}
