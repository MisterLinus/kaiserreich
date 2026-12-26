//! 0.4.9 von Ende zu Ende: Zwangs-Reset, neue Einladung im alten Ordner und
//! die Anmeldung ohne Server, mit einem echten Dienst auf diesem PC. Alle
//! Konten, Passwörter und Inhalte sind erfunden.

use super::*;
use crate::archivbefehle::tests::{K, Spieler, Welt, alles, starte};
use crate::cloudbefehle::tests::{aendere_nur_hier, lege_schluessel_bereit, private_dabei, takt, takt_048};
use crate::cloudbefehle::{gleiche_ab, merke_passwort};
use crate::kontenbefehle::uebernimm_spieler;
use kaiserreich_kern::cloud::Wer;
use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung};
use kaiserreich_kern::leseecke::{LeseEcke, Notiz};

const ALT: &str = "bena Passwort 1";
const NEU: &str = "bena Passwort 2";
const PRIVAT: &str = "Spinnennetz im Keller";
const DANACH: &str = "nach dem Reset";

fn app(w: &Welt, d: &Datenordner, geraet: &str) -> Zustand {
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join(geraet).join("ort.toml")), ..Default::default() };
    Zustand::neu(umgebung, Some(Datenort { pfad: d.wurzel.clone(), art: Ortsart::Gewaehlt }), false)
}

/// Wie `hinein`, ohne Fenster.
fn tritt_ein(z: &Zustand, d: &Datenordner, a: Spieleranmeldung, sitzung: Option<&str>, passwort: &str, altes: Option<&str>) {
    let konto = a.konto.clone();
    crate::schutzbefehle::vergiss_anmeldung(z);
    uebernimm_spieler(z, a, altes);
    match sitzung {
        Some(s) => geraet::lege_sitzung_ab(z, d, s).unwrap(),
        None => geraet::vergiss_sitzung(z, d),
    }
    merke_passwort(z, &konto, passwort, altes);
}

/// Bena mit der Welt, einer Notiz „Nur für mich“, einem Favoriten und einer
/// abgeglichenen Cloud.
fn bena(w: &Welt, verschluesselt: bool) -> (Spieler, Zustand) {
    let s = w.spieler("bena");
    w.hochladen();
    w.hole(&s);
    let z = app(w, &s.daten, "pc1");
    let mut e = s.daten.lies_einstellungen().unwrap();
    e.cloud.verschluesselt = verschluesselt;
    s.daten.speichere_einstellungen(&e).unwrap();
    tritt_ein(&z, &s.daten, s.anmeldung.clone(), Some(&s.sitzung), ALT, None);
    schreibe(&s.daten, "n1", PRIVAT);
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    (s, z)
}

fn nutzer(d: &Datenordner) -> String {
    Wer::Spieler(d.spielerkennung().unwrap()).nutzer()
}

fn ecke(d: &Datenordner) -> LeseEcke {
    let b = d.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist da");
    b.lese_ecke(&nutzer(d)).unwrap()
}

fn schreibe(d: &Datenordner, id: &str, text: &str) {
    let b = d.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).expect("die Welt ist da");
    let mut e = b.lese_ecke(&nutzer(d)).unwrap();
    e.favoriten = vec!["hafen0001".into()];
    e.notizen.push(Notiz {
        id: id.into(),
        artikel: String::new(),
        praesentation: String::new(),
        folie: None,
        text: text.into(),
        fuer_admin: false,
        geaendert: kaiserreich_kern::artikel::kopf::jetzt(), ..Notiz::default()
    });
    b.speichere_lese_ecke(&nutzer(d), e).unwrap();
}

fn texte(d: &Datenordner) -> Vec<String> {
    let mut t: Vec<String> = ecke(d).notizen.into_iter().map(|n| n.text).collect();
    t.sort();
    t
}

/// Zwangs-Reset bei der Spielleitung, zum Server geschickt. Liefert den Code.
fn reset(w: &Welt, konto: &Kennung) -> String {
    let brief = w.spielleitung.setze_konto_zurueck(konto, jetzt()).unwrap();
    fk::gleiche_ab(&w.fern(), &w.spielleitung, &w.zugang, None).unwrap();
    w.hochladen();
    brief.startkennwort
}

fn nimm_an(w: &Welt, d: &Datenordner, code: &str, altes: Option<&str>) -> Result<(Spieleranmeldung, String), Fehler> {
    let blick = fk::oeffne_einladung(&w.fern(), code, jetzt())?;
    fk::pruefe_einladung(d, &blick, altes)?;
    fk::nimm_einladung_an(&w.fern(), d, code, &blick, NEU, K, jetzt()).map(|(a, b)| (a, b.sitzung))
}

/// Holt den Wiki-Stand mit der neuen Sitzung.
fn hole(w: &Welt, s: &Spieler, a: &Spieleranmeldung, sitzung: &str) {
    w.hole(&Spieler { daten: s.daten.clone(), sitzung: sitzung.into(), kennung: a.konto.clone(), anmeldung: a.clone() });
}

fn nichts_offen(d: &Datenordner) {
    let da = alles(&d.wurzel);
    for wort in [ALT, NEU, PRIVAT, DANACH] {
        assert!(!da.contains(&wort.to_lowercase()), "„{wort}“ steht lesbar im Datenordner");
    }
}

#[test]
fn neue_einladung_im_alten_ordner_mit_altem_passwort() {
    for verschluesselt in [false, true] {
        let w = starte();
        let (s, z) = bena(&w, verschluesselt);
        // Der Server meldet ihn ab, die App sperrt sich.
        crate::schutzbefehle::vergiss_anmeldung(&z);
        let code = reset(&w, &s.kennung);
        assert!(fk::melde_an(&w.fern(), &s.daten, "bena", ALT, None, K, jetzt()).is_err(), "das alte Passwort gilt nicht mehr");
        // Ein Tippfehler im alten Passwort verbraucht die Einladung nicht.
        assert!(matches!(nimm_an(&w, &s.daten, &code, Some("vertippt")), Err(Fehler::AltesPasswortFalsch)));
        let (a, sitzung) = nimm_an(&w, &s.daten, &code, Some(ALT)).unwrap();
        tritt_ein(&z, &s.daten, a.clone(), Some(&sitzung), NEU, Some(ALT));
        hole(&w, &s, &a, &sitzung);
        assert_eq!(texte(&s.daten), vec![PRIVAT]);
        assert_eq!(ecke(&s.daten).favoriten, vec!["hafen0001"]);
        assert_eq!(lage(&z).unwrap().alte_daten, None);

        // Die Cloud läuft weiter, auch mit einer neuen Notiz.
        schreibe(&s.daten, "n2", DANACH);
        assert_eq!(gleiche_ab(&z, jetzt()).unwrap().unwrap().hochgeladen, verschluesselt, "„Nur für mich“ geht nur verschlüsselt in die Cloud");
        assert_eq!(lage(&z).unwrap().alte_daten, None);
        nichts_offen(&s.daten);
        assert!(!alles(&w.dienstdaten).contains(&PRIVAT.to_lowercase()));

        // Ein frisches Gerät bekommt verschlüsselt alles, sonst die Favoriten.
        let d2 = Datenordner::neu(w._tmp.path().join("pc2-daten"));
        let (a2, brief) = fk::melde_an(&w.fern(), &d2, "bena", NEU, None, K, jetzt()).unwrap();
        let z2 = app(&w, &d2, "pc2");
        tritt_ein(&z2, &d2, a2.clone(), Some(&brief.sitzung), NEU, None);
        w.hole(&Spieler { daten: d2.clone(), sitzung: brief.sitzung, kennung: a2.konto.clone(), anmeldung: a2 });
        gleiche_ab(&z2, jetzt()).unwrap().unwrap();
        assert_eq!(ecke(&d2).favoriten, vec!["hafen0001"]);
        assert_eq!(texte(&d2), if verschluesselt { vec![PRIVAT, DANACH] } else { vec![] });
    }
}

#[test]
fn ohne_altes_passwort_geht_die_anmeldung_und_das_alte_bleibt_liegen() {
    for verschluesselt in [false, true] {
        let w = starte();
        let (s, z) = bena(&w, verschluesselt);
        // Der Server meldet ihn ab, die App sperrt sich.
        crate::schutzbefehle::vergiss_anmeldung(&z);
        let code = reset(&w, &s.kennung);
        let (a, sitzung) = nimm_an(&w, &s.daten, &code, None).unwrap();
        tritt_ein(&z, &s.daten, a.clone(), Some(&sitzung), NEU, None);
        let alte = lage(&z).unwrap().alte_daten.expect("die App sagt es");
        assert!(alte.dateien > 0 && alte.oeffenbar);
        hole(&w, &s, &a, &sitzung);
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        schreibe(&s.daten, "n2", DANACH);
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        // Was offen in der Cloud lag, ist gleich wieder da.
        assert_eq!(ecke(&s.daten).favoriten, vec!["hafen0001"]);
        assert_eq!(texte(&s.daten), vec![DANACH]);
        assert!(lage(&z).unwrap().alte_daten.is_some());

        assert!(matches!(oeffne_alte_daten(&z, "vertippt"), Err(Fehler::AltesPasswortFalsch)));
        oeffne_alte_daten(&z, ALT).unwrap();
        assert_eq!(texte(&s.daten), vec![PRIVAT, DANACH]);
        assert_eq!(lage(&z).unwrap().alte_daten, None);
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        assert_eq!(texte(&s.daten), vec![PRIVAT, DANACH]);
        nichts_offen(&s.daten);
    }
}

#[test]
fn einladung_auf_einem_anderen_geraet_angenommen() {
    let w = starte();
    let (s, z) = bena(&w, true);
    // Der Server meldet ihn ab, die App sperrt sich.
    crate::schutzbefehle::vergiss_anmeldung(&z);
    let code = reset(&w, &s.kennung);
    let d2 = Datenordner::neu(w._tmp.path().join("pc2-daten"));
    let z2 = app(&w, &d2, "pc2");
    let (a2, sitzung2) = nimm_an(&w, &d2, &code, None).unwrap();
    tritt_ein(&z2, &d2, a2.clone(), Some(&sitzung2), NEU, None);
    w.hole(&Spieler { daten: d2.clone(), sitzung: sitzung2, kennung: a2.konto.clone(), anmeldung: a2 });
    let mut e = d2.lies_einstellungen().unwrap();
    e.cloud.verschluesselt = true;
    d2.speichere_einstellungen(&e).unwrap();
    schreibe(&d2, "n2", DANACH);
    gleiche_ab(&z2, jetzt()).unwrap().unwrap();

    // Am alten PC genügt danach das neue Passwort.
    let (a, brief) = fk::melde_an(&w.fern(), &s.daten, "bena", NEU, None, K, jetzt()).unwrap();
    tritt_ein(&z, &s.daten, a.clone(), Some(&brief.sitzung), NEU, None);
    assert!(lage(&z).unwrap().alte_daten.unwrap().oeffenbar);
    hole(&w, &s, &a, &brief.sitzung);
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    assert_eq!(texte(&s.daten), vec![DANACH], "die Notiz vom anderen Gerät ist da");
    oeffne_alte_daten(&z, ALT).unwrap();
    assert_eq!(texte(&s.daten), vec![PRIVAT, DANACH]);
    gleiche_ab(&z, jetzt()).unwrap().unwrap();
    gleiche_ab(&z2, jetzt()).unwrap().unwrap();
    assert_eq!(texte(&d2), vec![PRIVAT, DANACH], "und umgekehrt");
}

#[test]
fn eine_einladung_fuer_jemand_anderen_aendert_nichts() {
    let w = starte();
    let (s, _z) = bena(&w, false);
    let vorher = s.daten.spielerakte().unwrap();
    let b = w.spielleitung.lege_konto_an_mit("cedo", "", &[], jetzt(), K, K).unwrap();
    fk::gleiche_ab(&w.fern(), &w.spielleitung, &w.zugang, None).unwrap();
    assert!(matches!(nimm_an(&w, &s.daten, &b.startkennwort, None), Err(Fehler::EinladungFremd)));
    assert_eq!(s.daten.spielerakte().unwrap(), vorher);

    // Lehnt der Server ab, bleibt ein leerer Ordner leer.
    let blick = fk::oeffne_einladung(&w.fern(), &b.startkennwort, jetzt()).unwrap();
    let (d, d2) = (Datenordner::neu(w._tmp.path().join("cedo")), Datenordner::neu(w._tmp.path().join("cedo2")));
    fk::nimm_einladung_an(&w.fern(), &d, &b.startkennwort, &blick, NEU, K, jetzt()).unwrap();
    assert!(matches!(fk::nimm_einladung_an(&w.fern(), &d2, &b.startkennwort, &blick, NEU, K, jetzt()), Err(Fehler::CodeBenutzt)));
    assert!(!d2.ist_spielerordner() && d2.spielerzugang().is_none());
    // Antwortet er gar nicht, bleibt der Ordner, wo das Konto wohnt, unverändert.
    let code = reset(&w, &s.kennung);
    let blick = fk::oeffne_einladung(&w.fern(), &code, jetzt()).unwrap();
    let weg = Fern::probe("http://127.0.0.1:1", kaiserreich_kern::APP_VERSION);
    assert!(matches!(fk::nimm_einladung_an(&weg, &s.daten, &code, &blick, NEU, K, jetzt()), Err(Fehler::ServerWeg { .. })));
    assert_eq!(s.daten.spielerakte().unwrap(), vorher);
}

#[test]
fn ohne_sitzung_beim_server_laesst_sich_am_konto_nichts_aendern() {
    let w = starte();
    let (s, z) = bena(&w, false);
    assert!(pruefe_sitzung(&z).is_ok() && !lage(&z).unwrap().nur_hier);
    // Gesperrt, der Server ist weg, die Anmeldung gilt nur auf diesem PC.
    let zugang = s.daten.spielerzugang().unwrap();
    s.daten.speichere_spielerzugang(&kaiserreich_kern::dienstzugang::Spielerzugang { adresse: "http://127.0.0.1:1".into(), ..zugang.clone() }).unwrap();
    let a = s.daten.melde_spieler_an("bena", ALT, None, None, jetzt()).unwrap();
    tritt_ein(&z, &s.daten, a, None, ALT, None);
    assert!(matches!(pruefe_sitzung(&z), Err(Fehler::ServerAnmeldungNoetig)));
    assert!(!server_ist_wieder_da(&z));
    let l = lage(&z).unwrap();
    assert!(l.nur_hier && !l.server_da);
    // Er ist wieder da: Das sagt die App genau einmal, ändern lässt sich noch nichts.
    s.daten.speichere_spielerzugang(&zugang).unwrap();
    assert!(server_ist_wieder_da(&z));
    assert!(!server_ist_wieder_da(&z));
    assert!(lage(&z).unwrap().server_da);
    assert!(pruefe_sitzung(&z).is_err());
    // Neu angemeldet geht alles wieder.
    let (a, brief) = fk::melde_an(&w.fern(), &s.daten, "bena", ALT, None, K, jetzt()).unwrap();
    tritt_ein(&z, &s.daten, a, Some(&brief.sitzung), ALT, None);
    assert!(pruefe_sitzung(&z).is_ok() && !lage(&z).unwrap().server_da);
}

/// Passwort vergessen auf einem frischen Gerät, mit Rückhol-Code oder mit dem
/// Code aus der Mail. Der Kontoschlüssel bleibt, aber „Nur für mich“ geht dort
/// nicht auf. Auf dem alten PC darf davon nichts verschwinden.
#[test]
fn passwort_vergessen_auf_einem_neuen_geraet_loescht_keine_privaten_notizen() {
    for per_mail in [false, true] {
        let w = starte();
        let (s, z) = bena(&w, true);
        schreibe(&s.daten, "n1b", "noch eine private");
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        let d2 = Datenordner::neu(w._tmp.path().join("pc2-daten"));
        let (a2, brief, zweiter) = if per_mail {
            fk::setze_email(&w.fern(), &s.sitzung, "bena@example.org").unwrap();
            fk::fordere_reset_an(&w.fern(), "bena").unwrap();
            let mail = std::fs::read_dir(w._tmp.path().join("briefkasten")).unwrap().flatten().next().unwrap().path();
            let mail = std::fs::read_to_string(mail).unwrap();
            let code = mail.lines().find_map(|z| z.strip_prefix("Dein Code: ")).unwrap();
            let (a, b) = fk::setze_zurueck(&w.fern(), &d2, "bena", code, None, NEU, K, jetzt()).unwrap();
            (a, b, None)
        } else {
            let (geheimnis, _) = s.daten.beginne_spieler_zweifaktor(&s.kennung).unwrap();
            let schritt = jetzt() / 30;
            let totp = |schritt| format!("{:06}", kaiserreich_dienst::konten::totp(&geheimnis, schritt));
            let codes = fk::richte_zweifaktor_ein(&w.fern(), &s.daten, &s.sitzung, &s.anmeldung, &geheimnis, &totp(schritt), jetzt()).unwrap();
            let (a, b) = fk::hole_zurueck(&w.fern(), &d2, "bena", &codes[0], Some(&totp(schritt + 1)), NEU, K, jetzt()).unwrap();
            (a, b, Some(codes[1].clone()))
        };
        assert!(a2.schluessel.ist_gleich(&s.anmeldung.schluessel), "der Kontoschlüssel bleibt");
        let z2 = app(&w, &d2, "pc2");
        tritt_ein(&z2, &d2, a2.clone(), Some(&brief.sitzung), NEU, None);
        w.hole(&Spieler { daten: d2.clone(), sitzung: brief.sitzung, kennung: a2.konto.clone(), anmeldung: a2.clone() });
        gleiche_ab(&z2, jetzt()).unwrap().unwrap();
        schreibe(&d2, "n2", DANACH);
        gleiche_ab(&z2, jetzt()).unwrap().unwrap();
        assert_eq!(texte(&d2), vec![DANACH]);

        // Dort liegt eine verschlossene Kopie; das alte Passwort öffnet sie.
        let alte = lage(&z2).unwrap().alte_daten.expect("die App sagt es");
        assert!(alte.dateien == 1 && alte.oeffenbar, "{alte:?}");
        assert!(matches!(oeffne_alte_daten(&z2, "vertippt"), Err(Fehler::AltesPasswortFalsch)));
        assert!(matches!(oeffne_alte_daten(&z2, NEU), Err(Fehler::AltesPasswortFalsch)));
        assert!(lage(&z2).unwrap().alte_daten.is_some());

        // Der alte PC meldet sich mit dem neuen Passwort an.
        crate::schutzbefehle::vergiss_anmeldung(&z);
        let (a, brief) = fk::melde_an(&w.fern(), &s.daten, "bena", NEU, zweiter.as_deref(), K, jetzt()).unwrap();
        tritt_ein(&z, &s.daten, a, Some(&brief.sitzung), NEU, None);
        // Beide Geräte teilen sich hier einen Prozess und damit den
        // Schlüsselbund: Das Abmelden am einen schloss auch das andere zu.
        d2.schliesse_spielerordner_auf(&a2);
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        let alle = vec![PRIVAT, DANACH, "noch eine private"];
        assert_eq!(texte(&s.daten), alle, "auf dem alten PC verschwindet nichts");
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        assert_eq!(texte(&s.daten), alle);

        oeffne_alte_daten(&z2, ALT).unwrap();
        assert_eq!(lage(&z2).unwrap().alte_daten, None);
        assert_eq!(texte(&d2), alle, "die Kopie ist offen");
        gleiche_ab(&z2, jetzt()).unwrap().unwrap();
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        assert_eq!(texte(&s.daten), alle);
        assert_eq!(texte(&d2), alle);

        // Mit gemeinsamem Schlüssel gilt ein Löschen wieder auf beiden Geräten.
        let b = d2.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap();
        let mut e = b.lese_ecke(&nutzer(&d2)).unwrap();
        e.notizen.retain(|n| n.id != "n2");
        b.speichere_lese_ecke(&nutzer(&d2), e).unwrap();
        gleiche_ab(&z2, jetzt()).unwrap().unwrap();
        gleiche_ab(&z, jetzt()).unwrap().unwrap();
        assert_eq!(texte(&s.daten), vec![PRIVAT, "noch eine private"]);
        nichts_offen(&s.daten);
        nichts_offen(&d2);
    }
}

// ---------- Mehrere Geräte und mehrere Passwortwechsel ----------

const NEU3: &str = "bena Passwort 3";

/// Ein Gerät von Bena: sein Datenordner und seine App.
struct Pc {
    d: Datenordner,
    z: Zustand,
    name: &'static str,
}

impl Pc {
    fn tritt_ein(&self, w: &Welt, a: &Spieleranmeldung, sitzung: &str, passwort: &str) {
        tritt_ein(&self.z, &self.d, a.clone(), Some(sitzung), passwort, None);
        w.hole(&Spieler { daten: self.d.clone(), sitzung: sitzung.into(), kennung: a.konto.clone(), anmeldung: a.clone() });
    }

    fn melde_an(&self, w: &Welt, passwort: &str, zweiter: Option<&str>) {
        let (a, brief) = fk::melde_an(&w.fern(), &self.d, "bena", passwort, zweiter, K, jetzt()).unwrap();
        self.tritt_ein(w, &a, &brief.sitzung, passwort);
    }

    /// Die App startet neu und meldet sich gemerkt an, ohne Passwort.
    fn starte_neu(&mut self, w: &Welt) {
        let a = sperre(&self.z.spieler).clone().unwrap();
        self.z = app(w, &self.d, self.name);
        uebernimm_spieler(&self.z, a, None);
    }

    /// Alle Geräte teilen sich hier einen Prozess und damit den
    /// Schlüsselbund: Eine Anmeldung am einen schließt die anderen zu.
    fn offen(&self) {
        if let Some(a) = sperre(&self.z.spieler).as_ref() {
            self.d.schliesse_spielerordner_auf(a);
        }
    }

    fn schreibe(&self, id: &str, text: &str) {
        self.offen();
        schreibe(&self.d, id, text);
    }

    fn takt(&self) -> bool {
        self.offen();
        takt(&self.z)
    }

    fn gleiche_ab(&self) {
        self.offen();
        gleiche_ab(&self.z, jetzt()).unwrap().unwrap();
    }

    fn loesche(&self, id: &str) {
        self.offen();
        let b = self.d.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap();
        let mut e = b.lese_ecke(&nutzer(&self.d)).unwrap();
        e.notizen.retain(|n| n.id != id);
        b.speichere_lese_ecke(&nutzer(&self.d), e).unwrap();
        self.gleiche_ab();
    }

    fn texte(&self) -> Vec<String> {
        texte(&self.d)
    }

    fn kopien(&self) -> usize {
        std::fs::read_dir(self.d.wurzel.join("alte-daten/cloud")).map_or(0, |o| o.count())
    }
}

fn frischer_pc(w: &Welt, name: &'static str) -> Pc {
    let d = Datenordner::neu(w._tmp.path().join(format!("{name}-daten")));
    let z = app(w, &d, name);
    Pc { d, z, name }
}

/// PC 1 mit einer privaten Notiz, abgeglichen. Dazu eine Mailadresse.
fn erster_pc(w: &Welt) -> (Spieler, Pc) {
    let (s, z) = bena(w, true);
    fk::setze_email(&w.fern(), &s.sitzung, "bena@example.org").unwrap();
    let d = s.daten.clone();
    (s, Pc { d, z, name: "pc1" })
}

/// „Passwort vergessen“ mit dem Code aus der Mail.
fn reset_per_mail(w: &Welt, pc: &Pc, neues: &str) {
    fk::fordere_reset_an(&w.fern(), "bena").unwrap();
    let mail = std::fs::read_dir(w._tmp.path().join("briefkasten")).unwrap().flatten().next().unwrap().path();
    let mail = std::fs::read_to_string(mail).unwrap();
    let code = mail.lines().find_map(|z| z.strip_prefix("Dein Code: ")).unwrap();
    let (a, b) = fk::setze_zurueck(&w.fern(), &pc.d, "bena", code, None, neues, K, jetzt()).unwrap();
    pc.tritt_ein(w, &a, &b.sitzung, neues);
}

/// Alle schauen reihum nach, bis nichts mehr hochgeht. Danach bleibt es
/// ruhig, und es kommt keine Kopie mehr dazu.
fn wird_ruhig(pcs: &[&Pc]) {
    for _ in 0..3 {
        for pc in pcs {
            pc.takt();
        }
    }
    let kopien: Vec<usize> = pcs.iter().map(|p| p.kopien()).collect();
    for runde in 0..4 {
        for pc in pcs {
            assert!(!pc.takt(), "{} lädt in Runde {runde} wieder hoch", pc.name);
        }
    }
    assert_eq!(kopien, pcs.iter().map(|p| p.kopien()).collect::<Vec<_>>());
    assert!(kopien.iter().all(|k| *k <= 1), "{kopien:?}");
}

/// Drei Geräte, zwei Passwortwechsel. PC 3 kennt die Notiz „spaet“ nicht und
/// schreibt mit dem ersten Schlüssel weiter. Am alten PC bleibt sie trotzdem.
/// Der zweite Wechsel ist ein weiterer Reset oder ein gewöhnlicher auf PC 2,
/// dessen App vor dem Hochladen endet.
#[test]
fn drei_geraete_und_zwei_passwortwechsel_loeschen_keine_private_notiz() {
    for zweiter_reset in [true, false] {
        let w = starte();
        let (s, pc1) = erster_pc(&w);
        let mut pc3 = frischer_pc(&w, "pc3");
        pc3.melde_an(&w, ALT, None);
        pc3.gleiche_ab();
        assert_eq!(pc3.texte(), vec![PRIVAT]);
        pc1.schreibe("n3", "spaet");
        pc1.gleiche_ab();

        let mut pc2 = frischer_pc(&w, "pc2");
        reset_per_mail(&w, &pc2, NEU);
        pc2.gleiche_ab();
        pc2.schreibe("n2", DANACH);
        pc2.gleiche_ab();

        let sitzung = geraet::sitzung(&pc2.z, &pc2.d).unwrap();
        let mut codes = Vec::new();
        if zweiter_reset {
            // Zwischen zwei Mails liegen zehn Minuten. Der zweite Reset nimmt
            // deshalb einen Rückhol-Code; für die Notizen ist das dasselbe.
            let a2 = sperre(&pc2.z.spieler).clone().unwrap();
            let (geheimnis, _) = pc2.d.beginne_spieler_zweifaktor(&s.kennung).unwrap();
            let schritt = jetzt() / 30;
            let totp = |s| format!("{:06}", kaiserreich_dienst::konten::totp(&geheimnis, s));
            codes = fk::richte_zweifaktor_ein(&w.fern(), &pc2.d, &sitzung, &a2, &geheimnis, &totp(schritt), jetzt()).unwrap();
            let (a, b) = fk::hole_zurueck(&w.fern(), &pc3.d, "bena", &codes[0], Some(&totp(schritt + 1)), NEU3, K, jetzt()).unwrap();
            pc3.tritt_ein(&w, &a, &b.sitzung, NEU3);
        } else {
            fk::aendere_passwort(&w.fern(), &pc2.d, &sitzung, &s.kennung, "bena", NEU, NEU3, K).unwrap();
            aendere_nur_hier(&pc2.z, NEU, NEU3);
            pc3.melde_an(&w, NEU3, None);
        }
        let code = |i: usize| codes.get(i).map(String::as_str);
        pc3.gleiche_ab();
        assert_eq!(pc3.texte(), vec![PRIVAT]);

        pc1.melde_an(&w, NEU3, code(1));
        pc1.gleiche_ab();
        assert_eq!(pc1.texte(), vec![PRIVAT, "spaet"], "auf dem alten PC verschwindet nichts");

        // Danach einigen sich alle drei, und ein Löschen gilt wieder überall.
        if zweiter_reset {
            pc2.melde_an(&w, NEU3, code(2));
        } else {
            pc2.starte_neu(&w);
            pc2.melde_an(&w, NEU3, None);
        }
        pc3.starte_neu(&w);
        wird_ruhig(&[&pc2, &pc1, &pc3]);
        for pc in [&pc1, &pc2, &pc3] {
            assert_eq!(pc.texte(), vec![PRIVAT, DANACH, "spaet"], "{}", pc.name);
        }
        pc2.loesche("n3");
        wird_ruhig(&[&pc1, &pc3, &pc2]);
        for pc in [&pc1, &pc2, &pc3] {
            assert_eq!(pc.texte(), vec![PRIVAT, DANACH], "{}", pc.name);
            nichts_offen(&pc.d);
        }
    }
}

/// PC 2 hat nach dem Reset schon seinen neuen Schlüssel, aber die App endet
/// vor dem Hochladen. Derweil lädt PC 1 mit demselben Passwort seinen hoch.
#[test]
fn zwei_faecher_fuer_dasselbe_passwort_einigen_sich() {
    for mit_passwort in [true, false] {
        let w = starte();
        let (_, pc1) = erster_pc(&w);
        let mut pc2 = frischer_pc(&w, "pc2");
        reset_per_mail(&w, &pc2, NEU);
        lege_schluessel_bereit(&pc2.z);
        pc2.schreibe("n2", DANACH);

        pc1.melde_an(&w, NEU, None);
        pc1.gleiche_ab();
        pc2.starte_neu(&w);
        if !mit_passwort {
            // Ohne Passwort geht das Fach von PC 1 nicht auf. PC 2 lässt es
            // liegen, behält seine Notiz und sagt, dass sie nicht mitgeht.
            wird_ruhig(&[&pc2, &pc1]);
            assert_eq!(pc1.texte(), vec![PRIVAT]);
            assert_eq!(pc2.texte(), vec![DANACH]);
            assert!(!private_dabei(&pc2.z) && private_dabei(&pc1.z));
        }
        pc2.melde_an(&w, NEU, None);
        pc2.gleiche_ab();
        wird_ruhig(&[&pc1, &pc2]);
        for pc in [&pc1, &pc2] {
            assert_eq!(pc.texte(), vec![PRIVAT, DANACH], "{}", pc.name);
            assert!(private_dabei(&pc.z) && pc.kopien() == 0);
        }
        assert!(pc1.d.privatschluessel().unwrap().1 == pc2.d.privatschluessel().unwrap().1, "ein Fach für beide");
        pc1.loesche("n2");
        wird_ruhig(&[&pc2, &pc1]);
        assert_eq!(pc2.texte(), vec![PRIVAT]);
    }
}

/// Ein gewöhnlicher Passwortwechsel, der nicht mehr hochgeht: derselbe
/// Schlüssel, aber zwei Fächer dafür.
#[test]
fn zwei_faecher_fuer_denselben_schluessel_einigen_sich() {
    let w = starte();
    let (s, mut pc1) = erster_pc(&w);
    let pc2 = frischer_pc(&w, "pc2");
    pc2.melde_an(&w, ALT, None);
    pc2.gleiche_ab();
    fk::aendere_passwort(&w.fern(), &pc1.d, &s.sitzung, &s.kennung, "bena", ALT, NEU, K).unwrap();
    aendere_nur_hier(&pc1.z, ALT, NEU);
    pc2.melde_an(&w, NEU, None);
    pc2.schreibe("n2", DANACH);
    pc2.gleiche_ab();
    pc1.starte_neu(&w);
    wird_ruhig(&[&pc1, &pc2]);
    assert_eq!(pc1.texte(), vec![PRIVAT, DANACH]);
    let (p, f) = pc1.d.privatschluessel().unwrap();
    assert!(f.as_ref().unwrap().oeffne(NEU).unwrap().ist_gleich(&p));
    assert!(f == pc2.d.privatschluessel().unwrap().1);
    // Ein frisches Gerät bekommt mit dem neuen Passwort alles.
    let pc3 = frischer_pc(&w, "pc3");
    pc3.melde_an(&w, NEU, None);
    pc3.gleiche_ab();
    assert_eq!(pc3.texte(), vec![PRIVAT, DANACH]);
}

/// Ein Gerät mit 0.4.8 im selben Konto: Neues, Geändertes und Gelöschtes
/// kommt auf beiden Seiten an, auch nach einem Passwortwechsel.
#[test]
fn neben_einer_app_0_4_8_geht_keine_private_notiz_verloren() {
    let w = starte();
    let (s, pc1) = erster_pc(&w);
    let alt = frischer_pc(&w, "alt");
    alt.melde_an(&w, ALT, None);
    lege_schluessel_bereit(&alt.z);
    let hin_und_her = |erwartet: &[&str]| {
        for _ in 0..3 {
            alt.offen();
            takt_048(&alt.z);
            pc1.takt();
        }
        assert!(!takt_048(&alt.z) && !pc1.takt(), "es wird ruhig");
        assert_eq!(alt.texte(), erwartet);
        assert_eq!(pc1.texte(), erwartet);
    };
    hin_und_her(&[PRIVAT]);
    alt.schreibe("n2", DANACH);
    hin_und_her(&[PRIVAT, DANACH]);
    pc1.schreibe("n3", "spaet");
    pc1.gleiche_ab();
    hin_und_her(&[PRIVAT, DANACH, "spaet"]);
    pc1.loesche("n2");
    hin_und_her(&[PRIVAT, "spaet"]);
    alt.offen();
    let b = alt.d.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap();
    let mut e = b.lese_ecke(&nutzer(&alt.d)).unwrap();
    e.notizen.retain(|n| n.id != "n3");
    b.speichere_lese_ecke(&nutzer(&alt.d), e).unwrap();
    hin_und_her(&[PRIVAT]);
    // 0.4.8 behält sein Fach mit dem alten Passwort; der Schlüssel bleibt gleich.
    fk::aendere_passwort(&w.fern(), &pc1.d, &s.sitzung, &s.kennung, "bena", ALT, NEU, K).unwrap();
    aendere_nur_hier(&pc1.z, ALT, NEU);
    pc1.schreibe("n4", DANACH);
    pc1.gleiche_ab();
    hin_und_her(&[PRIVAT, DANACH]);
    assert_eq!(pc1.kopien(), 0);
}

/// Nach einem Reset behält eine App 0.4.8 ihr altes Fach und schreibt es
/// zurück. Das neue Gerät ersetzt es einmal und lässt es dann liegen.
#[test]
fn nach_einem_reset_gibt_es_mit_einer_app_0_4_8_kein_hin_und_her() {
    let w = starte();
    let (_, alt) = erster_pc(&w);
    let pc2 = frischer_pc(&w, "pc2");
    reset_per_mail(&w, &pc2, NEU);
    pc2.gleiche_ab();
    pc2.schreibe("n2", DANACH);
    pc2.gleiche_ab();
    // 0.4.8 meldet sich an, fragt aber nicht nach dem Fach in der Cloud.
    let (a, brief) = fk::melde_an(&w.fern(), &alt.d, "bena", NEU, None, K, jetzt()).unwrap();
    alt.tritt_ein(&w, &a, &brief.sitzung, NEU);
    for _ in 0..3 {
        alt.offen();
        takt_048(&alt.z);
        pc2.takt();
    }
    alt.offen();
    assert!(!takt_048(&alt.z) && !pc2.takt());
    assert_eq!((alt.texte(), pc2.texte()), (vec![PRIVAT.to_string()], vec![DANACH.to_string()]), "jeder behält seine");
    assert_eq!(pc2.kopien(), 1);
    // Aktualisiert und neu angemeldet, einigen sich beide.
    alt.melde_an(&w, NEU, None);
    wird_ruhig(&[&alt, &pc2]);
    pc2.melde_an(&w, NEU, None);
    wird_ruhig(&[&pc2, &alt]);
    assert_eq!(alt.texte(), vec![PRIVAT, DANACH]);
    assert_eq!(pc2.texte(), vec![PRIVAT, DANACH]);
}

/// Nur ein Pflicht-Update lässt „30 Tage angemeldet“ und die Sitzung stehen
/// (0.6.4). Mit der alten App geht es trotzdem nicht weiter.
#[test]
fn ein_pflicht_update_vergisst_die_gemerkte_anmeldung_nicht() {
    let w = starte();
    let s = w.spieler("bena");
    let z = app(&w, &s.daten, "pc1");
    let gemerkt = || {
        tritt_ein(&z, &s.daten, s.anmeldung.clone(), Some(&s.sitzung), ALT, None);
        geraet::merke_spieler(&z, &s.daten, &s.anmeldung).unwrap();
    };
    let da = || (geraet::sitzung(&z, &s.daten).is_some(), geraet::versuche_spieler(&z).is_some());
    for grund in [Fehler::Abgemeldet, Fehler::KontoGesperrt] {
        gemerkt();
        assert_eq!(da(), (true, true));
        beende_von_aussen(&z, &s.daten, &grund);
        assert_eq!(da(), (false, false), "{grund:?}");
        assert!(sperre(&z.spieler).is_none());
    }
    gemerkt();
    assert!(zu_alt(&z).is_none(), "diese Version darf");
    fk::gleiche_ab(&w.fern(), &w.spielleitung, &w.zugang, Some("99.0.0".into())).unwrap();
    beende_von_aussen(&z, &s.daten, &Fehler::UpdateNoetig { version: "99.0.0".into() });
    assert!(sperre(&z.spieler).is_none(), "abgemeldet ist er trotzdem");
    assert_eq!(da(), (true, true), "beides wartet auf die neue Version");
    assert!(matches!(zu_alt(&z), Some(Fehler::UpdateNoetig { version }) if version == "99.0.0"), "die alte kommt damit nicht hinein");
    assert_eq!(sperre(&z.pflicht_update).as_deref(), Some("99.0.0"));
    // Nach dem Update (hier: ausgesetzt) geht es ohne Passwort weiter.
    let mut aus = w.zugang.clone();
    aus.pflicht_aus = true;
    fk::gleiche_ab(&w.fern(), &w.spielleitung, &aus, Some("99.0.0".into())).unwrap();
    assert!(zu_alt(&z).is_none());
    assert_eq!(da(), (true, true));
}
