use super::*;

use std::collections::BTreeSet;

fn ordner() -> (tempfile::TempDir, Datenordner) {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("daten"));
    (tmp, daten)
}

/// Der Schrittkatalog der Oberfläche.
const KATALOG: &str = include_str!("../../../src/lib/einrichtung/katalog.json");

/// Alle Einstellungen der App als „abschnitt.feld“, aus den Vorgaben.
fn alle_einstellungen() -> BTreeSet<String> {
    // Leere Angaben fallen beim Schreiben weg. Hier ist jede gefüllt, damit
    // jedes Feld zu sehen ist. Eine neue Angabe, die leer wegfällt, gehört
    // ebenso hierher; sonst sieht der Wächter sie nicht.
    let einst: crate::einstellungen::Einstellungen = toml::from_str(
        r##"
formatversion = 1
[allgemein]
statistikkacheln = ["kategorien"]
[aussehen]
fensterfarbe = "#112233"
hintergrund = "bild.png"
eigene_schrift = "schrift.ttf"
[fenster]
x = 1
y = 1
[hauptmenue]
interaktiv = "Film.mp4"
[sicherung]
ordner = "C:/Sicherungen"
letzte_probe = "2026-01-01T00:00:00Z"
[export]
ordner = "C:/Exporte"
zuletzt = "2026-01-01T00:00:00Z"
dauer_sekunden = 1
umfang = 1
klartext = true
[tastenkuerzel]
"tab.schliessen" = "Strg+W"
"##,
    )
    .unwrap();
    let wert = serde_json::to_value(einst).unwrap();
    let mut aus = BTreeSet::new();
    for (abschnitt, inhalt) in wert.as_object().unwrap() {
        if abschnitt == "formatversion" {
            continue;
        }
        // Die Tastenkürzel sind eine freie Liste: eine Einstellung.
        if abschnitt == "tastenkuerzel" {
            aus.insert(abschnitt.clone());
            continue;
        }
        match inhalt.as_object() {
            // Eine Tabelle ohne feste Felder (die Tastenkürzel) ist eine Einstellung.
            Some(felder) if !felder.is_empty() => {
                for feld in felder.keys() {
                    aus.insert(format!("{abschnitt}.{feld}"));
                }
            }
            _ => {
                aus.insert(abschnitt.clone());
            }
        }
    }
    aus
}

#[test]
fn jede_einstellung_steht_im_katalog_oder_ist_ausdruecklich_draussen() {
    // Der Wächter: Wer eine neue Einstellung baut und den Assistenten
    // vergisst, bekommt hier einen roten Test.
    let katalog: serde_json::Value = serde_json::from_str(KATALOG).unwrap();
    let mut gedeckt: BTreeSet<String> = BTreeSet::new();
    for e in katalog["eintraege"].as_array().unwrap() {
        for d in e["deckt"].as_array().unwrap() {
            assert!(
                gedeckt.insert(d.as_str().unwrap().to_string()),
                "{d} steht in zwei Schritten"
            );
        }
    }
    let draussen: BTreeSet<String> = katalog["nicht_im_assistenten"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    let alle = alle_einstellungen();
    assert!(alle.len() > 30, "die Einstellungen wurden gefunden: {}", alle.len());
    let fehlt: Vec<_> = alle
        .iter()
        .filter(|k| !gedeckt.contains(*k) && !draussen.contains(*k))
        .collect();
    assert!(
        fehlt.is_empty(),
        "Diese Einstellungen haben keinen Schritt im Assistenten und stehen auch nicht unter „nicht_im_assistenten“: {fehlt:?}"
    );
    let unbekannt: Vec<_> = gedeckt.union(&draussen).filter(|k| !alle.contains(*k)).collect();
    assert!(
        unbekannt.is_empty(),
        "Der Katalog nennt Einstellungen, die es nicht gibt: {unbekannt:?}"
    );
}

#[test]
fn kennungen_im_katalog_sind_schlicht_und_einmalig() {
    let katalog: serde_json::Value = serde_json::from_str(KATALOG).unwrap();
    let mut gesehen = BTreeSet::new();
    for e in katalog["eintraege"].as_array().unwrap() {
        let k = e["kennung"].as_str().unwrap();
        assert!(ist_kennung(k), "{k}");
        assert!(gesehen.insert(k), "{k} gibt es zweimal");
    }
}

#[test]
fn ohne_datei_gilt_der_werkszustand_und_unbekanntes_bleibt_erhalten() {
    let (_tmp, daten) = ordner();
    assert_eq!(daten.lies_einrichtung().unwrap(), Einrichtung::default());

    std::fs::create_dir_all(&daten.wurzel).unwrap();
    std::fs::write(
        daten.wurzel.join(DATEI),
        "formatversion = 1\nkuenftig = \"bleibt\"\n[admin]\nklein = [\"daten.ordner\", \"sicherung.automatisch\"]\nneues_feld = 3\n[stand]\nkatalog = \"0.4.0\"\n",
    )
    .unwrap();
    let e = daten.lies_einrichtung().unwrap();
    assert_eq!(
        e.admin.klein.as_deref(),
        Some(&["daten.ordner".to_string(), "sicherung.automatisch".to_string()][..])
    );
    let neu = daten
        .merke_einrichtungsstand(Fortschritt {
            gesehen: vec!["daten.ordner".into()],
            ..e.stand.clone()
        })
        .unwrap();
    assert_eq!(neu.stand.gesehen, vec!["daten.ordner".to_string()]);
    assert_eq!(neu.stand.katalog.as_deref(), Some("0.4.0"));
    let text = std::fs::read_to_string(daten.wurzel.join(DATEI)).unwrap();
    assert!(text.contains("kuenftig = \"bleibt\""), "{text}");
    assert!(text.contains("neues_feld = 3"), "{text}");
    assert_eq!(neu.admin.klein, e.admin.klein, "der Fortschritt lässt die Anpassung stehen");
}

#[test]
fn anpassen_laesst_den_fortschritt_stehen() {
    let (_tmp, daten) = ordner();
    daten
        .merke_einrichtungsstand(Fortschritt {
            stufe: Some("gross".into()),
            ..Default::default()
        })
        .unwrap();
    let mut admin = Anpassung {
        gross: Some(vec!["fenster.modus".into()]),
        ..Default::default()
    };
    admin.hinweise.insert("fenster.modus".into(), "Bitte randlos.".into());
    let e = daten
        .passe_einrichtung_an(admin.clone(), Anpassung::default(), Nachtragsart::Hinweis)
        .unwrap();
    assert_eq!(e.admin, admin);
    assert_eq!(e.nachtrag, Nachtragsart::Hinweis);
    assert_eq!(e.stand.stufe.as_deref(), Some("gross"));
}

#[test]
fn bereinigt_wirft_unsinn_hinaus() {
    let mut a = Anpassung {
        klein: Some(vec![
            "daten.ordner".into(),
            "daten.ordner".into(),
            "../böse".into(),
            "".into(),
        ]),
        willkommen: Some("   ".into()),
        abschluss: Some("x".repeat(5000)),
        ..Default::default()
    };
    a.empfehlungen.insert(
        "updates.start".into(),
        Empfehlung {
            aus: false,
            wert: Some(toml::Value::Table(toml::Table::new())),
            text: Some("Gut.".into()),
        },
    );
    a.empfehlungen.insert("Böse Kennung".into(), Empfehlung::default());
    a.hinweise.insert("fenster.modus".into(), "".into());
    let s = a.bereinigt();
    assert_eq!(s.klein, Some(vec!["daten.ordner".to_string()]));
    assert_eq!(s.willkommen, None);
    assert_eq!(s.abschluss.unwrap().chars().count(), TEXT_HOECHSTENS);
    assert_eq!(s.empfehlungen.len(), 1);
    assert_eq!(s.empfehlungen["updates.start"].wert, None, "Tabellen sind kein Wert");
    assert!(s.hinweise.is_empty());

    let f = Fortschritt {
        offen: Some(Lauf {
            weg: "irgendwas".into(),
            ..Default::default()
        }),
        katalog: Some("1.0; rm".into()),
        ..Default::default()
    }
    .bereinigt();
    assert_eq!(f.offen, None);
    assert_eq!(f.katalog, None);
}

#[test]
fn spielervorgabe_nur_wenn_angepasst() {
    let (_tmp, daten) = ordner();
    assert_eq!(daten.spielervorgabe_fuer_paket(), None);
    let spieler = Anpassung {
        empfehlungen: [(
            "hinweise.dauer".to_string(),
            Empfehlung {
                aus: false,
                wert: Some(toml::Value::Integer(10)),
                text: Some("Lies in Ruhe.".into()),
            },
        )]
        .into(),
        ..Default::default()
    };
    daten
        .passe_einrichtung_an(Anpassung::default(), spieler.clone(), Nachtragsart::Automatisch)
        .unwrap();
    let bytes = daten.spielervorgabe_fuer_paket().unwrap();
    let zurueck: Anpassung = toml::from_str(std::str::from_utf8(&bytes).unwrap()).unwrap();
    assert_eq!(zurueck, spieler);
}
