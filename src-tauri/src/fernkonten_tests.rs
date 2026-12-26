//! Abnahme 12b von Ende zu Ende: die App der Spielleitung, ein echter
//! Dienst auf diesem PC und die App eines Spielers, jeweils mit eigenem
//! Datenordner. Alles mit erfundenen Konten und Passwörtern.

use super::*;
use kaiserreich_dienst::einstellungen::fingerabdruck;
use kaiserreich_dienst::{Einstellungen, server};
use std::path::{Path, PathBuf};

const K: Kosten = Kosten::PROBE;

struct Welt {
    _tmp: tempfile::TempDir,
    dienstdaten: PathBuf,
    briefkasten: PathBuf,
    adresse: String,
    spielleitung: Datenordner,
    zugang: Dienstzugang,
    _ende: tokio::sync::oneshot::Sender<()>,
}

fn jetzt() -> u64 {
    crate::geraet::jetzt()
}

fn starte() -> Welt {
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
    let (dienstdaten, briefkasten) = (e.daten.clone(), e.briefkasten.clone().unwrap());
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
    Welt {
        _tmp: tmp,
        dienstdaten,
        briefkasten,
        adresse,
        spielleitung,
        zugang,
        _ende: tx,
    }
}

impl Welt {
    fn fern(&self) -> Fern {
        Fern::probe(&self.adresse, kaiserreich_kern::APP_VERSION)
    }
    fn gleiche_ab(&self) -> Serverkonten {
        gleiche_ab(&self.fern(), &self.spielleitung, &self.zugang, None).unwrap()
    }
    fn konto(&self, name: &str, jetzt: u64) -> (Kennung, String) {
        let b = self
            .spielleitung
            .lege_konto_an_mit(name, "", &[], jetzt, K, K)
            .unwrap();
        (b.konto.kennung, b.startkennwort)
    }
    fn spieler(&self, name: &str) -> Datenordner {
        Datenordner::neu(self._tmp.path().join(format!("spieler-{name}")))
    }
    fn status(&self, kennung: &Kennung) -> Kontostand {
        serverkonten(&self.fern(), &self.zugang)
            .unwrap()
            .konten
            .into_iter()
            .find(|k| k.kennung == kennung.to_string())
            .unwrap()
    }
    /// Tritt mit der Einladung bei und liefert die Sitzung.
    fn tritt_bei(&self, name: &str, code: &str, passwort: &str) -> (Datenordner, String) {
        let d = self.spieler(name);
        let blick = oeffne_einladung(&self.fern(), code, jetzt()).unwrap();
        let (a, brief) =
            nimm_einladung_an(&self.fern(), &d, code, &blick, passwort, K, jetzt()).unwrap();
        assert_eq!(a.name, name);
        (d, brief.sitzung)
    }
}

/// Alle Dateien eines Ordners als Text, für die Klartext-Suche.
fn alles(ordner: &Path) -> String {
    let mut text = String::new();
    if let Ok(eintraege) = std::fs::read_dir(ordner) {
        for e in eintraege.flatten() {
            let p = e.path();
            if p.is_dir() {
                text.push_str(&alles(&p));
            } else if let Ok(b) = std::fs::read(&p) {
                text.push_str(&String::from_utf8_lossy(&b));
            }
        }
    }
    text
}

fn totp_zu(geheimnis: &[u8], schritt: u64) -> String {
    format!(
        "{:06}",
        kaiserreich_dienst::konten::totp(geheimnis, schritt)
    )
}

#[test]
fn einladung_gilt_genau_einmal_und_nur_sieben_tage() {
    let w = starte();
    let (bena, code) = w.konto("bena", jetzt());
    let (_, alt) = w.konto("cora", jetzt() - 8 * 86_400);
    w.gleiche_ab();
    assert_eq!(w.status(&bena).status, "wartet");
    // Ein falscher Code öffnet nichts.
    assert!(matches!(
        oeffne_einladung(&w.fern(), "AAAA-BBBB-CCCC-DDDD", jetzt()),
        Err(Fehler::SpielerOderPasswort)
    ));
    let (d, sitzung) = w.tritt_bei("bena", &code, "Mein Passwort 1");
    assert_eq!(w.status(&bena).status, "aktiv");
    assert!(
        matches!(
            oeffne_einladung(&w.fern(), &code, jetzt()),
            Err(Fehler::CodeBenutzt)
        ),
        "nur einmal"
    );
    // Auch der ganze Link geht, und ein abgelaufener gilt nicht.
    let link = format!("https://kaiserreich.test/einladung#{alt}");
    let (_, c) = fernkonto::lies_einladung(&link);
    assert!(
        matches!(
            oeffne_einladung(&w.fern(), &c, jetzt()),
            Err(Fehler::CodeAbgelaufen)
        ),
        "nach 7 Tagen"
    );
    // Der Spieler meldet sich mit seinem Passwort an, auch auf einem zweiten Gerät.
    assert!(frage_nach(&w.fern(), &d, &sitzung).is_ok());
    let zweites = w.spieler("bena-2");
    let (a, _) = melde_an(
        &w.fern(),
        &zweites,
        "bena",
        "Mein Passwort 1",
        None,
        K,
        jetzt(),
    )
    .unwrap();
    assert_eq!(a.name, "bena");
    assert!(matches!(
        melde_an(
            &w.fern(),
            &zweites,
            "bena",
            "falsch falsch",
            None,
            K,
            jetzt()
        ),
        Err(Fehler::SpielerOderPasswort)
    ));
    assert_eq!(zweites.spielerzugang().unwrap().name, "bena");
}

#[test]
fn mit_zweitem_faktor_geht_es_nicht_ohne_ihn() {
    let w = starte();
    let (_, code) = w.konto("bena", jetzt());
    w.gleiche_ab();
    let (d, sitzung) = w.tritt_bei("bena", &code, "Mein Passwort 1");
    let anmeldung = d
        .melde_spieler_an("bena", "Mein Passwort 1", None, None, jetzt())
        .unwrap();
    let (geheimnis, _) = d.beginne_spieler_zweifaktor(&anmeldung.konto).unwrap();
    let schritt = jetzt() / 30;
    let codes = richte_zweifaktor_ein(
        &w.fern(),
        &d,
        &sitzung,
        &anmeldung,
        &geheimnis,
        &totp_zu(&geheimnis, schritt),
        jetzt(),
    )
    .unwrap();
    let neu = w.spieler("neu");
    assert!(matches!(
        melde_an(&w.fern(), &neu, "bena", "Mein Passwort 1", None, K, jetzt()),
        Err(Fehler::CodeNoetig)
    ));
    assert!(matches!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Mein Passwort 1",
            Some("000000"),
            K,
            jetzt()
        ),
        Err(Fehler::FalscherCode | Fehler::SpielerOderPasswort)
    ));
    // Mit dem Code des nächsten Schritts geht es, und derselbe gilt kein zweites Mal.
    let naechster = totp_zu(&geheimnis, schritt + 1);
    assert!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Mein Passwort 1",
            Some(&naechster),
            K,
            jetzt()
        )
        .is_ok()
    );
    assert!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Mein Passwort 1",
            Some(&naechster),
            K,
            jetzt()
        )
        .is_err(),
        "kein Code gilt zweimal"
    );
    // Ein Rückhol-Code geht statt der App, aber nur einmal.
    assert!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Mein Passwort 1",
            Some(&codes[0]),
            K,
            jetzt()
        )
        .is_ok()
    );
    assert!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Mein Passwort 1",
            Some(&codes[0]),
            K,
            jetzt()
        )
        .is_err()
    );
}

#[test]
fn passwort_vergessen_mit_rueckhol_code_braucht_auch_den_zweiten_faktor() {
    let w = starte();
    let (_, code) = w.konto("bena", jetzt());
    w.gleiche_ab();
    let (d, sitzung) = w.tritt_bei("bena", &code, "Mein Passwort 1");
    let anmeldung = d
        .melde_spieler_an("bena", "Mein Passwort 1", None, None, jetzt())
        .unwrap();
    let (geheimnis, _) = d.beginne_spieler_zweifaktor(&anmeldung.konto).unwrap();
    let schritt = jetzt() / 30;
    let codes = richte_zweifaktor_ein(
        &w.fern(),
        &d,
        &sitzung,
        &anmeldung,
        &geheimnis,
        &totp_zu(&geheimnis, schritt),
        jetzt(),
    )
    .unwrap();
    let neu = w.spieler("neu");
    assert!(matches!(
        hole_zurueck(
            &w.fern(),
            &neu,
            "bena",
            &codes[1],
            None,
            "Neues Passwort 2",
            K,
            jetzt()
        ),
        Err(Fehler::CodeNoetig)
    ));
    let (a, _) = hole_zurueck(
        &w.fern(),
        &neu,
        "bena",
        &codes[1],
        Some(&totp_zu(&geheimnis, schritt + 1)),
        "Neues Passwort 2",
        K,
        jetzt(),
    )
    .unwrap();
    assert_eq!(a.name, "bena");
    assert!(
        matches!(frage_nach(&w.fern(), &d, &sitzung), Err(Fehler::Abgemeldet)),
        "andere Geräte sind abgemeldet"
    );
    assert!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Mein Passwort 1",
            Some(&codes[2]),
            K,
            jetzt()
        )
        .is_err(),
        "altes Passwort gilt nicht mehr"
    );
    assert!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Neues Passwort 2",
            Some(&codes[1]),
            K,
            jetzt()
        )
        .is_err(),
        "der Rückhol-Code ist verbraucht"
    );
    assert!(
        melde_an(
            &w.fern(),
            &neu,
            "bena",
            "Neues Passwort 2",
            Some(&codes[2]),
            K,
            jetzt()
        )
        .is_ok()
    );
}

#[test]
fn eine_sperre_wirkt_sofort_auch_in_der_laufenden_sitzung() {
    let w = starte();
    let (bena, code) = w.konto("bena", jetzt());
    w.gleiche_ab();
    let (d, sitzung) = w.tritt_bei("bena", &code, "Mein Passwort 1");
    w.spielleitung.sperre_konto(&bena, true).unwrap();
    w.gleiche_ab();
    assert!(matches!(
        frage_nach(&w.fern(), &d, &sitzung),
        Err(Fehler::KontoGesperrt)
    ));
    assert!(matches!(
        melde_an(
            &w.fern(),
            &w.spieler("x"),
            "bena",
            "Mein Passwort 1",
            None,
            K,
            jetzt()
        ),
        Err(Fehler::KontoGesperrt)
    ));
    w.spielleitung.sperre_konto(&bena, false).unwrap();
    w.gleiche_ab();
    assert!(
        frage_nach(&w.fern(), &d, &sitzung).is_ok(),
        "entsperrt geht es weiter"
    );
    // Ein Zwangs-Reset meldet jedes Gerät ab.
    w.spielleitung.setze_konto_zurueck(&bena, jetzt()).unwrap();
    w.gleiche_ab();
    assert!(matches!(
        frage_nach(&w.fern(), &d, &sitzung),
        Err(Fehler::Abgemeldet)
    ));
}

#[test]
fn ueberall_abmelden_trifft_alle_anderen_geraete() {
    let w = starte();
    let (bena, code) = w.konto("bena", jetzt());
    w.gleiche_ab();
    let (d1, s1) = w.tritt_bei("bena", &code, "Mein Passwort 1");
    let d2 = w.spieler("zwei");
    let (_, b2) = melde_an(&w.fern(), &d2, "bena", "Mein Passwort 1", None, K, jetzt()).unwrap();
    let d3 = w.spieler("drei");
    let (_, b3) = melde_an(&w.fern(), &d3, "bena", "Mein Passwort 1", None, K, jetzt()).unwrap();
    assert_eq!(geraete(&w.fern(), &s1).unwrap().len(), 3);
    assert!(
        geraete(&w.fern(), &s1)
            .unwrap()
            .iter()
            .all(|g| g.name.starts_with("Windows-PC ("))
    );
    // Ein Gerät umbenennen und eines gezielt abmelden.
    let liste = geraete(&w.fern(), &s1).unwrap();
    let eigenes = liste.iter().find(|g| g.dieses).unwrap().kennung.clone();
    assert!(
        benenne_geraet(&w.fern(), &s1, &eigenes, "Laptop")
            .unwrap()
            .iter()
            .any(|g| g.name == "Laptop")
    );
    let fremd = geraete(&w.fern(), &b3.sitzung)
        .unwrap()
        .into_iter()
        .find(|g| g.dieses)
        .unwrap()
        .kennung;
    melde_geraete_ab(&w.fern(), &s1, Some(&fremd)).unwrap();
    assert!(matches!(
        frage_nach(&w.fern(), &d3, &b3.sitzung),
        Err(Fehler::Abgemeldet)
    ));
    assert!(frage_nach(&w.fern(), &d2, &b2.sitzung).is_ok());
    // Überall abmelden.
    let rest = melde_geraete_ab(&w.fern(), &s1, None).unwrap();
    assert_eq!(rest.len(), 1);
    assert!(matches!(
        frage_nach(&w.fern(), &d2, &b2.sitzung),
        Err(Fehler::Abgemeldet)
    ));
    assert!(
        frage_nach(&w.fern(), &d1, &s1).is_ok(),
        "das eigene Gerät bleibt"
    );
    // Die Spielleitung sieht die Geräte.
    assert_eq!(w.status(&bena).geraete.len(), 1);
    melde_ab(&w.fern(), &s1).unwrap();
    assert!(matches!(
        frage_nach(&w.fern(), &d1, &s1),
        Err(Fehler::Abgemeldet)
    ));
}

#[test]
fn mit_alter_app_kommt_niemand_hinein() {
    let w = starte();
    let (_, code) = w.konto("bena", jetzt());
    gleiche_ab(&w.fern(), &w.spielleitung, &w.zugang, Some("9.0.0".into())).unwrap();
    let alt = Fern::probe(&w.adresse, "8.9.9");
    assert!(
        matches!(oeffne_einladung(&alt, &code, jetzt()), Err(Fehler::UpdateNoetig { version }) if version == "9.0.0")
    );
    let neu = Fern::probe(&w.adresse, "9.0.0");
    let d = w.spieler("bena");
    let blick = oeffne_einladung(&neu, &code, jetzt()).unwrap();
    let (_, brief) =
        nimm_einladung_an(&neu, &d, &code, &blick, "Mein Passwort 1", K, jetzt()).unwrap();
    assert!(
        matches!(
            frage_nach(&alt, &d, &brief.sitzung),
            Err(Fehler::UpdateNoetig { .. })
        ),
        "auch in der laufenden Sitzung"
    );
    assert!(matches!(
        melde_an(&alt, &d, "bena", "Mein Passwort 1", None, K, jetzt()),
        Err(Fehler::UpdateNoetig { .. })
    ));
    // Ausgesetzt dürfen auch alte Apps wieder.
    let mut aus = w.zugang.clone();
    aus.pflicht_aus = true;
    gleiche_ab(&w.fern(), &w.spielleitung, &aus, Some("9.0.0".into())).unwrap();
    assert!(melde_an(&alt, &d, "bena", "Mein Passwort 1", None, K, jetzt()).is_ok());
    assert_eq!(
        serverkonten(&w.fern(), &w.zugang).unwrap().mindestversion,
        None
    );
}

/// Liest den Code aus der letzten Mail im Briefkasten.
fn code_aus_mail(kasten: &Path) -> (String, String) {
    let mut dateien: Vec<_> = std::fs::read_dir(kasten)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    dateien.sort();
    let text = std::fs::read_to_string(dateien.last().unwrap()).unwrap();
    let code = text
        .lines()
        .find_map(|z| z.strip_prefix("Dein Code: "))
        .unwrap()
        .to_string();
    (text, code)
}

#[test]
fn passwort_vergessen_per_mail_und_der_code_gilt_nur_einmal() {
    let w = starte();
    let (_, code) = w.konto("dora", jetzt());
    w.gleiche_ab();
    assert!(
        w.status(&Kennung::parse(&w.spielleitung.kontenabgleich().unwrap()[0].kennung).unwrap())
            .resetfach
    );
    let (d, sitzung) = w.tritt_bei("dora", &code, "Mein Passwort 1");
    // Ohne Adresse kommt keine Mail, und die Antwort verrät das nicht.
    fordere_reset_an(&w.fern(), "dora").unwrap();
    fordere_reset_an(&w.fern(), "gibt-es-nicht").unwrap();
    assert!(!w.briefkasten.exists() || std::fs::read_dir(&w.briefkasten).unwrap().count() == 0);
    assert_eq!(
        setze_email(&w.fern(), &sitzung, "dora@example.org")
            .unwrap()
            .email
            .as_deref(),
        Some("dora@example.org")
    );
    fordere_reset_an(&w.fern(), "Dora").unwrap();
    let (mail, mailcode) = code_aus_mail(&w.briefkasten);
    assert!(mail.starts_with("An: dora@example.org"));
    // Gleich noch einmal angefordert: keine zweite Mail binnen zehn Minuten.
    fordere_reset_an(&w.fern(), "dora").unwrap();
    assert_eq!(std::fs::read_dir(&w.briefkasten).unwrap().count(), 1);
    let neu = w.spieler("neu");
    assert!(
        setze_zurueck(
            &w.fern(),
            &neu,
            "dora",
            "AAAA-BBBB-CCCC-DDDD",
            None,
            "Neues Passwort 2",
            K,
            jetzt()
        )
        .is_err()
    );
    let (a, _) = setze_zurueck(
        &w.fern(),
        &neu,
        "dora",
        &mailcode,
        None,
        "Neues Passwort 2",
        K,
        jetzt(),
    )
    .unwrap();
    assert_eq!(a.name, "dora");
    assert!(
        setze_zurueck(
            &w.fern(),
            &neu,
            "dora",
            &mailcode,
            None,
            "Drittes Passwort 3",
            K,
            jetzt()
        )
        .is_err(),
        "nur einmal"
    );
    // Der Schlüssel ist derselbe wie vorher, und alle Geräte sind abgemeldet.
    let vorher = d
        .melde_spieler_an("dora", "Mein Passwort 1", None, None, jetzt())
        .unwrap();
    assert!(vorher.schluessel.ist_gleich(&a.schluessel));
    assert!(matches!(
        frage_nach(&w.fern(), &d, &sitzung),
        Err(Fehler::Abgemeldet)
    ));
    assert!(matches!(
        melde_an(
            &w.fern(),
            &w.spieler("x"),
            "dora",
            "Mein Passwort 1",
            None,
            K,
            jetzt()
        ),
        Err(Fehler::SpielerOderPasswort)
    ));
    let (_, brief) = melde_an(
        &w.fern(),
        &w.spieler("y"),
        "dora",
        "Neues Passwort 2",
        None,
        K,
        jetzt(),
    )
    .unwrap();
    // Passwort ändern geht hier und auf dem Server zugleich.
    let y = w.spieler("y");
    let ich = y
        .melde_spieler_an("dora", "Neues Passwort 2", None, None, jetzt())
        .unwrap();
    aendere_passwort(
        &w.fern(),
        &y,
        &brief.sitzung,
        &ich.konto,
        "dora",
        "Neues Passwort 2",
        "Viertes Passwort 4",
        K,
    )
    .unwrap();
    assert!(
        melde_an(
            &w.fern(),
            &w.spieler("z"),
            "dora",
            "Viertes Passwort 4",
            None,
            K,
            jetzt()
        )
        .is_ok()
    );
    assert!(
        aendere_passwort(
            &w.fern(),
            &y,
            &brief.sitzung,
            &ich.konto,
            "dora",
            "falsch falsch",
            "Fünftes Passwort",
            K
        )
        .is_err()
    );
    assert!(
        y.melde_spieler_an("dora", "Viertes Passwort 4", None, None, jetzt())
            .is_ok(),
        "ein Fehlschlag ändert nichts"
    );
}

#[test]
fn nach_fuenf_fehlversuchen_wird_gebremst_und_der_server_kennt_keine_geheimnisse() {
    let w = starte();
    let (_, code) = w.konto("bena", jetzt());
    let (_, code_cora) = w.konto("cora", jetzt());
    w.gleiche_ab();
    let (d, sitzung) = w.tritt_bei("bena", &code, "Geheimes Passwort 7");
    let anmeldung = d
        .melde_spieler_an("bena", "Geheimes Passwort 7", None, None, jetzt())
        .unwrap();
    let (geheimnis, _) = d.beginne_spieler_zweifaktor(&anmeldung.konto).unwrap();
    let codes = richte_zweifaktor_ein(
        &w.fern(),
        &d,
        &sitzung,
        &anmeldung,
        &geheimnis,
        &totp_zu(&geheimnis, jetzt() / 30),
        jetzt(),
    )
    .unwrap();
    setze_email(&w.fern(), &sitzung, "bena@example.org").unwrap();
    fordere_reset_an(&w.fern(), "bena").unwrap();
    let (_, mailcode) = code_aus_mail(&w.briefkasten);

    // Klartext-Suche über den ganzen Speicher des Dienstes.
    let speicher = alles(w.dienstdaten.parent().unwrap());
    assert!(
        speicher.contains("bena"),
        "die Suche findet überhaupt etwas"
    );
    let mut geheim = vec![
        "Geheimes Passwort 7".to_string(),
        code.clone(),
        code.replace('-', ""),
        code_cora.clone(),
        code_cora.replace('-', ""),
        mailcode.clone(),
        mailcode.replace('-', ""),
    ];
    for c in &codes {
        geheim.push(c.clone());
        geheim.push(c.replace('-', ""));
    }
    for g in &geheim {
        assert!(
            !speicher.contains(g.as_str()),
            "{g} steht im Speicher des Dienstes"
        );
    }

    // Fünf Fehlversuche sind frei, dann wartet die Anmeldung, auch mit dem
    // richtigen Passwort.
    let x = w.spieler("x");
    for _ in 0..5 {
        assert!(matches!(
            melde_an(&w.fern(), &x, "cora", "falsch falsch", None, K, jetzt()),
            Err(Fehler::SpielerOderPasswort)
        ));
    }
    match melde_an(&w.fern(), &x, "cora", "falsch falsch", None, K, jetzt()) {
        Err(Fehler::ZuVieleVersuche { sekunden }) => assert!(sekunden >= 25),
        andere => panic!("erwartet Bremse, kam {andere:?}"),
    }
    assert!(
        matches!(
            oeffne_einladung(&w.fern(), &code_cora, jetzt()),
            Err(Fehler::ZuVieleVersuche { .. })
        ),
        "auch je Anschluss"
    );
}

#[test]
fn der_name_des_geraets_verraet_nur_das_datum() {
    assert_eq!(geraetename(1_797_754_018), "Windows-PC (20.12.2026)");
    assert_eq!(geraetename(0), "Windows-PC (01.01.1970)");
}

/// Fragt den Dienst direkt, ohne die zweite Prüfung der App. So zeigt sich,
/// dass der Server selbst den Riegel vorschiebt.
fn direkt_anmelden(
    w: &Welt,
    name: &str,
    passwort: &str,
    code: Option<&str>,
    rueckhol: Option<&str>,
) -> Result<Value, Fehler> {
    let f = w.fern();
    let pw = pruefwert(passwort, &salz(&f, name)?, K)?;
    f.spieler("/spieler/anmelden", json!({ "name": name, "pruefwert": pw, "code": code, "rueckhol": rueckhol, "geraet": "Probe" }))
}

#[test]
fn der_server_selbst_verlangt_den_zweiten_faktor_und_nimmt_jeden_rueckhol_code_nur_einmal() {
    let w = starte();
    let (_, code) = w.konto("bena", jetzt());
    w.gleiche_ab();
    let (d, sitzung) = w.tritt_bei("bena", &code, "Mein Passwort 1");
    assert!(
        direkt_anmelden(&w, "bena", "Mein Passwort 1", None, None).is_ok(),
        "ohne zweiten Faktor genügt das Passwort"
    );
    let anmeldung = d
        .melde_spieler_an("bena", "Mein Passwort 1", None, None, jetzt())
        .unwrap();
    let (geheimnis, _) = d.beginne_spieler_zweifaktor(&anmeldung.konto).unwrap();
    let codes = richte_zweifaktor_ein(
        &w.fern(),
        &d,
        &sitzung,
        &anmeldung,
        &geheimnis,
        &totp_zu(&geheimnis, jetzt() / 30),
        jetzt(),
    )
    .unwrap();
    assert!(matches!(
        direkt_anmelden(&w, "bena", "Mein Passwort 1", None, None),
        Err(Fehler::CodeNoetig)
    ));
    assert!(matches!(
        direkt_anmelden(&w, "bena", "Mein Passwort 1", Some(""), None),
        Err(Fehler::CodeNoetig)
    ));
    // Ein Rückhol-Code, der beim Zurückholen verbraucht wurde, gilt auch beim Server nicht mehr.
    hole_zurueck(
        &w.fern(),
        &w.spieler("neu"),
        "bena",
        &codes[0],
        Some(&totp_zu(&geheimnis, jetzt() / 30 + 1)),
        "Mein Passwort 1",
        K,
        jetzt(),
    )
    .unwrap();
    let rueck = fernkonto::rueckholbeweis(&codes[0]);
    assert!(direkt_anmelden(&w, "bena", "Mein Passwort 1", None, Some(&rueck)).is_err());
    let rueck1 = fernkonto::rueckholbeweis(&codes[1]);
    assert!(direkt_anmelden(&w, "bena", "Mein Passwort 1", None, Some(&rueck1)).is_ok());
}

#[test]
fn der_mail_code_allein_genuegt_nicht_mit_zweitem_faktor() {
    let w = starte();
    let (_, code) = w.konto("dora", jetzt());
    w.gleiche_ab();
    let (d, sitzung) = w.tritt_bei("dora", &code, "Mein Passwort 1");
    let anmeldung = d
        .melde_spieler_an("dora", "Mein Passwort 1", None, None, jetzt())
        .unwrap();
    let (geheimnis, _) = d.beginne_spieler_zweifaktor(&anmeldung.konto).unwrap();
    let schritt = jetzt() / 30;
    richte_zweifaktor_ein(
        &w.fern(),
        &d,
        &sitzung,
        &anmeldung,
        &geheimnis,
        &totp_zu(&geheimnis, schritt),
        jetzt(),
    )
    .unwrap();
    setze_email(&w.fern(), &sitzung, "dora@example.org").unwrap();
    fordere_reset_an(&w.fern(), "dora").unwrap();
    let (_, mailcode) = code_aus_mail(&w.briefkasten);
    let neu = w.spieler("neu");
    assert!(matches!(
        setze_zurueck(
            &w.fern(),
            &neu,
            "dora",
            &mailcode,
            None,
            "Neues Passwort 2",
            K,
            jetzt()
        ),
        Err(Fehler::CodeNoetig)
    ));
    let (a, _) = setze_zurueck(
        &w.fern(),
        &neu,
        "dora",
        &mailcode,
        Some(&totp_zu(&geheimnis, schritt + 1)),
        "Neues Passwort 2",
        K,
        jetzt(),
    )
    .unwrap();
    assert_eq!(a.name, "dora");
}

#[test]
fn schlaegt_der_server_fehl_bleibt_das_eigene_konto_wie_es_war() {
    let w = starte();
    let (_, code) = w.konto("bena", jetzt());
    w.gleiche_ab();
    let (d, _) = w.tritt_bei("bena", &code, "Mein Passwort 1");
    let ich = d
        .melde_spieler_an("bena", "Mein Passwort 1", None, None, jetzt())
        .unwrap();
    // Eine ungültige Sitzung: Hier wäre das Passwort schon geändert, der Server lehnt ab.
    assert!(matches!(
        aendere_passwort(
            &w.fern(),
            &d,
            "keine-sitzung",
            &ich.konto,
            "bena",
            "Mein Passwort 1",
            "Neues Passwort 2",
            K
        ),
        Err(Fehler::Abgemeldet)
    ));
    assert!(
        d.melde_spieler_an("bena", "Mein Passwort 1", None, None, jetzt())
            .is_ok(),
        "das alte Passwort gilt hier weiter"
    );
    assert!(
        d.melde_spieler_an("bena", "Neues Passwort 2", None, None, jetzt())
            .is_err()
    );
    assert!(
        melde_an(
            &w.fern(),
            &w.spieler("x"),
            "bena",
            "Mein Passwort 1",
            None,
            K,
            jetzt()
        )
        .is_ok(),
        "und beim Server"
    );
}

/// 0.4.9: Ein Gerät, das ein Konto nicht kennt, löscht es nicht. Gelöscht
/// wird nur, was die Spielleitung ausdrücklich löscht.
#[test]
fn der_server_loescht_nur_was_die_spielleitung_loescht() {
    let w = starte();
    let (bena, code) = w.konto("bena", jetzt());
    w.gleiche_ab();
    let (_, sitzung) = w.tritt_bei("bena", &code, "Benas Passwort 1");
    let angemeldet = || w.fern().rufe_roh("GET", "/spieler/konto", format!("Sitzung {sitzung}"), None).unwrap().0;
    let vorher = angemeldet();
    // Ein anderer Datenordner derselben Spielleitung, noch ohne Bena.
    let leer = Datenordner::neu(w._tmp.path().join("leer"));
    let (a, _) = leer.richte_schutz_ein_mit("Admin Passwort 1", K, K).unwrap();
    leer.schliesse_auf(&a);
    let stand = gleiche_ab(&w.fern(), &leer, &w.zugang, None).unwrap();
    assert!(stand.kennt_geloeschte);
    assert_eq!((stand.konten.len(), stand.konten[0].name.as_str(), stand.konten[0].fehlt_seit.is_some()), (1, "bena", true));
    assert_eq!(angemeldet(), vorher, "Bena merkt nichts");
    w.gleiche_ab();
    assert_eq!(w.status(&bena).fehlt_seit, None);
    // Endgültig gelöscht ist es auch auf dem Server weg.
    w.spielleitung.loesche_konto(&bena, jetzt()).unwrap();
    w.spielleitung.loesche_konto_endgueltig(&bena).unwrap();
    assert!(w.gleiche_ab().konten.is_empty());
}

/// Ein Server vor 0.4.9 löscht, was in der Liste fehlt: Dann geht keine hinauf.
#[test]
fn ein_aelterer_server_bekommt_keine_unvollstaendige_liste() {
    use std::io::{Read, Write};
    let w = starte();
    let (bena, _) = w.konto("bena", jetzt());
    let fremd = Kennung::neu();
    let laeufe = |dort: Vec<String>| {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = format!("http://{}", l.local_addr().unwrap());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { return };
                let (mut t, mut puffer) = (Vec::new(), [0u8; 4096]);
                loop {
                    let n = s.read(&mut puffer).unwrap_or(0);
                    t.extend_from_slice(&puffer[..n]);
                    let text = String::from_utf8_lossy(&t).to_string();
                    let laenge = text.to_lowercase().split("content-length: ").nth(1).and_then(|r| r.split("\r\n").next()?.parse::<usize>().ok()).unwrap_or(0);
                    if n == 0 || text.find("\r\n\r\n").is_some_and(|k| t.len() >= k + 4 + laenge) {
                        break;
                    }
                }
                let _ = tx.send(String::from_utf8_lossy(&t).split(' ').next().unwrap_or("").to_string());
                let konten: Vec<_> = dort
                    .iter()
                    .map(|k| json!({ "kennung": k, "status": "aktiv", "zweifaktor": false, "email": false, "letzte_anmeldung": null, "einladung_bis": null, "geraete": [], "resetfach": false }))
                    .collect();
                let k = json!({ "konten": konten, "mindestversion": null }).to_string();
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{k}", k.len());
            }
        });
        let r = gleiche_ab(&Fern::probe(&adresse, kaiserreich_kern::APP_VERSION), &w.spielleitung, &w.zugang, None);
        (r, rx.try_iter().collect::<Vec<_>>())
    };
    let (r, wege) = laeufe(vec![bena.to_string(), fremd.to_string()]);
    assert!(matches!(r, Err(Fehler::KontenUnbekannt { anzahl: 1 })));
    assert_eq!(wege, ["GET"], "nichts ging hinauf");
    // Kennt er nur Bekanntes oder ausdrücklich Gelöschtes, geht es wie bisher.
    let (r, wege) = laeufe(vec![bena.to_string()]);
    assert!(r.is_ok() && wege == ["GET", "PUT"], "{wege:?}");
    w.spielleitung.loesche_serverkonto(&fremd).unwrap();
    let (r, _) = laeufe(vec![bena.to_string(), fremd.to_string()]);
    assert!(r.is_ok());
}
