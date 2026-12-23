//! Ein Zwangs-Reset aus Sicht des Datenordners beim Spieler. Alle Konten,
//! Passwörter und Inhalte sind erfunden.

use super::*;
use crate::leseecke::Notiz;

const JETZT: u64 = 1_800_000_000;
const ALT: &str = "Altes Passwort 1";
const NEU: &str = "Neues Passwort 2";
const GEHEIM: &str = "Der Schmied lügt";

struct Fall {
    _tmp: tempfile::TempDir,
    leitung: Datenordner,
    spieler: Datenordner,
    konto: Kennung,
}

fn notiz(id: &str, text: &str) -> Notiz {
    Notiz { id: id.into(), artikel: String::new(), praesentation: String::new(), folie: None, text: text.into(), fuer_admin: false, geaendert: crate::artikel::kopf::jetzt() }
}

impl Fall {
    fn nutzer(&self) -> String {
        Wer::Spieler(self.konto.clone()).nutzer()
    }

    fn welt(&self) -> Arbeitsbereich {
        self.spieler.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist lesbar")
    }

    fn texte(&self) -> Vec<String> {
        let mut t: Vec<String> = self.welt().lese_ecke(&self.nutzer()).unwrap().notizen.into_iter().map(|n| n.text).collect();
        t.sort();
        t
    }

    fn id(&self, generation: u32) -> SchluesselId {
        schluessel_id(&self.konto, generation)
    }

    fn reset(&self) -> String {
        self.leitung.setze_konto_zurueck(&self.konto, JETZT + 10).unwrap().startkennwort
    }

    /// Wie nach einer angenommenen Einladung: neue Akte, neues Passwort,
    /// der alte Schlüssel ist aus dem Speicher.
    fn neue_akte(&self, start: &str, neues: &str) {
        let akte = self.leitung.paketkonto(&self.konto).unwrap().kontoakte;
        let (akte, a) = konten::nimm_einladungsakte_an(&akte, "bena", start, neues, JETZT + 20).unwrap();
        self.spieler.schliesse_spielerordner_ab();
        self.spieler.uebernimm_spielerakte(&akte).unwrap();
        self.spieler.schliesse_spielerordner_auf(&a);
    }

    fn alte_dateien(&self) -> Vec<String> {
        archiv::sammle(&self.spieler.alte(), &|_| false).unwrap().into_iter().map(|d| d.rel).collect()
    }
}

/// Ein Spieler mit Welt, Notiz, Favorit, Cloud-Stand und eigenem Schlüssel.
fn fall() -> Fall {
    let tmp = tempfile::tempdir().unwrap();
    let leitung = Datenordner::neu(tmp.path().join("Spielleitung"));
    leitung.stelle_wurzel_sicher().unwrap();
    let (a, _) = leitung.richte_schutz_ein_mit("Spielleiter 1", crate::krypto::Kosten::PROBE, crate::krypto::Kosten::PROBE).unwrap();
    leitung.schliesse_auf(&a);
    let brief = leitung.lege_konto_an_mit("bena", "Bena", &[], JETZT, crate::krypto::Kosten::PROBE, crate::krypto::Kosten::PROBE).unwrap();
    let konto = brief.konto.kennung;
    let spieler = Datenordner::neu(tmp.path().join("Bei Bena"));
    let akte = leitung.paketkonto(&konto).unwrap().kontoakte;
    let (akte, a) = konten::nimm_einladungsakte_an(&akte, "bena", &brief.startkennwort, ALT, JETZT).unwrap();
    spieler.uebernimm_spielerakte(&akte).unwrap();
    spieler.schliesse_spielerordner_auf(&a);
    let f = Fall { _tmp: tmp, leitung, spieler, konto };
    f.spieler.lege_arbeitsbereich_an("Testwelt", crate::datenordner::Art::Welt).unwrap();
    let e = LeseEcke { favoriten: vec!["hafen0001".into()], notizen: vec![notiz("n1", GEHEIM)], ..LeseEcke::default() };
    f.welt().speichere_lese_ecke(&f.nutzer(), e).unwrap();
    f.spieler.speichere_cloudbasis(&cloud::Basis { version: 7, ..Default::default() }).unwrap();
    f.spieler.speichere_privatschluessel(&Schluessel::neu(), None).unwrap();
    ablage::schreibe_atomar(&f.spieler.wurzel.join(crate::spielerarchiv::STAND), b"stand = \"alt\"").unwrap();
    f
}

fn kein_klartext(ordner: &Path) {
    for d in archiv::sammle(ordner, &|_| false).unwrap() {
        let roh = String::from_utf8_lossy(&fs::read(&d.pfad).unwrap()).to_string();
        for wort in [GEHEIM, ALT, NEU] {
            assert!(!roh.contains(wort), "„{wort}“ steht lesbar in {}", d.rel);
        }
    }
    let merker = ordner.join(MERKER);
    assert!(!merker.exists() || krypto::datei_ist_verschluesselt(&merker), "alte Schlüssel liegen nie offen");
}

#[test]
fn mit_dem_alten_passwort_bekommt_alles_den_neuen_schluessel() {
    let f = fall();
    let privat = f.spieler.privatschluessel().unwrap().0;
    let start = f.reset();
    f.neue_akte(&start, NEU);
    f.spieler.pruefe_altes_passwort(ALT).unwrap();
    assert!(matches!(f.spieler.pruefe_altes_passwort("falsch geraten"), Err(Fehler::FalschesPasswort)));
    let w = f.spieler.gleiche_schluessel_an(Some(ALT), &[]).unwrap();
    assert!(w.umgeschluesselt >= 5 && w.beiseite == 0, "{w:?}");
    assert!(krypto::bekannter_schluessel(&f.id(0)).is_none(), "der alte Schlüssel ist wieder vergessen");
    assert_eq!(f.texte(), vec![GEHEIM]);
    assert_eq!(f.welt().lese_ecke(&f.nutzer()).unwrap().favoriten, vec!["hafen0001"]);
    assert_eq!(f.spieler.cloudbasis().unwrap().version, 7);
    assert!(f.spieler.privatschluessel().unwrap().0.ist_gleich(&privat));
    assert_eq!(f.spieler.alte_daten(), None);
    kein_klartext(&f.spieler.wurzel);
    // Danach gibt es nichts mehr zu tun.
    assert_eq!(f.spieler.gleiche_schluessel_an(None, &[]).unwrap(), Schluesselwechsel::default());
}

#[test]
fn ohne_altes_passwort_liegt_alles_beiseite_und_kommt_spaeter_zurueck() {
    let f = fall();
    let roh = fs::read(f.welt().ordner.join(format!("lese-ecke/{}.toml", f.nutzer()))).unwrap();
    let start = f.reset();
    f.neue_akte(&start, NEU);
    // Bis dahin lässt sich nichts überschreiben.
    let w = f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
    assert!(w.beiseite >= 5 && w.umgeschluesselt == 0, "{w:?}");
    assert_eq!(f.spieler.alte_daten(), Some(AlteDaten { dateien: 1, oeffenbar: true }));
    let liegt = f.alte_dateien().into_iter().find(|r| r.contains("lese-ecke")).unwrap();
    assert_eq!(fs::read(f.spieler.alte().join(liegt)).unwrap(), roh, "unverändert");
    assert_eq!(f.spieler.cloudbasis().unwrap(), cloud::Basis::default());

    // Der Spieler arbeitet mit einem neuen Stand weiter …
    assert!(f.spieler.arbeitsbereiche().unwrap().is_empty());
    assert!(matches!(f.spieler.oeffne_alte_daten("falsch geraten"), Err(Fehler::FalschesPasswort)));
    // … und erinnert sich dann.
    let w = f.spieler.oeffne_alte_daten(ALT).unwrap();
    assert!(w.zurueck > 0, "{w:?}");
    assert_eq!(f.texte(), vec![GEHEIM]);
    assert_eq!(f.spieler.alte_daten(), None);
    assert!(!f.spieler.alte().exists(), "{:?}", f.alte_dateien());
    kein_klartext(&f.spieler.wurzel);
}

#[test]
fn neues_und_altes_werden_vereint_und_die_alte_welt_ersetzt_die_neue_nicht() {
    let f = fall();
    let bereich = f.welt();
    let artikel = bereich.ordner.join("artikel/Zurückgezogen.md");
    ablage::schreibe_atomar(&artikel, b"alt").unwrap();
    let angaben = ablage::lies_bytes(&bereich.ordner.join("arbeitsbereich.toml")).unwrap();
    let start = f.reset();
    f.neue_akte(&start, NEU);
    f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
    // Der neue Stand der Spielleitung kommt an, unter anderem Ordnernamen.
    let ort = f.spieler.wurzel.join("Umbenannt");
    ablage::schreibe_atomar(&ort.join("arbeitsbereich.toml"), &angaben).unwrap();
    ablage::schreibe_atomar(&f.spieler.wurzel.join(crate::spielerarchiv::STAND), b"stand = \"neu\"").unwrap();
    f.welt().speichere_lese_ecke(&f.nutzer(), LeseEcke { notizen: vec![notiz("n2", "danach")], ..LeseEcke::default() }).unwrap();

    f.spieler.oeffne_alte_daten(ALT).unwrap();
    assert_eq!(f.texte(), vec![GEHEIM, "danach"]);
    assert_eq!(ablage::lies_text(&f.spieler.wurzel.join(crate::spielerarchiv::STAND)).unwrap(), "stand = \"neu\"");
    assert!(!artikel.exists() && !ort.join("artikel/Zurückgezogen.md").exists(), "was die Spielleitung zurückzog, kommt nicht wieder");
    assert!(!f.spieler.alte().exists(), "{:?}", f.alte_dateien());
}

#[test]
fn reisst_es_mittendrin_ab_geht_es_ohne_altes_passwort_weiter() {
    for nach in 0..12 {
        let f = fall();
        let start = f.reset();
        f.neue_akte(&start, NEU);
        ablage::scheitere_nach(Some(nach));
        let erster = f.spieler.gleiche_schluessel_an(Some(ALT), &[]);
        ablage::scheitere_nach(None);
        // Neu gestartet, angemeldet, ohne das alte Passwort.
        f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
        if nach == 0 {
            // Nicht einmal die Schlüssel ließen sich sichern: Es liegt beiseite.
            assert!(erster.is_err());
            assert!(f.spieler.alte_daten().unwrap().oeffenbar);
            f.spieler.oeffne_alte_daten(ALT).unwrap();
        }
        assert_eq!(f.texte(), vec![GEHEIM], "nach {nach} Schreibvorgängen");
        assert_eq!(f.spieler.alte_daten(), None);
        kein_klartext(&f.spieler.wurzel);
    }
}

#[test]
fn auch_das_zurueckholen_uebersteht_einen_abbruch() {
    for nach in 0..12 {
        let f = fall();
        let start = f.reset();
        f.neue_akte(&start, NEU);
        f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
        ablage::scheitere_nach(Some(nach));
        let _ = f.spieler.oeffne_alte_daten(ALT);
        ablage::scheitere_nach(None);
        if f.spieler.alte_daten().is_some() {
            f.spieler.oeffne_alte_daten(ALT).unwrap();
        } else {
            f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
        }
        assert_eq!(f.texte(), vec![GEHEIM], "nach {nach} Schreibvorgängen");
        assert_eq!(ablage::lies_text(&f.spieler.wurzel.join(crate::spielerarchiv::STAND)).unwrap(), "stand = \"alt\"");
    }
}

#[test]
fn nach_zwei_resets_oeffnet_jedes_passwort_seinen_teil() {
    let f = fall();
    let start = f.reset();
    f.neue_akte(&start, NEU);
    f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
    let start = f.reset();
    f.neue_akte(&start, "Drittes Passwort 3");
    f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
    assert!(f.spieler.alte_daten().unwrap().oeffenbar);
    f.spieler.oeffne_alte_daten(ALT).unwrap();
    assert_eq!(f.texte(), vec![GEHEIM]);
    assert_eq!(f.spieler.alte_daten(), None);
}

#[test]
fn eine_kaputte_datei_haelt_die_anderen_nicht_auf_und_bleibt_erhalten() {
    let f = fall();
    let b = f.welt();
    let kaputt = b.ordner.join("lese-ecke/kaputt.toml");
    ablage::schreibe_atomar(&kaputt, b"etwas").unwrap();
    let mut roh = fs::read(&kaputt).unwrap();
    *roh.last_mut().unwrap() ^= 1;
    fs::write(&kaputt, &roh).unwrap();
    let start = f.reset();
    f.neue_akte(&start, NEU);
    let w = f.spieler.gleiche_schluessel_an(Some(ALT), &[]).unwrap();
    assert_eq!(w.beiseite, 1);
    assert_eq!(f.texte(), vec![GEHEIM]);
    let liegt = f.alte_dateien().into_iter().find(|r| r.ends_with("kaputt.toml")).unwrap();
    assert_eq!(fs::read(f.spieler.alte().join(liegt)).unwrap(), roh);
}

#[test]
fn meldet_sich_jemand_anderes_an_kommt_das_eigene_danach_wieder() {
    let f = fall();
    let brief = f.leitung.lege_konto_an_mit("cedo", "Cedo", &[], JETZT, crate::krypto::Kosten::PROBE, crate::krypto::Kosten::PROBE).unwrap();
    let benas = f.spieler.spielerakte().unwrap();
    let bena = f.spieler.melde_spieler_an("bena", ALT, None, None, JETZT).unwrap();
    let akte = f.leitung.paketkonto(&brief.konto.kennung).unwrap().kontoakte;
    let (akte, cedo) = konten::nimm_einladungsakte_an(&akte, "cedo", &brief.startkennwort, NEU, JETZT).unwrap();
    f.spieler.schliesse_spielerordner_ab();
    f.spieler.uebernimm_spielerakte(&akte).unwrap();
    f.spieler.schliesse_spielerordner_auf(&cedo);
    f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
    assert_eq!(f.spieler.alte_daten(), None, "von fremden Notizen erfährt niemand etwas");
    assert!(matches!(f.spieler.oeffne_alte_daten(ALT), Err(Fehler::FalschesPasswort)));
    f.spieler.schliesse_spielerordner_ab();
    f.spieler.uebernimm_spielerakte(&benas).unwrap();
    f.spieler.schliesse_spielerordner_auf(&bena);
    f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
    assert_eq!(f.texte(), vec![GEHEIM]);
    assert_eq!(f.spieler.cloudbasis().unwrap().version, 7);
}

#[test]
fn eine_unlesbare_lese_ecke_wird_nie_ersetzt() {
    let f = fall();
    let b = f.welt();
    let datei = b.ordner.join(format!("lese-ecke/{}.toml", f.nutzer()));
    let fremd = krypto::verschluessle(&Schluessel::neu(), krypto::zufall(), b"favoriten = []");
    fs::write(&datei, &fremd).unwrap();
    assert!(b.speichere_lese_ecke(&f.nutzer(), LeseEcke::default()).is_err());
    assert!(b.schreibe_lese_ecke(&f.nutzer(), &LeseEcke::default()).is_err());
    assert_eq!(fs::read(&datei).unwrap(), fremd);
    // Ein unlesbarer Cloud-Stand beginnt neu, die alte Datei bleibt daneben.
    let basis = f.spieler.wurzel.join("cloud/basis.json");
    fs::write(&basis, &fremd).unwrap();
    assert_eq!(f.spieler.cloudbasis().unwrap(), cloud::Basis::default());
    f.spieler.speichere_cloudbasis(&cloud::Basis { version: 9, ..Default::default() }).unwrap();
    assert_eq!(f.spieler.cloudbasis().unwrap().version, 9);
    assert!(fs::read_dir(basis.parent().unwrap()).unwrap().flatten().any(|e| fs::read(e.path()).unwrap() == fremd));
}

#[test]
fn ein_fach_aus_der_cloud_oeffnet_spaeter_der_alte_schluessel() {
    let f = fall();
    let alter = krypto::bekannter_schluessel(&f.id(0)).unwrap();
    let p = Schluessel::neu();
    let fach = cloud::Privatfach::neu(&p, ALT, crate::krypto::Kosten::PROBE).unwrap();
    let id = f.welt().angaben.id.als_str().to_string();
    let mit = Cloudschluessel { wer: Wer::Spieler(f.konto.clone()), haupt: Some(alter), privat: Some((p, fach)) };
    let ecke = LeseEcke { notizen: vec![notiz("n9", "nur in der Cloud")], ..LeseEcke::default() };
    let stand = cloud::Cloudstand { ecken: BTreeMap::from([(id, ecke)]), einstellungen: BTreeMap::new() };
    let (_, daten) = mit.packe(&stand, true).unwrap();
    let start = f.reset();
    f.neue_akte(&start, NEU);
    f.spieler.gleiche_schluessel_an(None, &[]).unwrap();
    f.spieler.hebe_cloudfach_auf(&f.konto, 4, &daten).unwrap();
    f.spieler.hebe_cloudfach_auf(&f.konto, 4, &daten).unwrap();
    assert_eq!(f.spieler.alte_daten().unwrap().dateien, 2, "Lese-Ecke und Fach, jedes einmal");
    f.spieler.oeffne_alte_daten(ALT).unwrap();
    assert_eq!(f.texte(), vec![GEHEIM, "nur in der Cloud"]);
    assert_eq!(f.spieler.alte_daten(), None);
}

#[test]
fn ein_anderer_schluessel_fuer_private_notizen_macht_den_gemeinsamen_stand_nicht_zum_loeschgrund() {
    let f = fall();
    let ecke = LeseEcke { notizen: vec![notiz("p", GEHEIM), Notiz { fuer_admin: true, ..notiz("s", "für die Spielleitung") }], ..LeseEcke::default() };
    let stand = cloud::Cloudstand { ecken: BTreeMap::from([("welt".to_string(), ecke)]), einstellungen: BTreeMap::new() };
    f.spieler.speichere_cloudbasis(&cloud::Basis { version: 7, stand: stand.clone(), ..Default::default() }).unwrap();
    // Derselbe Schlüssel mit neuem Fach ändert nichts daran.
    let (p, _) = f.spieler.privatschluessel().unwrap();
    f.spieler.speichere_privatschluessel(&p, None).unwrap();
    assert_eq!(f.spieler.cloudbasis().unwrap().stand, stand);
    // Ein anderer schon: Die private Notiz zählt nicht mehr als gemeinsam.
    f.spieler.speichere_privatschluessel(&Schluessel::neu(), None).unwrap();
    let b = f.spieler.cloudbasis().unwrap();
    assert_eq!((b.version, b.stand), (7, stand.ohne_private()));
}

#[test]
fn eine_kopie_aus_der_cloud_oeffnet_das_alte_passwort_auch_ohne_alte_kontodatei() {
    let f = fall();
    let haupt = krypto::bekannter_schluessel(&f.id(0)).unwrap();
    let p = Schluessel::neu();
    let fach = Privatfach::neu(&p, "Noch früheres Passwort", crate::krypto::Kosten::PROBE).unwrap();
    let id = f.welt().angaben.id.als_str().to_string();
    let mit = Cloudschluessel { wer: Wer::Spieler(f.konto.clone()), haupt: Some(haupt), privat: Some((p, fach)) };
    let ecke = LeseEcke { notizen: vec![notiz("n9", "nur in der Cloud")], ..LeseEcke::default() };
    let stand = cloud::Cloudstand { ecken: BTreeMap::from([(id, ecke)]), einstellungen: BTreeMap::new() };
    let (_, daten) = mit.packe(&stand, true).unwrap();
    f.spieler.hebe_cloudfach_auf(&f.konto, 4, &daten).unwrap();
    assert_eq!(f.spieler.alte_daten(), Some(AlteDaten { dateien: 1, oeffenbar: true }));
    assert!(matches!(f.spieler.oeffne_alte_daten(ALT), Err(Fehler::FalschesPasswort)));
    assert_eq!(f.alte_dateien(), vec!["cloud/4.json"], "ein falsches Passwort ändert nichts");
    f.spieler.oeffne_alte_daten("Noch früheres Passwort").unwrap();
    assert_eq!(f.texte(), vec![GEHEIM, "nur in der Cloud"]);
    assert_eq!(f.spieler.alte_daten(), None);
    // Eine Kopie, die niemand mehr öffnen kann, gibt sich nicht als offen aus.
    let fremd = Cloudschluessel { haupt: Some(Schluessel::neu()), ..mit };
    let (_, daten) = fremd.packe(&stand, true).unwrap();
    f.spieler.hebe_cloudfach_auf(&f.konto, 5, &daten).unwrap();
    assert_eq!(f.spieler.alte_daten(), Some(AlteDaten { dateien: 1, oeffenbar: false }));
}
