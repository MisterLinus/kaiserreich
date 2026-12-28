//! Die Wege für Spieler (`/spieler/…`) und für die Kontenverwaltung der
//! Spielleitung (`/admin/konten`, `/admin/mail`). Die Regeln stehen in
//! `konten.rs`; hier wird gelesen, gebremst, gespeichert und geantwortet.

use crate::konten::{Abgleich, Absage, Kontenbuch};
use crate::mail::{self, Mailzugang};
use crate::server::{Anfrage, Antwort, Lage, jetzt, koerper_nach};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::sync::MutexGuard;
use std::sync::atomic::Ordering;
use tokio::io::{AsyncRead, BufReader};

const KOERPER_HOECHSTENS: usize = 256 * 1024;

pub(crate) fn buch(lage: &Lage) -> MutexGuard<'_, Kontenbuch> {
    lage.buch.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn absage(a: Absage) -> Antwort {
    let mut wert = serde_json::json!({ "fehler": a.text(), "art": a.art() });
    match &a {
        Absage::Warten(s) => wert["sekunden"] = (*s).into(),
        Absage::Veraltet(v) => wert["mindestversion"] = v.clone().into(),
        _ => {}
    }
    Antwort::json(a.status(), &wert)
}

/// Schreibt in einen Puffer, aber nicht mehr als erlaubt.
struct Begrenzt(Vec<u8>);

impl std::io::Write for Begrenzt {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.0.len() + b.len() > KOERPER_HOECHSTENS {
            return Err(std::io::Error::other("zu groß"));
        }
        self.0.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

async fn json<T: DeserializeOwned>(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Result<T, Antwort> {
    let mut puffer = Begrenzt(Vec::new());
    if anfrage.kopf.contains_key("content-length") || anfrage.kopf.contains_key("transfer-encoding")
    {
        koerper_nach(anfrage, leser, &mut puffer)
            .await
            .map_err(|_| Antwort::fehler(413, "Die Anfrage ist zu groß oder unvollständig."))?;
    }
    if puffer.0.is_empty() {
        puffer.0 = b"{}".to_vec();
    }
    serde_json::from_slice(&puffer.0).map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))
}

/// Woher eine Anfrage kommt. Caddy davor schreibt es dazu.
fn anschluss(anfrage: &Anfrage) -> String {
    let ip = anfrage
        .kopf
        .get("x-forwarded-for")
        .and_then(|w| w.rsplit(',').next())
        .map(|w| w.trim().to_string())
        .filter(|w| !w.is_empty())
        .unwrap_or_else(|| "lokal".into());
    format!("ip:{ip}")
}

fn speichere(lage: &Lage, buch: &Kontenbuch) -> Result<(), Antwort> {
    buch.speichere(&lage.einstellungen.daten)
        .map_err(|f| Antwort::fehler(500, &format!("Die Konten ließen sich nicht speichern: {f}")))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Eingabe {
    name: String,
    pruefwert: String,
    neu: String,
    code: Option<String>,
    rueckhol: Option<String>,
    rueckhol_codes: Vec<String>,
    beweis: String,
    akte: String,
    geraet: String,
    vorgang: String,
    kennung: Option<String>,
    geheimnis: String,
    email: String,
}

/// Prüft die Bremse, führt aus und zählt Fehlversuche.
fn gebremst<T>(
    lage: &Lage,
    schluessel: &[String],
    tu: impl FnOnce(&mut Kontenbuch) -> Result<T, Absage>,
) -> Result<T, Antwort> {
    let t = jetzt();
    lage.bremse
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .pruefe(schluessel, t)
        .map_err(absage)?;
    let mut b = buch(lage);
    let ergebnis = tu(&mut b);
    let mut bremse = lage.bremse.lock().unwrap_or_else(|e| e.into_inner());
    match &ergebnis {
        Ok(_) => bremse.loese(schluessel),
        Err(a) if a.zaehlt() => bremse.zaehle(schluessel, t),
        Err(_) => {}
    }
    drop(bremse);
    // Auch ein verbrauchter Code der Authenticator-App ist eine Änderung.
    speichere(lage, &b)?;
    ergebnis.map_err(absage)
}

pub(crate) async fn spieler(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    if lage.buch_kaputt.load(Ordering::SeqCst) {
        return Antwort::fehler(500, "Die Kontendatei des Servers ist unlesbar.");
    }
    let version = anfrage
        .kopf
        .get("x-kaiserreich-version")
        .cloned()
        .unwrap_or_default();
    if let Err(a) = buch(lage).pruefe_version(&version) {
        return absage(a);
    }
    // Die Cloud (Schritt 12e) liest ihren Körper selbst: Er darf größer sein.
    // Schritt 12g: Feedback geht ebenso nur mit Sitzung.
    // Schritt 13: die Zähler für den Jahresrückblick auch.
    // Die Charakterbögen (0.6.4) ebenso.
    let boegen = anfrage.pfad == "/spieler/boegen" || anfrage.pfad.starts_with("/spieler/boegen/");
    let blogs = anfrage.pfad == "/spieler/blogs" || anfrage.pfad.starts_with("/spieler/blogs/");
    let warte = anfrage.pfad.strip_prefix("/spieler/warte/");
    if anfrage.pfad.starts_with("/spieler/cloud")
        || boegen
        || blogs
        || warte.is_some()
        || anfrage.pfad == "/spieler/feedback"
        || anfrage.pfad == "/spieler/zaehler"
        || anfrage.pfad == "/spieler/raetsel"
    {
        let sitzung = anfrage
            .kopf
            .get("authorization")
            .and_then(|w| w.strip_prefix("Sitzung "))
            .unwrap_or("");
        let kennung = {
            let mut b = buch(lage);
            match b.sitzung(sitzung, jetzt()) {
                Ok((i, _, kontakt)) => {
                    if kontakt && let Err(a) = speichere(lage, &b) {
                        return a;
                    }
                    b.konten[i].kennung.clone()
                }
                Err(a) => return absage(a),
            }
        };
        if let Some(ab) = warte {
            return lage.melder.antworte(&kennung, &anfrage.methode, ab).await;
        }
        if blogs {
            return crate::blogs::spieler(lage, &kennung, anfrage, leser).await;
        }
        // Was ein Spieler schreibt, geht seine anderen Geräte und die Spielleitung an (0.6.10).
        let melde = |a: Antwort| {
            if anfrage.methode != "GET" && a.gelungen() {
                lage.melder.melde([kennung.as_str(), crate::melder::SPIELLEITUNG]);
            }
            a
        };
        if anfrage.pfad == "/spieler/feedback" {
            return melde(crate::feedback::spieler(lage, &kennung, anfrage, leser).await);
        }
        if anfrage.pfad == "/spieler/zaehler" {
            return crate::zaehler::spieler(lage, &kennung, anfrage, leser).await;
        }
        if anfrage.pfad == "/spieler/raetsel" {
            return crate::raetsel::spieler(lage, &kennung, anfrage, leser).await;
        }
        if boegen {
            return melde(crate::boegen::spieler(lage, &kennung, anfrage, leser).await);
        }
        return melde(crate::cloud::spieler(lage, &kennung, anfrage, leser).await);
    }
    let eingabe: Eingabe = match anfrage.methode.as_str() {
        "GET" => Eingabe::default(),
        "POST" => match json(anfrage, leser).await {
            Ok(e) => e,
            Err(a) => return a,
        },
        _ => return Antwort::fehler(405, "So nicht."),
    };
    match weg(lage, anfrage, eingabe).await {
        Ok(a) | Err(a) => a,
    }
}

async fn weg(lage: &Lage, anfrage: &Anfrage, e: Eingabe) -> Result<Antwort, Antwort> {
    let t = jetzt();
    let ip = anschluss(anfrage);
    let mit_name = |name: &str| vec![ip.clone(), format!("name:{}", name.trim().to_lowercase())];
    let ok = |w: serde_json::Value| Antwort::json(200, &w);
    let pfad = anfrage.pfad.as_str();
    match (anfrage.methode.as_str(), pfad) {
        ("POST", "/spieler/salz") => {
            let salz = buch(lage).salz(&e.name);
            return Ok(ok(serde_json::json!({ "pruefsalz": salz })));
        }
        ("POST", "/spieler/anmelden") => {
            let brief = gebremst(lage, &mit_name(&e.name), |b| {
                b.melde_an(
                    &e.name,
                    &e.pruefwert,
                    e.code.as_deref(),
                    e.rueckhol.as_deref(),
                    &e.geraet,
                    t,
                )
            })?;
            crate::cloud::vermerke(lage, &brief.konto.kennung, "anmeldung", 1);
            return Ok(Antwort::json(200, &brief));
        }
        ("POST", "/spieler/einladung") => {
            let w = gebremst(lage, std::slice::from_ref(&ip), |b| {
                b.oeffne_einladung(&e.beweis, t)
            })?;
            return Ok(ok(w));
        }
        ("POST", "/spieler/einladung/annehmen") => {
            let brief = gebremst(lage, std::slice::from_ref(&ip), |b| {
                b.nimm_einladung_an(&e.beweis, &e.akte, &e.pruefwert, &e.geraet, t)
            })?;
            crate::cloud::vermerke(lage, &brief.konto.kennung, "anmeldung", 1);
            return Ok(Antwort::json(200, &brief));
        }
        ("POST", "/spieler/rueckhol") => {
            let w = gebremst(lage, &mit_name(&e.name), |b| {
                let mut v = lage.vorgaenge.lock().unwrap_or_else(|x| x.into_inner());
                b.beginne_rueckholung(&mut v, &e.name, &e.beweis, e.code.as_deref(), t)
            })?;
            return Ok(ok(w));
        }
        ("POST", "/spieler/rueckhol/abschliessen") => {
            let brief = gebremst(lage, std::slice::from_ref(&ip), |b| {
                let mut v = lage.vorgaenge.lock().unwrap_or_else(|x| x.into_inner());
                b.schliesse_rueckholung(&mut v, &e.vorgang, &e.akte, &e.pruefwert, &e.geraet, t)
            })?;
            return Ok(Antwort::json(200, &brief));
        }
        ("POST", "/spieler/reset/anfordern") => {
            // Jede Anfrage zählt: So lässt sich niemand mit Mails fluten.
            let schluessel = vec![format!("reset-{ip}")];
            {
                let mut bremse = lage.bremse.lock().unwrap_or_else(|x| x.into_inner());
                bremse.pruefe(&schluessel, t).map_err(absage)?;
                bremse.zaehle(&schluessel, t);
            }
            let brief = {
                let mut b = buch(lage);
                let m = b.fordere_reset_an(&e.name, t);
                if m.is_some() {
                    speichere(lage, &b)?;
                }
                m
            };
            if let Some(m) = brief {
                let wer = m.name.clone();
                let einst = lage.einstellungen.clone();
                let ergebnis = tokio::task::spawn_blocking(move || {
                    mail::sende(
                        &einst,
                        &m.an,
                        "Dein neues Passwort für Kaiserreich",
                        &resettext(&m.anzeigename, &m.name, &m.code),
                        jetzt(),
                    )
                })
                .await
                .unwrap_or_else(|f| Err(f.to_string()));
                if let Err(f) = ergebnis {
                    eprintln!("Reset-Mail für {wer} ging nicht raus: {f}");
                }
            }
            // Immer dieselbe Antwort, ob es das Konto gibt oder nicht.
            return Ok(ok(serde_json::json!({ "angefordert": true })));
        }
        ("POST", "/spieler/reset") => {
            let w = gebremst(lage, &mit_name(&e.name), |b| {
                let mut v = lage.vorgaenge.lock().unwrap_or_else(|x| x.into_inner());
                b.beginne_reset(&mut v, &e.name, &e.beweis, e.code.as_deref(), t)
            })?;
            return Ok(ok(w));
        }
        ("POST", "/spieler/reset/abschliessen") => {
            let brief = gebremst(lage, std::slice::from_ref(&ip), |b| {
                let mut v = lage.vorgaenge.lock().unwrap_or_else(|x| x.into_inner());
                b.schliesse_reset(&mut v, &e.vorgang, &e.akte, &e.pruefwert, &e.geraet, t)
            })?;
            return Ok(Antwort::json(200, &brief));
        }
        _ => {}
    }
    // Ab hier nur mit Sitzung.
    let sitzung = anfrage
        .kopf
        .get("authorization")
        .and_then(|w| w.strip_prefix("Sitzung "))
        .unwrap_or("")
        .to_string();
    let mut b = buch(lage);
    let (i, j, kontakt) = b.sitzung(&sitzung, t).map_err(absage)?;
    let kennung = b.konten[i].kennung.clone();
    if pfad.starts_with("/spieler/archiv/") && anfrage.methode == "GET" {
        if kontakt {
            speichere(lage, &b)?;
        }
        drop(b);
        let antwort = crate::spielerarchiv::spieler(lage, &kennung, pfad);
        // Den Bund holt die App nur, wenn es einen neuen Stand gibt (Schritt 12e: Feed).
        if pfad == "/spieler/archiv/bund" && matches!(antwort, Antwort::Strom { .. }) {
            crate::cloud::vermerke(lage, &kennung, "wiki", 1);
        }
        return Ok(antwort);
    }

    let konto_bremse = vec![format!("konto:{kennung}")];
    let gespeichert = |b: &Kontenbuch, w: serde_json::Value| -> Result<Antwort, Antwort> {
        speichere(lage, b)?;
        Ok(Antwort::json(200, &w))
    };
    let mit_bremse = |b: &mut Kontenbuch,
                      tu: &dyn Fn(&mut Kontenbuch) -> Result<(), Absage>|
     -> Result<(), Antwort> {
        let mut bremse = lage.bremse.lock().unwrap_or_else(|x| x.into_inner());
        bremse.pruefe(&konto_bremse, t).map_err(absage)?;
        let r = tu(b);
        match &r {
            Ok(_) => bremse.loese(&konto_bremse),
            Err(a) if a.zaehlt() => bremse.zaehle(&konto_bremse, t),
            Err(_) => {}
        }
        r.map_err(absage)
    };
    match (anfrage.methode.as_str(), pfad) {
        ("GET", "/spieler/ich") => {
            if kontakt {
                speichere(lage, &b)?;
            }
            let mut w = serde_json::to_value(b.ich(i)).unwrap_or_default();
            w["akte"] = b.akte_von(i).into();
            Ok(Antwort::json(200, &w))
        }
        ("GET", "/spieler/geraete") => {
            if kontakt {
                speichere(lage, &b)?;
            }
            Ok(Antwort::json(200, &b.geraete(i, j)))
        }
        ("POST", "/spieler/abmelden") => {
            let eigenes = b.konten[i].geraete[j].kennung.clone();
            b.melde_geraet_ab(i, j, Some(&eigenes)).map_err(absage)?;
            gespeichert(&b, serde_json::json!({ "abgemeldet": true }))
        }
        ("POST", "/spieler/geraete/umbenennen") => {
            b.benenne_geraet(i, e.kennung.as_deref().unwrap_or(""), &e.name)
                .map_err(absage)?;
            let w = serde_json::to_value(b.geraete(i, j)).unwrap_or_default();
            gespeichert(&b, w)
        }
        ("POST", "/spieler/geraete/abmelden") => {
            b.melde_geraet_ab(i, j, e.kennung.as_deref())
                .map_err(absage)?;
            // Wer sich selbst abmeldet, hat danach keine Geräteliste mehr.
            let w = match b.sitzung(&sitzung, t) {
                Ok((i, j, _)) => serde_json::to_value(b.geraete(i, j)).unwrap_or_default(),
                Err(_) => serde_json::json!([]),
            };
            gespeichert(&b, w)
        }
        ("POST", "/spieler/passwort") => {
            mit_bremse(&mut b, &|b| {
                b.aendere_passwort(i, &e.pruefwert, &e.neu, &e.akte)
            })?;
            gespeichert(&b, serde_json::json!({ "geaendert": true }))
        }
        ("POST", "/spieler/zweifaktor") => {
            b.richte_zweifaktor_ein(
                i,
                &e.geheimnis,
                e.code.as_deref().unwrap_or(""),
                &e.rueckhol_codes,
                &e.akte,
                t,
            )
            .map_err(absage)?;
            let w = serde_json::to_value(b.ich(i)).unwrap_or_default();
            gespeichert(&b, w)
        }
        ("POST", "/spieler/zweifaktor/entfernen") => {
            mit_bremse(&mut b, &|b| b.entferne_zweifaktor(i, &e.pruefwert, &e.akte))?;
            let w = serde_json::to_value(b.ich(i)).unwrap_or_default();
            gespeichert(&b, w)
        }
        ("POST", "/spieler/email") => {
            b.setze_email(i, &e.email).map_err(absage)?;
            let w = serde_json::to_value(b.ich(i)).unwrap_or_default();
            gespeichert(&b, w)
        }
        _ => Err(Antwort::fehler(404, "Gibt es nicht.")),
    }
}

fn resettext(anzeigename: &str, name: &str, code: &str) -> String {
    format!(
        "Hallo {anzeigename},\n\nfür dein Kaiserreich-Konto „{name}“ wurde ein neues Passwort angefordert.\n\nDein Code: {code}\n\nGib ihn in der App unter „Passwort vergessen“ ein und lege ein neues Passwort fest. Der Code gilt eine Stunde und nur einmal.\n\nWarst du das nicht? Dann ignoriere diese Mail einfach. Dein Passwort bleibt, wie es ist.\n"
    )
}

#[derive(Deserialize)]
struct Probe {
    an: String,
}

pub(crate) async fn admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let e = &lage.einstellungen;
    let stand = |b: &Kontenbuch| {
        Antwort::json(
            200,
            &serde_json::json!({ "konten": b.kontenstand(jetzt()), "mindestversion": b.mindestversion, "kennt_geloeschte": true }),
        )
    };
    match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("GET", "/admin/konten") => stand(&buch(lage)),
        ("PUT", "/admin/konten") => {
            if lage.buch_kaputt.load(Ordering::SeqCst) {
                return Antwort::fehler(500, "Die Kontendatei des Servers ist unlesbar.");
            }
            let abgleich: Abgleich = match json(anfrage, leser).await {
                Ok(a) => a,
                Err(a) => return a,
            };
            let mut b = buch(lage);
            if let Err(a) = b.gleiche_ab(abgleich, jetzt()) {
                return absage(a);
            }
            if let Err(a) = speichere(lage, &b) {
                return a;
            }
            stand(&b)
        }
        ("GET", "/admin/mail") => Antwort::json(200, &mail::stand(e)),
        ("PUT", "/admin/mail") => {
            let z: Mailzugang = match json(anfrage, leser).await {
                Ok(z) => z,
                Err(a) => return a,
            };
            if let Err(t) = z.pruefe() {
                return Antwort::fehler(400, &t);
            }
            match mail::speichere(e, &z) {
                Ok(()) => Antwort::json(200, &mail::stand(e)),
                Err(f) => Antwort::fehler(500, &f.to_string()),
            }
        }
        ("POST", "/admin/mail/probe") => {
            let p: Probe = match json(anfrage, leser).await {
                Ok(p) => p,
                Err(a) => return a,
            };
            let einst = e.clone();
            let ergebnis = tokio::task::spawn_blocking(move || {
                mail::sende(
                    &einst,
                    &p.an,
                    "Probe von Kaiserreich",
                    "Diese Mail kommt von deinem Kaiserreich-Server. Der Mailversand klappt.\n",
                    jetzt(),
                )
            })
            .await
            .unwrap_or_else(|f| Err(f.to_string()));
            match ergebnis {
                Ok(()) => Antwort::json(200, &serde_json::json!({ "gesendet": true })),
                Err(t) => Antwort::fehler(502, &t),
            }
        }
        _ => Antwort::fehler(404, "Gibt es nicht."),
    }
}
