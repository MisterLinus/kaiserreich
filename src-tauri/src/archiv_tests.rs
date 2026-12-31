//! Abnahme 12c von Ende zu Ende: die App der Spielleitung, ein echter
//! Dienst auf diesem PC und die Apps zweier Spieler, jeweils mit eigenem
//! Datenordner. Alle Inhalte, Konten und Passwörter sind erfunden.

use super::*;
use crate::fernkonten::{nimm_einladung_an, oeffne_einladung};
use kaiserreich_dienst::einstellungen::fingerabdruck;
use kaiserreich_dienst::{Einstellungen, server};
use kaiserreich_kern::ablage;
use kaiserreich_kern::datenordner::{Arbeitsbereich, Art};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::krypto::Kosten;
use std::io::Read;
use std::path::PathBuf;

pub(crate) const K: Kosten = Kosten::PROBE;
/// Ein einzelner PC: Nichts hält das Senden auf.
pub(crate) const FREI: Freigabe = Freigabe { fassung: &|| Ok(None), aufraeumen: true, wache: None };
/// Geheimes, das nie auf den Server darf, nicht einmal verschlüsselt lesbar.
const GEHEIM: [&str; 3] = ["schattenkrone", "nachtbild", "geheimer absatz"];

pub(crate) struct Welt {
    pub(crate) _tmp: tempfile::TempDir,
    pub(crate) dienstdaten: PathBuf,
    pub(crate) adresse: String,
    pub(crate) spielleitung: Datenordner,
    pub(crate) bereich: Arbeitsbereich,
    pub(crate) zugang: Dienstzugang,
    _ende: tokio::sync::oneshot::Sender<()>,
}

pub(crate) fn jetzt() -> u64 {
    crate::geraet::jetzt()
}

fn artikel(id: &str, titel: &str, sicht: &str, weiteres: &str, text: &str) -> String {
    format!(
        "---\nkaiserreich: 1\nid: {id}\ntitel: {titel}\ntyp: welt\nunter: Orte\n{sicht}\nstand: Altstand\n{weiteres}erstellt: \"2026-01-01T00:00:00Z\"\ngeaendert: \"2026-01-02T00:00:00Z\"\n---\n\n{text}\n"
    )
}

pub(crate) fn starte() -> Welt {
    let tmp = tempfile::tempdir().unwrap();
    let zugang = Dienstzugang::neu("https://kaiserreich.test").unwrap();
    let e = Einstellungen {
        adresse: "127.0.0.1:0".into(),
        daten: tmp.path().join("dienst/daten"),
        zustand: tmp.path().join("dienst/zustand.toml"),
        admin: fingerabdruck(&zugang.schluessel),
        briefkasten: Some(tmp.path().join("briefkasten")),
        mailprogramm: None,
        ab_version: None,
    };
    let dienstdaten = e.daten.clone();
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    let (bereit_tx, bereit_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            bereit_tx.send(l.local_addr().unwrap()).unwrap();
            server::laufe(l, e, async {
                let _ = rx.await;
            })
            .await;
        });
    });
    let adresse = format!("http://{}", bereit_rx.recv().unwrap());
    let spielleitung = Datenordner::neu(tmp.path().join("spielleitung"));
    let (anmeldung, _) = spielleitung
        .richte_schutz_ein_mit("Admin Passwort 1", K, K)
        .unwrap();
    spielleitung.schliesse_auf(&anmeldung);
    spielleitung
        .setze_verschluesselung(&anmeldung, true, &mut |_, _| {})
        .unwrap();
    let bereich = spielleitung
        .lege_arbeitsbereich_an("Testwelt", Art::Welt)
        .unwrap();
    let a = bereich.artikel_ordner().join("Welt");
    std::fs::create_dir_all(&a).unwrap();
    let schreib = |name: &str, inhalt: String| {
        ablage::schreibe_atomar(&a.join(name), inhalt.as_bytes()).unwrap();
    };
    schreib(
        "Hafen.md",
        artikel(
            "hafen0001",
            "Graf Offen im Hafen",
            "sicht: alle",
            "bild: orte/hafen.png\nabsaetze:\n  gr0002:\n    sicht: spielleiter\n",
            "<!--^gr0001-->\nDer Hafen ist offen.\n\n<!--^gr0002-->\nEin geheimer Absatz über die Schattenkrone.",
        ),
    );
    schreib(
        "Krone.md",
        artikel(
            "krone0001",
            "Schattenkrone",
            "sicht: spielleiter",
            "bild: karten/nachtbild.png\n",
            "Die Schattenkrone liegt im Nachtbild.",
        ),
    );
    let medien = bereich.medien_ordner();
    for (rel, inhalt) in [
        ("orte/hafen.png", "offenes Hafenbild"),
        ("karten/nachtbild.png", "das Nachtbild selbst"),
    ] {
        let p = medien.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        ablage::schreibe_atomar(&p, inhalt.as_bytes()).unwrap();
    }
    Welt {
        _tmp: tmp,
        dienstdaten,
        adresse,
        spielleitung,
        bereich,
        zugang,
        _ende: tx,
    }
}

pub(crate) struct Spieler {
    pub(crate) daten: Datenordner,
    pub(crate) sitzung: String,
    pub(crate) kennung: Kennung,
    /// Mit dem Kontoschlüssel, für die Cloud (Schritt 12e).
    pub(crate) anmeldung: kaiserreich_kern::konten::Spieleranmeldung,
}

impl Welt {
    pub(crate) fn fern(&self) -> Fern {
        Fern::probe(&self.adresse, kaiserreich_kern::APP_VERSION)
    }

    pub(crate) fn hochladen(&self) -> Hochgeladen {
        lade_wiki_hoch(
            &self.fern(),
            &self.spielleitung,
            &self.zugang,
            jetzt(),
            &FREI,
            &mut |_, _| {},
        )
        .unwrap()
    }

    /// Ein Konto, abgeglichen und per Einladung an „seinem PC“ angemeldet.
    pub(crate) fn spieler(&self, name: &str) -> Spieler {
        let b = self
            .spielleitung
            .lege_konto_an_mit(name, "", &[], jetzt(), K, K)
            .unwrap();
        crate::fernkonten::gleiche_ab(&self.fern(), &self.spielleitung, &self.zugang, None)
            .unwrap();
        let d = Datenordner::neu(self._tmp.path().join(format!("spieler-{name}")));
        let blick = oeffne_einladung(&self.fern(), &b.startkennwort, jetzt()).unwrap();
        let (a, brief) = nimm_einladung_an(
            &self.fern(),
            &d,
            &b.startkennwort,
            &blick,
            &format!("{name} Passwort 1"),
            K,
            jetzt(),
        )
        .unwrap();
        d.schliesse_spielerordner_auf(&a);
        Spieler {
            daten: d,
            sitzung: brief.sitzung,
            kennung: b.konto.kennung,
            anmeldung: a,
        }
    }

    pub(crate) fn hole(&self, s: &Spieler) -> (Option<Archivergebnis>, usize) {
        let mut geladen = 0;
        let e = hole_wiki(&self.fern(), &s.daten, &s.sitzung, jetzt(), &mut |f, _| {
            geladen = f
        }, &mut |_| {})
        .unwrap();
        (e, geladen)
    }

    fn aendere(&self, rel: &str, von: &str, nach: &str) {
        let p = self.bereich.artikel_ordner().join(rel);
        let t = ablage::lies_text(&p).unwrap();
        assert!(t.contains(von), "{rel}: {von}");
        ablage::schreibe_atomar(&p, t.replace(von, nach).as_bytes()).unwrap();
    }
}

/// Alle Dateien eines Ordners als ein Text, für die Klartext-Suche.
pub(crate) fn alles(ordner: &std::path::Path) -> String {
    let mut text = String::new();
    for e in std::fs::read_dir(ordner).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            text.push_str(&alles(&p));
        } else if let Ok(b) = std::fs::read(&p) {
            text.push_str(&String::from_utf8_lossy(&b));
        }
    }
    text.to_lowercase()
}

/// Macht alle Teile beim Server zwei Tage alt.
fn altere_teile(w: &Welt) {
    let vor = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 24 * 60 * 60);
    for e in std::fs::read_dir(w.dienstdaten.join("spielerarchiv/teile")).unwrap().flatten() {
        std::fs::File::options().write(true).open(e.path()).unwrap().set_modified(vor).unwrap();
    }
}

#[test]
fn ein_aufraeumen_waehrend_des_hochladens_nimmt_frische_teile_nicht() {
    let w = starte();
    // Ein Teil, den noch kein Bund nennt, wie mitten im ersten Abgleich der Geräte.
    let teil = w.dienstdaten.join("spielerarchiv/teile/0123456789abcdef0123456789abcdef");
    std::fs::create_dir_all(teil.parent().unwrap()).unwrap();
    std::fs::write(&teil, b"verschlossen").unwrap();
    // Und ein Upload, der gerade noch läuft oder mittendrin abbrach.
    let rest = teil.with_extension("empfang-1797000000");
    std::fs::write(&rest, b"halb").unwrap();
    w.hochladen();
    assert!(teil.exists(), "frisch hochgeladen bleibt er");
    assert!(rest.exists(), "ein laufender Upload bleibt");
    altere_teile(&w);
    w.hochladen();
    assert!(!teil.exists(), "nach einem Tag ohne Bund geht er");
    assert!(!rest.exists(), "der Rest eines abgebrochenen Uploads auch");
}

fn teile_auf_dem_server(w: &Welt) -> usize {
    std::fs::read_dir(w.dienstdaten.join("spielerarchiv/teile"))
        .map(|d| d.count())
        .unwrap_or(0)
}

fn hafen(s: &Spieler) -> PathBuf {
    let b = s
        .daten
        .arbeitsbereiche()
        .unwrap()
        .into_iter()
        .find_map(|e| e.ergebnis.ok())
        .expect("die Welt ist beim Spieler");
    b.artikel_ordner().join("hafen0001.md")
}

#[test]
fn ein_konto_ohne_stand_ist_auf_beiden_seiten_erkennbar() {
    let w = starte();
    let bena = w.spieler("bena");
    let konten = || fk::archivstaende(&w.fern(), &w.zugang).unwrap().into_keys().collect::<Vec<_>>();
    // Nichts geholt und auch hier nichts: Das ist nicht „schon aktuell“.
    assert!(w.hole(&bena).0.is_none() && bena.daten.archivstand().is_none());
    assert!(!konten().iter().any(|k| k == bena.kennung.als_str()));
    w.hochladen();
    assert!(konten().iter().any(|k| k == bena.kennung.als_str()));
    assert!(w.hole(&bena).0.is_some());
    assert!(w.hole(&bena).0.is_none() && bena.daten.archivstand().is_some());
}

#[test]
fn der_server_speichert_nichts_lesbares_und_jedes_bild_nur_einmal() {
    let w = starte();
    let bena = w.spieler("bena");
    let _cora = w.spieler("cora");
    let h = w.hochladen();
    assert_eq!((h.konten, h.unveraendert), (2, 0));

    let server = alles(&w.dienstdaten);
    for wort in GEHEIM
        .iter()
        .chain(&["der hafen ist offen", "offenes hafenbild", "testwelt"])
    {
        assert!(
            !server.contains(wort),
            "„{wort}“ steht lesbar auf dem Server"
        );
    }
    // Hafen-Artikel, Hafenbild, Angaben und Aufbau der Welt, dazu das
    // verschlossene Nachtbild: Für beide gleich, also je einmal da.
    let zahl = teile_auf_dem_server(&w);
    assert_eq!(zahl, h.neue_teile);
    let zugriff: serde_json::Value = serde_json::from_slice(
        &std::fs::read(w.dienstdaten.join("spielerarchiv/zugriff.json")).unwrap(),
    )
    .unwrap();
    let je_konto: Vec<usize> = zugriff["konten"]
        .as_object()
        .unwrap()
        .values()
        .map(|k| k["teile"].as_array().unwrap().len())
        .collect();
    assert_eq!(je_konto.len(), 2);
    assert!(
        je_konto.iter().all(|&n| n == zahl),
        "beide sehen dasselbe, und es liegt nur einmal da: {je_konto:?} / {zahl}"
    );

    // Erst-Download bei Bena: alles da und ohne Server lesbar.
    let (e, geladen) = w.hole(&bena);
    assert!(e.is_some());
    assert_eq!(geladen, zahl);
    let text = ablage::lies_text(&hafen(&bena)).unwrap();
    assert!(text.contains("Der Hafen ist offen") && !text.to_lowercase().contains("schattenkrone"));
    assert!(
        kaiserreich_kern::krypto::datei_ist_verschluesselt(&hafen(&bena)),
        "beim Spieler liegt alles verschlüsselt"
    );
    let bei_bena = alles(&bena.daten.wurzel);
    assert!(!GEHEIM.iter().any(|g| bei_bena.contains(g)));
    // Nichts Neues: kein zweiter Download.
    assert_eq!(w.hole(&bena).0, None);
}

#[test]
fn fremde_teile_gibt_der_server_nicht_heraus() {
    let w = starte();
    let bena = w.spieler("bena");
    let cora = w.spieler("cora");
    ablage::schreibe_atomar(
        &w.bereich.artikel_ordner().join("Welt/Brief.md"),
        artikel(
            "brief0001",
            "Brief an Bena",
            &format!("sicht:\n  spieler: [{}]", bena.kennung.als_str()),
            "",
            "Nur Bena liest dies.",
        )
        .as_bytes(),
    )
    .unwrap();
    w.hochladen();
    w.hole(&bena);
    w.hole(&cora);
    let zugriff: serde_json::Value = serde_json::from_slice(
        &std::fs::read(w.dienstdaten.join("spielerarchiv/zugriff.json")).unwrap(),
    )
    .unwrap();
    let liste = |k: &Kennung| -> Vec<String> {
        zugriff["konten"][k.als_str()]["teile"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t.as_str().unwrap().to_string())
            .collect()
    };
    let nur_bena: Vec<String> = liste(&bena.kennung)
        .into_iter()
        .filter(|t| !liste(&cora.kennung).contains(t))
        .collect();
    assert_eq!(nur_bena.len(), 1, "der Brief");
    // Cora fragt mit ihrer Sitzung nach Benas Teil: Es gibt ihn für sie nicht.
    assert_eq!(
        fk::hole_teil(&w.fern(), &cora.sitzung, &nur_bena[0]).unwrap(),
        None
    );
    assert!(
        fk::hole_teil(&w.fern(), &bena.sitzung, &nur_bena[0])
            .unwrap()
            .is_some()
    );
    // Ohne Sitzung gibt es gar nichts.
    assert!(matches!(
        fk::hole_teil(&w.fern(), "falsch", &nur_bena[0]),
        Err(Fehler::Abgemeldet)
    ));
    let bei_cora = alles(&cora.daten.wurzel);
    assert!(!bei_cora.contains("nur bena liest"));
}

#[test]
fn nur_geaendertes_kommt_und_entzogenes_verschwindet() {
    let w = starte();
    let bena = w.spieler("bena");
    w.hochladen();
    w.hole(&bena);

    // Eine Änderung: genau ein Teil kommt.
    w.aendere(
        "Welt/Hafen.md",
        "Der Hafen ist offen.",
        "Der Hafen ist voll.",
    );
    let h = w.hochladen();
    assert_eq!((h.konten, h.neue_teile), (1, 1));
    let (e, geladen) = w.hole(&bena);
    assert_eq!(geladen, 1, "nur der geänderte Teil");
    assert_eq!(e.unwrap().geaendert, 1);
    assert!(ablage::lies_text(&hafen(&bena)).unwrap().contains("voll"));

    // Ohne Änderung: nichts geht hoch.
    let h = w.hochladen();
    assert_eq!((h.konten, h.unveraendert, h.neue_teile), (0, 1, 0));

    // Die Krone wird frei: Das Nachtbild lag schon verschlossen da.
    w.aendere("Welt/Krone.md", "sicht: spielleiter", "sicht: alle");
    w.hochladen();
    let (_, geladen) = w.hole(&bena);
    // Seit 0.6.24 nennt auch die Spieledatei jeden Artikel, den alle sehen.
    assert_eq!(geladen, 2, "der Artikel und die Spieledatei, nicht das Bild");

    // Entzug: Der Hafen wird geheim.
    let alter_teil = {
        let z: serde_json::Value = serde_json::from_slice(
            &std::fs::read(w.dienstdaten.join("spielerarchiv/zugriff.json")).unwrap(),
        )
        .unwrap();
        z["konten"][bena.kennung.als_str()]["teile"].clone()
    };
    w.aendere("Welt/Hafen.md", "sicht: alle", "sicht: spielleiter");
    // Frische Teile bleiben einen Tag, weil ein laufendes Hochladen sie erst
    // am Ende nennt. Hier sind sie schon zwei Tage alt.
    altere_teile(&w);
    let h = w.hochladen();
    assert!(h.entfernte_teile >= 1, "Teile, die niemand braucht, gehen");
    let (e, _) = w.hole(&bena);
    assert!(e.unwrap().entfernt >= 1);
    assert!(!hafen(&bena).exists(), "der entzogene Artikel ist weg");
    // Eine neue Fassung kann er nicht laden: Sie steht in keinem seiner Bünde.
    w.aendere("Welt/Hafen.md", "Der Hafen ist voll.", "Der Hafen brennt.");
    w.hochladen();
    for t in alter_teil.as_array().unwrap() {
        let id = t.as_str().unwrap();
        if let Some(b) = fk::hole_teil(&w.fern(), &bena.sitzung, id).unwrap() {
            assert!(!String::from_utf8_lossy(&b).contains("brennt"));
        }
    }
    let bei_bena = alles(&bena.daten.wurzel);
    assert!(!bei_bena.contains("brennt"));
}

#[test]
fn die_rueck_sicherung_holt_teile_nur_einmal() {
    let w = starte();
    let _bena = w.spieler("bena");
    w.hochladen();
    let basis = w._tmp.path().join("Sicherungen");
    let erste = sichere_teile(&w.fern(), &w.spielleitung, &w.zugang, &basis).unwrap();
    assert_eq!(erste.len(), teile_auf_dem_server(&w));
    assert!(
        w.spielleitung
            .fehlende_sicherungsteile(&basis, &erste)
            .is_empty()
    );
    w.aendere(
        "Welt/Hafen.md",
        "Der Hafen ist offen.",
        "Der Hafen ist leer.",
    );
    w.hochladen();
    let alle = fk::alle_teile(&w.fern(), &w.zugang).unwrap();
    let neu = w.spielleitung.fehlende_sicherungsteile(&basis, &alle);
    assert_eq!(neu.len(), 1, "nur der neue Teil fehlt hier");
    // Das kleine Archiv des Dienstes enthält keine Teile.
    let mut klein = Vec::new();
    ureq::get(format!("{}/admin/sicherung/klein", w.adresse))
        .header("Authorization", format!("Bearer {}", w.zugang.schluessel))
        .call()
        .unwrap()
        .body_mut()
        .as_reader()
        .read_to_end(&mut klein)
        .unwrap();
    let klein = String::from_utf8_lossy(&klein);
    assert!(klein.contains("spielerarchiv/zugriff.json"));
    assert!(!klein.contains("spielerarchiv/teile/"));
}

/// Speichert wie der Editor: Zeiten im Kopf ändern sich mit.
fn speichere_wie_editor(w: &Welt, von: &str, nach: &str) {
    let p = w.bereich.artikel_ordner().join("Welt/Hafen.md");
    let mut a = kaiserreich_kern::artikel::Artikel::lies_datei(&p).unwrap();
    for x in &mut a.absaetze {
        x.text = x.text.replace(von, nach);
    }
    a.speichere_datei(&p).unwrap();
}

/// Wie lange eine Änderung in einer großen Welt braucht (0.6.10):
/// `cargo test --release -p kaiserreich --lib -- --ignored grosse_welt --nocapture`
#[test]
#[ignore]
fn grosse_welt_messen() {
    let w = starte();
    let spieler: Vec<_> = ["bena", "caro", "dora", "emil", "fee"].iter().map(|n| w.spieler(n)).collect();
    let ordner = w.bereich.artikel_ordner().join("Welt");
    for n in 0..1500 {
        let text = format!("Ort {n} liegt am Fluss.\n\n").repeat(100);
        std::fs::write(ordner.join(format!("Ort {n}.md")), artikel(&format!("ort{n:010}"), &format!("Ort {n}"), "sicht: alle", "", &text)).unwrap();
    }
    let zeit = |was: &str, tu: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        tu();
        println!("{was}: {} ms", t.elapsed().as_millis());
    };
    zeit("erstes Hochladen", &mut || drop(w.hochladen()));
    zeit("erstes Holen", &mut || drop(w.hole(&spieler[0])));
    for n in 0..3 {
        speichere_wie_editor(&w, if n == 0 { "offen." } else { "offen, " }, &format!("offen, {n}"));
        zeit("eine Änderung hochladen", &mut || drop(w.hochladen()));
        zeit("eine Änderung holen", &mut || drop(w.hole(&spieler[0])));
    }
}

#[test]
fn live_geheimes_bleibt_still_sichtbares_kommt_mit_genau_einem_hinweis() {
    // Abnahme 12d, von Ende zu Ende über den echten Dienst.
    let w = starte();
    let bena = w.spieler("bena");
    w.hochladen();
    let (erst, _) = w.hole(&bena);
    assert!(erst.unwrap().erster, "der erste Abgleich zeigt keinen Hinweis");

    // Nur der geheime Absatz ändert sich: kein neuer Stand, nichts zu holen.
    speichere_wie_editor(&w, "über die Schattenkrone", "über die Schattenkrone und ihren Erben");
    let h = w.hochladen();
    assert_eq!((h.konten, h.neue_teile), (0, 0), "für Bena ist nichts neu");
    assert_eq!(w.hole(&bena).0, None);

    // Fünf sichtbare Änderungen in kurzer Folge, einmal gesendet: ein Hinweis.
    for n in 1..=5 {
        speichere_wie_editor(
            &w,
            &format!("offen{}", if n == 1 { "." } else { "" }),
            &format!("offen {n}"),
        );
    }
    let h = w.hochladen();
    assert_eq!(h.konten, 1);
    let e = w.hole(&bena).0.unwrap();
    assert!(!e.erster);
    assert_eq!(e.neuigkeiten.len(), 1, "{:?}", e.neuigkeiten);
    assert_eq!(e.neuigkeiten[0].titel, "Graf Offen im Hafen");
    assert!(ablage::lies_text(&hafen(&bena)).unwrap().contains("offen 5"));

    // Eine kleine Änderung kommt an, ohne Hinweis.
    w.spielleitung.merke_leise("hafen0001", true, jetzt()).unwrap();
    speichere_wie_editor(&w, "offen 5", "offen, 5");
    w.hochladen();
    let e = w.hole(&bena).0.unwrap();
    assert_eq!((e.geaendert, e.neuigkeiten.len()), (1, 0));
    assert!(w.spielleitung.offene_aenderungen(&w.spielleitung.plane_spielerarchiv(jetzt(), &Default::default()).unwrap()) == Some(0));
}

#[test]
fn die_raetsel_reisen_mit_und_verschwinden_beim_ausschalten() {
    use kaiserreich_kern::raetsel::{Raetselart, heute};
    let w = starte();
    let kategorie = |k: &str, n: &str, u: &str| format!("[[kategorie]]\nkennung = \"{k}\"\nname = \"{n}\"\nunter = [\"{u}\"]\n\n");
    let aufbau = format!("formatversion = 1\n\n{}{}", kategorie("lebewesen", "Lebewesen", "NPC"), kategorie("welt", "Welt", "Orte"));
    w.bereich.speichere_aufbau(&kaiserreich_kern::aufbau::Aufbau::aus_toml(&aufbau).unwrap()).unwrap();
    let a = w.bereich.artikel_ordner().join("Lebewesen");
    std::fs::create_dir_all(&a).unwrap();
    let wort = "Wort ".repeat(60);
    let schreibe = |i: usize, sicht: &str| {
        let links: String = (0..6).filter(|j| *j != i).map(|j| format!("[Figur {j}](artikel:figur{j:04}) ")).collect();
        let text = artikel(&format!("figur{i:04}"), &format!("Figur Nummer {i}"), &format!("sicht: {sicht}"), "", &format!("<!--^fg{i:04}-->\n{wort}{links}")).replace("typ: welt\nunter: Orte", "typ: lebewesen\nunter: NPC");
        ablage::schreibe_atomar(&a.join(format!("f{i}.md")), text.as_bytes()).unwrap();
    };
    (0..5).for_each(|i| schreibe(i, "alle"));
    schreibe(5, "spielleiter");
    let bena = w.spieler("bena");
    let welt = || bena.daten.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap();
    w.hochladen();
    w.hole(&bena);

    let tag = heute(kaiserreich_kern::nutzung::jetzt());
    let f = welt().raetselfassung().expect("die Rätsel sind da");
    let ratbar = &f.artikel[&Raetselart::Charakter];
    assert_eq!(ratbar.keys().collect::<Vec<_>>(), ["figur0000", "figur0001", "figur0002", "figur0003", "figur0004"], "nichts Geheimes");
    assert_eq!(ratbar["figur0000"].verlinkungen, 4, "der Verweis auf den geheimen zählt nicht");
    assert_eq!(w.spielleitung.bereitgelegte_raetsel(&w.bereich).unwrap(), f, "alle spielen dasselbe");
    let bei_bena = alles(&bena.daten.wurzel);
    assert!(!bei_bena.contains("figur nummer 5"));

    // Ohne Änderung geht nichts noch einmal hoch.
    let h = w.hochladen();
    assert_eq!((h.konten, h.unveraendert, h.neue_teile), (0, 1, 0));

    // Wird eine Lösung geheim, kennt die nächste Fassung sie nirgends mehr.
    let morgen = kaiserreich_kern::raetsel::tag_plus(&tag, 1);
    let k = f.tage[&morgen][&Raetselart::Charakter].kennung.clone();
    let n: usize = k["figur".len()..].parse().unwrap();
    schreibe(n, "spielleiter");
    w.hochladen();
    w.hole(&bena);
    let f = welt().raetselfassung().unwrap();
    assert!(!f.artikel[&Raetselart::Charakter].contains_key(&k));
    assert!(f.tage.values().flat_map(|t| t.values()).all(|l| l.kennung != k));

    // Ausgeschaltet verschwindet das Spiel überall.
    let mut angaben = w.bereich.angaben.clone();
    angaben.einstellungen.wiki.raetsel = false;
    w.spielleitung.aendere_arbeitsbereich(angaben.id.als_str(), &angaben.name, angaben.art, angaben.einstellungen).unwrap();
    w.hochladen();
    w.hole(&bena);
    assert!(welt().raetselfassung().is_none());
    assert!(!welt().angaben.einstellungen.wiki.raetsel);
}

/// 0.4.7: Hintergründe und Musik kommen erst mit dem Abgleich. Danach muss
/// das Hauptmenü neu geladen werden, sonst zeigt es sie erst nach einem
/// Neustart. Der Abgleich braucht ein echtes Fenster, darum prüft das hier
/// nur, dass die Meldung im Ablauf steht.
#[test]
fn nach_dem_abgleich_laedt_das_hauptmenue_neu() {
    let quelle = include_str!("archivbefehle.rs");
    let ablauf = quelle.split("fn gleiche_wiki_ab(").nth(1).unwrap().split("pub(crate) fn").next().unwrap();
    assert!(ablauf.contains("melde_menue(app, &daten)"));
}
