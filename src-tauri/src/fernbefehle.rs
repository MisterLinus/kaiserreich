//! Befehle für Spielerkonten über den Server (Schritt 12b). Der Weg zum
//! Dienst steht in `fernkonten.rs`; hier hängen Zustand, Ereignisse und die
//! Wache im Hintergrund daran.
//!
//! Für einen Spieler mit `spielerzugang.toml` im Datenordner gehen
//! Anmeldung, Passwort, Zwei-Faktor und E-Mail über den Server. Ist der
//! Server nicht erreichbar, meldet er sich wie bisher nur hier an.

use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::fernkonto::{self, PRUEFKOSTEN};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::konten::{Eigenes, Spieleranmeldung, Startbrief};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::fernkonten::{self as fk, Einladungsblick, Fern, Geraet, Mailstand, Serverkonten};
use crate::kontenbefehle::{Spielerantwort, nach_anmeldung};
use crate::schutzbefehle::{melde_schutz, pruefe_wartezeit, zaehle};
use crate::{Zustand, geraet, melde, sperre};

fn jetzt() -> u64 {
    geraet::jetzt()
}

fn blockierend<T: Send + 'static>(
    app: &AppHandle,
    arbeit: impl FnOnce(&Zustand) -> Result<T, Fehler> + Send + 'static,
) -> impl std::future::Future<Output = Result<T, Fehler>> {
    let app = app.clone();
    async move {
        tauri::async_runtime::spawn_blocking(move || arbeit(&app.state::<Zustand>()))
            .await
            .map_err(|e| Fehler::Dienst {
                grund: e.to_string(),
            })?
    }
}

// ---------- Spielleitung ----------

fn als_spielleitung(zustand: &Zustand) -> Result<Datenordner, Fehler> {
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::NurSpielleitung);
    }
    zustand.datenordner()
}

/// Was Spieler mindestens brauchen. Fragt GitHub höchstens alle sechs
/// Stunden; ohne Antwort bleibt der Wert auf dem Server, wie er ist.
fn mindestversion() -> Option<String> {
    // Tests fragen niemanden außerhalb dieses PCs.
    if cfg!(test) {
        return None;
    }
    type Merk = Mutex<Option<(Instant, Option<String>)>>;
    static MERK: OnceLock<Merk> = OnceLock::new();
    let merk = MERK.get_or_init(|| Mutex::new(None));
    if let Some((wann, wert)) = sperre(merk).as_ref()
        && wann.elapsed() < Duration::from_secs(6 * 60 * 60)
    {
        return wert.clone();
    }
    use kaiserreich_kern::update::{self, Quelle};
    let woher = crate::netz::adressen();
    let wert = crate::netz::Github::neu(&woher)
        .neueste()
        .ok()
        .flatten()
        .and_then(|a| update::veroeffentlichte_version(&a))
        .and_then(|v| update::mindestversion(kaiserreich_kern::APP_VERSION, &v));
    if wert.is_some() {
        *sperre(merk) = Some((Instant::now(), wert.clone()));
    }
    wert
}

/// Schickt die Konten zum Server, falls ein Zugang eingerichtet ist. Nur von
/// einem Gerät auf dem Stand der anderen: Sonst kämen alte Angaben hinauf,
/// etwa ein Konto ohne seine Sperre. Bis dahin [`Fehler::GeraeteZuerst`]; der
/// Abgleich der Geräte schickt sie, sobald er gelungen ist. Umgekehrt geht
/// nur hinauf, was die anderen Geräte schon bekommen können.
pub(crate) fn gleiche_konten_ab(zustand: &Zustand) -> Result<Option<Serverkonten>, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let Some(zugang) = daten.dienstzugang()? else {
        return Ok(None);
    };
    let mut fassung = crate::geraetebefehle::bringe_auf_stand(zustand)?;
    let mindestversion = mindestversion();
    for _ in 0..3 {
        // Was ab jetzt geändert wird, merkt ein neues Senden vor.
        zustand.abgleich_noetig.store(false, Ordering::SeqCst);
        let ergebnis = (|| {
            // Fehlt einem Konto das Reset-Fach, entsteht es hier und wird gespeichert.
            let liste = {
                let _schreiben = sperre(&zustand.schreibsperre);
                fk::kontenliste(&daten)?
            };
            // Erst muss genau dieser Stand bei den Geräten sein. Kam dabei
            // etwas von einem anderen dazu, wird neu gelesen.
            let danach = crate::geraetebefehle::bringe_auf_stand(zustand)?;
            if std::mem::replace(&mut fassung, danach) != danach {
                return Ok(None);
            }
            fk::sende_konten(&Fern::neu(&zugang.adresse), &zugang, &liste, mindestversion.clone()).map(Some)
        })();
        match ergebnis {
            Ok(Some(stand)) => {
                *sperre(&zustand.letzter_abgleich) = Some(Instant::now());
                return Ok(Some(stand));
            }
            Ok(None) => zustand.abgleich_noetig.store(true, Ordering::SeqCst),
            Err(f) => {
                zustand.abgleich_noetig.store(true, Ordering::SeqCst);
                return Err(f);
            }
        }
    }
    Err(Fehler::GeraeteZuerst)
}

/// Für die Wache im Hintergrund: abgleichen, wenn sich etwas geändert hat
/// oder es zehn Minuten her ist.
pub(crate) fn gleiche_ab_falls_noetig(app: &AppHandle) {
    let zustand = app.state::<Zustand>();
    let faellig = zustand.abgleich_noetig.load(Ordering::SeqCst)
        || sperre(&zustand.letzter_abgleich)
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(10 * 60));
    if faellig && let Ok(Some(stand)) = gleiche_konten_ab(&zustand) {
        melde(app, "serverkonten", "app", stand);
    }
}

/// Ein Startbrief mit dem Link, den die Spielleitung weitergibt.
#[derive(Serialize)]
pub(crate) struct Einladungsbrief {
    #[serde(flatten)]
    pub brief: Startbrief,
    pub link: Option<String>,
    /// Ob der Server die Einladung schon kennt.
    pub auf_server: bool,
}

/// So lange wartet ein neuer Einladungslink darauf, dass der Server ihn
/// kennt. Danach geht es im Hintergrund weiter.
const LINKFRIST: Duration = Duration::from_secs(20);

pub(crate) fn mit_link(app: &AppHandle, brief: Startbrief) -> Einladungsbrief {
    let zustand = app.state::<Zustand>();
    zustand.abgleich_noetig.store(true, Ordering::SeqCst);
    let adresse = zustand
        .datenordner()
        .ok()
        .and_then(|d| d.dienstzugang().ok().flatten())
        .map(|z| z.adresse);
    let auf_server = adresse.is_some() && {
        // Vorher gleichen sich die Geräte ab. Das kann dauern, wenn gerade
        // Großes unterwegs ist.
        let (tx, rx) = std::sync::mpsc::channel();
        let app = app.clone();
        std::thread::spawn(move || {
            let ergebnis = gleiche_konten_ab(&app.state::<Zustand>());
            let _ = tx.send(matches!(ergebnis, Ok(Some(_))));
            if let Ok(Some(stand)) = ergebnis {
                melde(&app, "serverkonten", "app", stand);
            }
        });
        rx.recv_timeout(LINKFRIST).unwrap_or(false)
    };
    Einladungsbrief {
        link: adresse.map(|a| format!("{a}/einladung#{}", brief.startkennwort)),
        brief,
        auf_server,
    }
}

#[tauri::command]
pub(crate) async fn konto_einladen(
    app: AppHandle,
    konto: Kennung,
) -> Result<Einladungsbrief, Fehler> {
    let a = app.clone();
    blockierend(&app, move |z| {
        let brief = {
            let _schreiben = sperre(&z.schreibsperre);
            als_spielleitung(z)?.neue_einladung(&konto, jetzt())?
        };
        Ok(mit_link(&a, brief))
    })
    .await
}

#[tauri::command]
pub(crate) async fn dienst_konten(app: AppHandle) -> Result<Option<Serverkonten>, Fehler> {
    blockierend(&app, |z| {
        let daten = als_spielleitung(z)?;
        match daten.dienstzugang()? {
            Some(zugang) => fk::serverkonten(&Fern::neu(&zugang.adresse), &zugang).map(Some),
            None => Ok(None),
        }
    })
    .await
}

#[tauri::command]
pub(crate) async fn dienst_konten_abgleichen(
    app: AppHandle,
) -> Result<Option<Serverkonten>, Fehler> {
    blockierend(&app, gleiche_konten_ab).await
}

/// Löscht ein Konto, das es nur noch auf dem Server gibt (0.4.9), etwa nach
/// dem Zurückspielen einer älteren Sicherung. Geht erst hinauf, wenn dieses
/// Gerät auf dem Stand ist; bis dahin ist es vorgemerkt.
#[tauri::command]
pub(crate) async fn dienst_konto_loeschen(
    app: AppHandle,
    konto: Kennung,
) -> Result<Option<Serverkonten>, Fehler> {
    blockierend(&app, move |z| {
        crate::geraetebefehle::pruefe_auf_stand(z)?;
        {
            let _schreiben = sperre(&z.schreibsperre);
            als_spielleitung(z)?.loesche_serverkonto(&konto)?;
        }
        z.abgleich_noetig.store(true, Ordering::SeqCst);
        gleiche_konten_ab(z)
    })
    .await
}

/// Pflicht-Update ein- oder ausschalten.
#[tauri::command]
pub(crate) async fn dienst_pflicht(
    app: AppHandle,
    an: bool,
) -> Result<Option<Serverkonten>, Fehler> {
    let griff = app.clone();
    blockierend(&app, move |z| {
        let daten = als_spielleitung(z)?;
        let mut zugang = daten.dienstzugang()?.ok_or(Fehler::DienstFehlt)?;
        zugang.pflicht_aus = !an;
        {
            let _schreiben = sperre(&z.schreibsperre);
            daten.speichere_dienstzugang(&zugang)?;
        }
        // Der Schalter steht an zwei Stellen und zeigt überall dasselbe.
        melde(&griff, "pflicht", "app", an);
        z.abgleich_noetig.store(true, Ordering::SeqCst);
        gleiche_konten_ab(z)
    })
    .await
}

#[tauri::command]
pub(crate) async fn dienst_mail(app: AppHandle) -> Result<Mailstand, Fehler> {
    blockierend(&app, |z| {
        let zugang = als_spielleitung(z)?
            .dienstzugang()?
            .ok_or(Fehler::DienstFehlt)?;
        fk::mailstand(&Fern::neu(&zugang.adresse), &zugang)
    })
    .await
}

#[tauri::command]
pub(crate) async fn dienst_mail_speichern(
    app: AppHandle,
    host: String,
    port: u16,
    benutzer: String,
    absender: String,
    token: String,
) -> Result<Mailstand, Fehler> {
    blockierend(&app, move |z| {
        let zugang = als_spielleitung(z)?
            .dienstzugang()?
            .ok_or(Fehler::DienstFehlt)?;
        fk::speichere_mail(
            &Fern::neu(&zugang.adresse),
            &zugang,
            &host,
            port,
            &benutzer,
            &absender,
            &token,
        )
    })
    .await
}

#[tauri::command]
pub(crate) async fn dienst_mail_probe(app: AppHandle, an: String) -> Result<(), Fehler> {
    blockierend(&app, move |z| {
        let zugang = als_spielleitung(z)?
            .dienstzugang()?
            .ok_or(Fehler::DienstFehlt)?;
        fk::probemail(&Fern::neu(&zugang.adresse), &zugang, &an)
    })
    .await
}

// ---------- Spieler ----------

/// Ob dieser Datenordner zu einem Server gehört.
#[derive(Serialize, Clone)]
pub(crate) struct Spielerserver {
    adresse: String,
    name: String,
}

#[tauri::command]
pub(crate) fn spieler_server(zustand: State<'_, Zustand>) -> Option<Spielerserver> {
    let z = zustand.datenordner_offen().ok()?.spielerzugang()?;
    Some(Spielerserver {
        adresse: z.adresse,
        name: z.name,
    })
}

fn sitzung_von(zustand: &Zustand, daten: &Datenordner) -> Option<(Fern, String)> {
    let z = daten.spielerzugang()?;
    let s = geraet::sitzung(zustand, daten)?;
    Some((Fern::neu(&z.adresse), s))
}

fn angemeldeter(zustand: &Zustand) -> Result<Spieleranmeldung, Fehler> {
    sperre(&zustand.spieler).clone().ok_or(Fehler::Gesperrt)
}

/// Nach einer Anmeldung über den Server: hereinlassen und die Sitzung merken.
/// `altes` ist das Passwort von vor einem Zwangs-Reset.
#[allow(clippy::too_many_arguments)]
fn hinein(
    app: &AppHandle,
    zustand: &Zustand,
    daten: &Datenordner,
    anmeldung: Spieleranmeldung,
    sitzung: &str,
    merken: bool,
    passwort: &str,
    altes: Option<&str>,
) -> Spielerantwort {
    *sperre(&zustand.pflicht_update) = None;
    // Der Abgleich der Cloud wartet, bis er das Passwort kennt.
    let cloud = sperre(&zustand.cloudsperre);
    let konto = anmeldung.konto.clone();
    let antwort = nach_anmeldung(app, zustand, daten, anmeldung, merken, altes);
    crate::cloudbefehle::merke_passwort(zustand, &konto, passwort, altes);
    drop(cloud);
    let _ = geraet::lege_sitzung_ab(zustand, daten, sitzung);
    // Gleich nach der Anmeldung den neuen Wiki-Stand holen (Schritt 12c).
    crate::archivbefehle::gleiche_wiki_ab_im_hintergrund(app);
    // Die persönliche Cloud (Schritt 12e): Der nächste Abgleich legt erst den
    // Schlüssel für „Nur für mich“ bereit.
    crate::cloudbefehle::vormerken(zustand);
    antwort
}

fn merke_update(zustand: &Zustand, fehler: &Fehler) {
    if let Fehler::UpdateNoetig { version } = fehler {
        *sperre(&zustand.pflicht_update) = Some(version.clone());
    }
}

/// Liest den Code (oder den ganzen Link) und fragt den Server, wem die
/// Einladung gehört.
#[tauri::command]
pub(crate) async fn spieler_einladung_pruefen(
    app: AppHandle,
    eingabe: String,
) -> Result<serde_json::Value, Fehler> {
    blockierend(&app, move |z| {
        pruefe_wartezeit(z)?;
        let (adresse, code) = fernkonto::lies_einladung(&eingabe);
        let adresse = adresse.unwrap_or_else(|| crate::testversion::SERVER.to_string());
        let fern = Fern::neu(&adresse);
        let blick = fk::oeffne_einladung(&fern, &code, jetzt()).inspect_err(|f| merke_update(z, f));
        let blick = zaehle(z, blick)?;
        let antwort = serde_json::json!({ "name": blick.name, "anzeigename": blick.anzeigename });
        *sperre(&z.einladung) = Some((adresse, code, blick));
        Ok(antwort)
    })
    .await
}

#[tauri::command]
pub(crate) async fn spieler_einladung_annehmen(
    app: AppHandle,
    neues: String,
    altes: Option<String>,
) -> Result<Spielerantwort, Fehler> {
    let griff = app.clone();
    blockierend(&app, move |z| {
        let (adresse, code, blick): (String, String, Einladungsblick) =
            sperre(&z.einladung).clone().ok_or(Fehler::CodeAbgelaufen)?;
        let daten = z.datenordner_offen()?;
        if daten.wurzel.join("schutz.toml").is_file()
            || daten.wurzel.join(kaiserreich_kern::konten::DATEI).is_file()
        {
            return Err(Fehler::KeinSpielerordner(daten.wurzel.clone()));
        }
        // Ein falsches altes Passwort zählt wie jeder Fehlversuch.
        zaehle(z, fk::pruefe_einladung(&daten, &blick, altes.as_deref()))?;
        let (anmeldung, brief) = fk::nimm_einladung_an(
            &Fern::neu(&adresse),
            &daten,
            &code,
            &blick,
            &neues,
            PRUEFKOSTEN,
            jetzt(),
        )?;
        *sperre(&z.einladung) = None;
        Ok(hinein(&griff, z, &daten, anmeldung, &brief.sitzung, false, &neues, altes.as_deref()))
    })
    .await
}

/// Anmeldung eines Spielers über den Server. Liefert `None`, wenn dieser
/// Datenordner zu keinem Server gehört oder der Server nicht erreichbar ist;
/// dann meldet sich der Spieler wie bisher nur hier an.
pub(crate) fn melde_ueber_server_an(
    app: &AppHandle,
    zustand: &Zustand,
    daten: &Datenordner,
    name: &str,
    passwort: &str,
    code: Option<&str>,
    merken: bool,
) -> Option<Result<Spielerantwort, Fehler>> {
    let z = daten.spielerzugang()?;
    let fern = Fern::neu(&z.adresse);
    match fk::melde_an(&fern, daten, name, passwort, code, PRUEFKOSTEN, jetzt()) {
        Ok((anmeldung, brief)) => Some(Ok(hinein(
            app,
            zustand,
            daten,
            anmeldung,
            &brief.sitzung,
            merken,
            passwort,
            None,
        ))),
        Err(Fehler::ServerWeg { .. }) => None,
        Err(f) => {
            merke_update(zustand, &f);
            Some(Err(f))
        }
    }
}

/// Passwort vergessen mit Rückhol-Code über den Server; `None`, wenn dieser
/// Datenordner zu keinem Server gehört.
pub(crate) fn hole_ueber_server_zurueck(
    app: &AppHandle,
    zustand: &Zustand,
    daten: &Datenordner,
    name: &str,
    rueckholcode: &str,
    code: Option<&str>,
    neues: &str,
) -> Option<Result<Spielerantwort, Fehler>> {
    let z = daten.spielerzugang()?;
    match fk::hole_zurueck(
        &Fern::neu(&z.adresse),
        daten,
        name,
        rueckholcode,
        code,
        neues,
        PRUEFKOSTEN,
        jetzt(),
    ) {
        Ok((anmeldung, brief)) => Some(Ok(hinein(
            app,
            zustand,
            daten,
            anmeldung,
            &brief.sitzung,
            false,
            neues,
            None,
        ))),
        // Nur auf diesem PC gälte das neue Passwort bis zur nächsten
        // Verbindung, dann wieder das alte.
        Err(f) => Some(Err(f)),
    }
}

#[tauri::command]
pub(crate) async fn spieler_reset_anfordern(app: AppHandle, name: String) -> Result<(), Fehler> {
    blockierend(&app, move |z| {
        let daten = z.datenordner_offen()?;
        let zugang = daten.spielerzugang().ok_or(Fehler::DienstFehlt)?;
        fk::fordere_reset_an(&Fern::neu(&zugang.adresse), &name)
    })
    .await
}

#[tauri::command]
pub(crate) async fn spieler_reset(
    app: AppHandle,
    name: String,
    mailcode: String,
    code: Option<String>,
    neues: String,
) -> Result<Spielerantwort, Fehler> {
    let griff = app.clone();
    blockierend(&app, move |z| {
        pruefe_wartezeit(z)?;
        let daten = z.datenordner_offen()?;
        let zugang = daten.spielerzugang().ok_or(Fehler::DienstFehlt)?;
        let ergebnis = fk::setze_zurueck(
            &Fern::neu(&zugang.adresse),
            &daten,
            &name,
            &mailcode,
            code.as_deref(),
            &neues,
            PRUEFKOSTEN,
            jetzt(),
        );
        let (anmeldung, brief) = zaehle(z, ergebnis)?;
        Ok(hinein(&griff, z, &daten, anmeldung, &brief.sitzung, false, &neues, None))
    })
    .await
}

#[tauri::command]
pub(crate) async fn spieler_geraete(app: AppHandle) -> Result<Vec<Geraet>, Fehler> {
    blockierend(&app, |z| {
        angemeldeter(z)?;
        let daten = z.datenordner()?;
        let (fern, s) = sitzung_von(z, &daten).ok_or(Fehler::DienstFehlt)?;
        fk::geraete(&fern, &s)
    })
    .await
}

#[tauri::command]
pub(crate) async fn spieler_geraet_umbenennen(
    app: AppHandle,
    kennung: String,
    name: String,
) -> Result<Vec<Geraet>, Fehler> {
    blockierend(&app, move |z| {
        angemeldeter(z)?;
        let daten = z.datenordner()?;
        let (fern, s) = sitzung_von(z, &daten).ok_or(Fehler::DienstFehlt)?;
        fk::benenne_geraet(&fern, &s, &kennung, &name)
    })
    .await
}

/// Meldet ein Gerät ab; ohne Kennung alle anderen („Überall abmelden“).
#[tauri::command]
pub(crate) async fn spieler_geraete_abmelden(
    app: AppHandle,
    kennung: Option<String>,
) -> Result<Vec<Geraet>, Fehler> {
    blockierend(&app, move |z| {
        angemeldeter(z)?;
        let daten = z.datenordner()?;
        let (fern, s) = sitzung_von(z, &daten).ok_or(Fehler::DienstFehlt)?;
        fk::melde_geraete_ab(&fern, &s, kennung.as_deref())
    })
    .await
}

/// Ob dieser Datenordner zu einem Server gehört, die Anmeldung aber nur auf
/// diesem PC gilt, weil der Server beim Anmelden nicht erreichbar war.
fn ist_nur_hier(zustand: &Zustand) -> bool {
    sperre(&zustand.spieler).is_some()
        && zustand
            .datenordner()
            .is_ok_and(|d| d.spielerzugang().is_some() && geraet::sitzung(zustand, &d).is_none())
}

/// Vor jeder Änderung am Konto: Ohne Sitzung beim Server gälte sie nur hier
/// und ginge bei der nächsten Anmeldung verloren.
pub(crate) fn pruefe_sitzung(zustand: &Zustand) -> Result<(), Fehler> {
    if ist_nur_hier(zustand) { Err(Fehler::ServerAnmeldungNoetig) } else { Ok(()) }
}

/// Was ein Spieler über seine Anmeldung und seinen Ordner wissen sollte.
#[derive(Debug, Serialize)]
pub(crate) struct Spielerlage {
    /// Nur auf diesem PC angemeldet, obwohl es einen Server gibt.
    nur_hier: bool,
    /// Dabei wahr, sobald der Server wieder antwortet.
    server_da: bool,
    /// Eigenes, das mit einem früheren Passwort verschlossen beiseiteliegt.
    alte_daten: Option<kaiserreich_kern::kontowechsel::AlteDaten>,
}

fn lage(zustand: &Zustand) -> Result<Spielerlage, Fehler> {
    angemeldeter(zustand)?;
    let nur_hier = ist_nur_hier(zustand);
    Ok(Spielerlage {
        nur_hier,
        server_da: nur_hier && zustand.server_wieder.load(Ordering::SeqCst),
        alte_daten: zustand.datenordner()?.alte_daten(),
    })
}

#[tauri::command]
pub(crate) fn spieler_lage(zustand: State<'_, Zustand>) -> Result<Spielerlage, Fehler> {
    lage(&zustand)
}

/// Öffnet mit dem alten Passwort, was nach einem neuen Kontoschlüssel
/// beiseiteliegt, und führt es mit dem Heutigen zusammen.
#[tauri::command]
pub(crate) async fn spieler_alte_daten_oeffnen(app: AppHandle, altes: String) -> Result<Spielerlage, Fehler> {
    let griff = app.clone();
    blockierend(&app, move |z| {
        pruefe_wartezeit(z)?;
        oeffne_alte_daten(z, &altes)?;
        let bereiche: Vec<String> = z
            .datenordner()?
            .arbeitsbereiche()?
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .map(|b| b.angaben.id.to_string())
            .collect();
        melde(&griff, "arbeitsbereiche", "app", ());
        melde(&griff, "leseecken", "app", bereiche);
        lage(z)
    })
    .await
}

fn oeffne_alte_daten(zustand: &Zustand, altes: &str) -> Result<(), Fehler> {
    angemeldeter(zustand)?;
    let daten = zustand.datenordner()?;
    let wache = crate::geraetebefehle::wache(zustand);
    let _cloud = sperre(&zustand.cloudsperre);
    let ergebnis = wache.unter(|| daten.oeffne_alte_daten(altes))?;
    zaehle(zustand, ergebnis.map_err(|f| if matches!(f, Fehler::FalschesPasswort) { Fehler::AltesPasswortFalsch } else { f }))?;
    crate::cloudbefehle::vormerken(zustand);
    Ok(())
}

/// Die Befehle für das eigene Konto (Schritt 8) gehen über den Server,
/// wenn dieser Datenordner zu einem gehört. Liefert `None` sonst.
pub(crate) fn mit_server(
    zustand: &Zustand,
) -> Option<(Datenordner, Fern, String, Spieleranmeldung)> {
    let a = sperre(&zustand.spieler).clone()?;
    let daten = zustand.datenordner().ok()?;
    let (fern, s) = sitzung_von(zustand, &daten)?;
    Some((daten, fern, s, a))
}

pub(crate) fn passwort_ueber_server(
    zustand: &Zustand,
    altes: &str,
    neues: &str,
) -> Option<Result<(), Fehler>> {
    let (daten, fern, s, a) = mit_server(zustand)?;
    let ergebnis = fk::aendere_passwort(
        &fern,
        &daten,
        &s,
        &a.konto,
        &a.name,
        altes,
        neues,
        PRUEFKOSTEN,
    );
    if ergebnis.is_ok() {
        // „Nur für mich“ in der Cloud öffnet ab jetzt das neue Passwort (Schritt 12e).
        crate::cloudbefehle::neues_passwort(zustand, altes, neues, PRUEFKOSTEN);
    }
    Some(ergebnis)
}

pub(crate) fn zweifaktor_ueber_server(
    zustand: &Zustand,
    geheimnis: &[u8],
    code: &str,
) -> Option<Result<Vec<String>, Fehler>> {
    let (daten, fern, s, a) = mit_server(zustand)?;
    Some(fk::richte_zweifaktor_ein(
        &fern,
        &daten,
        &s,
        &a,
        geheimnis,
        code,
        jetzt(),
    ))
}

pub(crate) fn zweifaktor_weg_ueber_server(
    zustand: &Zustand,
    passwort: &str,
) -> Option<Result<Eigenes, Fehler>> {
    let (daten, fern, s, a) = mit_server(zustand)?;
    Some(
        fk::entferne_zweifaktor(&fern, &daten, &s, &a.konto, &a.name, passwort, PRUEFKOSTEN)
            .and_then(|_| daten.eigenes_konto(&a.konto)),
    )
}

pub(crate) fn email_ueber_server(zustand: &Zustand, email: &str) -> Option<Result<(), Fehler>> {
    let (_, fern, s, _) = mit_server(zustand)?;
    Some(fk::setze_email(&fern, &s, email).map(|_| ()))
}

/// Beim Sperren: die Sitzung beim Server beenden. Die Datei geht sofort
/// weg, der Server erfährt es im Hintergrund.
pub(crate) fn beende_sitzung(zustand: &Zustand) {
    if sperre(&zustand.spieler).is_none() {
        return;
    }
    let Ok(daten) = zustand.datenordner_offen() else {
        return;
    };
    if let Some((fern, s)) = sitzung_von(zustand, &daten) {
        geraet::vergiss_sitzung(zustand, &daten);
        std::thread::spawn(move || {
            let _ = fk::melde_ab(&fern, &s);
        });
    }
}

/// Was die Oberfläche über ein Pflicht-Update weiß.
#[tauri::command]
pub(crate) fn pflichtversion(zustand: State<'_, Zustand>) -> Option<String> {
    sperre(&zustand.pflicht_update).clone()
}

/// So lange hat die Oberfläche, um Angefangenes zu speichern, bevor die
/// Anmeldung von außen endet.
const ZEIT_ZUM_SPEICHERN: Duration = Duration::from_secs(2);

/// Wahr genau einmal je Anmeldung ohne Server: wenn er wieder antwortet.
fn server_ist_wieder_da(zustand: &Zustand) -> bool {
    if !ist_nur_hier(zustand) {
        zustand.server_wieder.store(false, Ordering::SeqCst);
        return false;
    }
    if zustand.server_wieder.load(Ordering::SeqCst) {
        return false;
    }
    let da = zustand.datenordner().ok().and_then(|d| d.spielerzugang()).is_some_and(|z| Fern::neu(&z.adresse).ist_da());
    if da {
        zustand.server_wieder.store(true, Ordering::SeqCst);
    }
    da
}

/// Endet die Anmeldung von außen, vergisst dieses Gerät sie ganz. Nur wenn
/// allein die App zu alt ist, bleiben „30 Tage angemeldet“ und die Sitzung für
/// die neue Version liegen (0.6.4). Die alte kommt damit nicht wieder hinein,
/// siehe [`zu_alt`].
fn beende_von_aussen(zustand: &Zustand, daten: &Datenordner, grund: &Fehler) {
    if !matches!(grund, Fehler::UpdateNoetig { .. }) {
        geraet::vergiss_sitzung(zustand, daten);
        geraet::vergiss(zustand);
    }
    crate::schutzbefehle::vergiss_anmeldung(zustand);
}

/// So lange wartet „Anmelden“ ohne Passwort höchstens auf den Server.
const FRIST_FRAGE: Duration = Duration::from_secs(4);

/// Vor der gemerkten Anmeldung eines Spielers: der Fehler, wenn der Server
/// eine neuere App verlangt. Antwortet er nicht, geht es weiter wie bisher.
pub(crate) fn zu_alt(zustand: &Zustand) -> Option<Fehler> {
    *sperre(&zustand.pflicht_update) = None;
    let (fern, s) = sitzung_von(zustand, &zustand.datenordner_offen().ok()?)?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(fern.mit_sitzung::<serde_json::Value>(&s, "GET", "/spieler/ich", None)));
    let fehler = rx.recv_timeout(FRIST_FRAGE).ok()?.err().filter(|f| matches!(f, Fehler::UpdateNoetig { .. }))?;
    merke_update(zustand, &fehler);
    Some(fehler)
}

/// Die Wache für Spieler: Alle 30 Sekunden fragt die App beim Server nach.
/// Ist das Konto gesperrt, dieses Gerät abgemeldet oder die App zu alt,
/// endet die Anmeldung hier, und die Anmeldung erscheint mit dem Grund.
pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        let mut gesehen = 0;
        loop {
            let zustand = app.state::<Zustand>();
            // Sagt der Dienst Bescheid, geht es gleich weiter (0.6.10).
            zustand.wecker.schlafe(&mut gesehen, Duration::from_secs(30));
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            let Some((daten, fern, s, a)) = mit_server(&zustand) else {
                if server_ist_wieder_da(&zustand) {
                    melde(&app, "serverwieder", "app", ());
                }
                continue;
            };
            zustand.server_wieder.store(false, Ordering::SeqCst);
            match fk::frage_nach(&fern, &daten, &s) {
                Ok(info) => {
                    // Alle 30 Sekunden: Gibt es einen neuen Wiki-Stand
                    // (Schritt 12c, seit 12d so oft für Live-Inhalte)? Die
                    // Frage ist klein; geladen wird nur, was neu ist.
                    crate::archivbefehle::gleiche_wiki_ab_im_hintergrund(&app);
                    let gruppen: Vec<Kennung> = info
                        .gruppen
                        .iter()
                        .filter_map(|g| Kennung::parse(g).ok())
                        .collect();
                    if gruppen != a.gruppen {
                        // Die Spielleitung hat die Gruppen geändert: Ab jetzt gilt die neue Sicht.
                        let mut neu = a.clone();
                        neu.gruppen = gruppen;
                        neu.anzeigename = info.anzeigename.clone();
                        *sperre(&zustand.betrachter) = neu.betrachter();
                        *sperre(&zustand.spieler) = Some(neu);
                        melde_schutz(&app, &zustand);
                    }
                }
                Err(
                    f @ (Fehler::Abgemeldet | Fehler::KontoGesperrt | Fehler::UpdateNoetig { .. }),
                ) => {
                    merke_update(&zustand, &f);
                    // Erst der Grund: Die Oberfläche speichert dann still, was
                    // noch offen ist, solange der Schlüssel noch da ist.
                    melde(&app, "abgemeldet", "app", f.to_string());
                    std::thread::sleep(ZEIT_ZUM_SPEICHERN);
                    // Hat sich inzwischen jemand anderes angemeldet, bleibt er es.
                    if sperre(&zustand.spieler).as_ref().is_none_or(|x| x.konto != a.konto) {
                        continue;
                    }
                    crate::schreibe_sitzung(&app, &zustand);
                    beende_von_aussen(&zustand, &daten, &f);
                    // Schließt gelöste Fenster und zeigt die Anmeldung.
                    crate::beginne_frisch(&app, &zustand);
                }
                Err(_) => {}
            }
        }
    });
}

#[cfg(test)]
#[path = "fernbefehle_tests.rs"]
mod tests;
