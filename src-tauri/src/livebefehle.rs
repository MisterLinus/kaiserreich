//! Live-Inhalte (Phase 3, Schritt 12d), auf der Seite der Spielleitung.
//!
//! Jeder Befehl, der das Wiki ändern kann, merkt ein Senden vor (siehe
//! `mit_rollen` in `lib.rs`). Ein Faden schaut alle zwei Sekunden nach: Ist
//! seit der letzten Änderung eine halbe Minute vergangen (bei
//! ununterbrochenem Arbeiten spätestens nach drei Minuten), lädt er hoch,
//! was sich geändert hat. Mit „Erst nach Klick auf Senden“ zählt er nur, wie
//! viele Artikel warten; dann sendet erst der Knopf.
//!
//! Live geht es nur, solange diese App läuft und die Spielleitung angemeldet
//! ist. Was offline gespeichert wurde, geht nach der nächsten Anmeldung raus.
//! Ohne Netz versucht der Faden es alle zwei Minuten wieder.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::archivbefehle::{self, Hochgeladen};
use crate::{Zustand, melde, rollen, sperre};

/// So lange nach der letzten Änderung wird gesendet.
const WARTEN: Duration = Duration::from_secs(30);
/// Dasselbe, wenn die Spieler sofort Bescheid bekommen (0.6.10).
const WARTEN_LIVE: Duration = Duration::from_secs(2);
/// Spätestens so lange nach der ersten noch nicht gesendeten Änderung.
const HOECHSTENS: Duration = Duration::from_secs(180);
/// Klappte das Senden nicht, so lange bis zum nächsten Versuch.
const NOCHMAL: Duration = Duration::from_secs(120);
/// Wartet das Senden auf den Abgleich der Geräte, wird so oft nachgesehen.
const GERAETETAKT: Duration = Duration::from_secs(10);
/// Auch ohne bemerkte Änderung schaut der Faden so oft nach (für Dateien,
/// die von außen geändert wurden). Findet er nichts, sendet er nichts.
const SICHERHEITSNETZ: Duration = Duration::from_secs(10 * 60);

/// Was der Faden weiß.
#[derive(Debug, Default)]
pub(crate) struct Livelage {
    /// Wann zuletzt etwas geändert wurde, das noch nicht gesendet ist.
    letzte: Option<Instant>,
    /// Wann die erste noch nicht gesendete Änderung kam.
    erste: Option<Instant>,
    /// Nicht vor diesem Zeitpunkt (nach einem Fehlschlag).
    nicht_vor: Option<Instant>,
    /// Wie viele Artikel auf „Änderungen senden“ warten; `None` = unbekannt.
    offen: Option<usize>,
    sendet: bool,
    problem: Option<String>,
    /// Dieser PC ist noch nicht mit den anderen Geräten abgeglichen (0.4.9).
    /// Bis dahin schickt er von selbst nichts; das ist kein Fehlschlag.
    wartet_auf_geraete: bool,
    /// War die Spielleitung beim letzten Blick angemeldet?
    angemeldet: bool,
    letzter_blick: Option<Instant>,
}

impl Livelage {
    /// Alles, was vor `begonnen` geändert wurde, ist erledigt. Eine Änderung
    /// während des Sendens war vielleicht noch nicht dabei und geht mit dem
    /// nächsten hinaus. Vorgemerkt wird kurz vor dem Schreiben, daher der
    /// kleine Vorlauf; ein überzähliges Senden schickt nichts.
    fn erledigt_bis(&mut self, begonnen: Instant) {
        if self
            .letzte
            .is_some_and(|l| l + Duration::from_secs(2) >= begonnen)
        {
            self.erste = self.letzte;
        } else {
            self.letzte = None;
            self.erste = None;
        }
    }
}

/// Was die Oberfläche über das Senden erfährt.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Livestand {
    pub erst_auf_klick: bool,
    /// Artikel, die auf „Änderungen senden“ warten; `None` = unbekannt.
    pub offen: Option<usize>,
    /// Wahr, solange eine Änderung auf das automatische Senden wartet.
    pub wartet: bool,
    pub sendet: bool,
    pub problem: Option<String>,
    /// Es wartet, bis dieser PC mit den anderen Geräten abgeglichen ist.
    pub wartet_auf_geraete: bool,
}

/// Ändert dieser Befehl womöglich, was Spieler sehen? Lieber einmal zu oft:
/// Findet das Senden nichts Neues, schickt es nichts.
pub(crate) fn aendert_wiki(befehl: &str) -> bool {
    if rollen::FUER_SPIELER.contains(&befehl) || NUR_LESEND.contains(&befehl) {
        return false;
    }
    ["wiki_", "konto_", "gruppe_", "arbeitsbereich_", "praesentation", "menue_"]
        .iter()
        .any(|v| befehl.starts_with(v))
        || AENDERND.contains(&befehl)
}

/// Befehle der Spielleitung, die nur lesen.
const NUR_LESEND: &[&str] = &[
    "wiki_aufbau",
    "wiki_bilder",
    "wiki_bildpfad",
    "wiki_bildstellen",
    "wiki_bilddoppel",
    "wiki_bildverwendungen",
    "wiki_doppel",
    "wiki_zusammenfuehren_vorschau",
    "wiki_bild_waehlen",
    "wiki_entwurf",
    "wiki_entwurf_proben",
    "wiki_familien_pruefen",
    "wiki_formular",
    "wiki_freigaben_fuer",
    "wiki_kalender",
    "wiki_festtermine",
    "wiki_listen",
    "wiki_schlagworte_pruefen",
    "wiki_unverlinkte",
    "wiki_verlinkung",
    "wiki_vorschau",
    "wiki_vorschlaege",
    "wiki_weltdaten_pruefen",
    "wiki_zufallsdatum",
    "konto_einladen",
    "praesentationen_waehlen",
];

/// Was sonst noch ändert, was Spieler sehen.
const AENDERND: &[&str] = &[
    "bild_speichern",
    "bereichsplatz_laden",
    "einspielen_starten",
    "kanka_import_starten",
    "kanka_entscheiden",
    "kanka_abgleich_entscheiden",
    "kanka_zuruecknehmen",
    "papierkorb_wiederherstellen",
    "praesentationsordnung_speichern",
    "sicherung_zurueckspielen",
    "dienst_zurueckspielen",
    "spielleitung_gruppen",
    "spielleitung_benennen",
    // Die Vorgaben des Spieler-Assistenten reisen mit dem Wiki (Schritt 15).
    "einrichtung_anpassen",
    // Vorschläge der KI landen im Artikel (0.5.0, Schritt 4).
    "ki_annehmen",
    "ki_zuruecknehmen",
    // Ein freigegebener oder zurückgezogener Kommentar (0.5.3).
    "postfach_kommentar",
    // Neue Tipps ändern die Rätsel ab morgen (0.5.5).
    "raetsel_tipps_einlesen",
    // Ebenso die Rätsel für die Tagesspiele (0.6.25).
    "spiele_raetsel_einlesen",
];

/// Merkt ein Senden vor: eine halbe Minute nach dieser Änderung.
pub(crate) fn vormerken(zustand: &Zustand) {
    crate::geraetebefehle::eile(zustand);
    let mut l = sperre(&zustand.live);
    let jetzt = Instant::now();
    l.letzte = Some(jetzt);
    l.erste.get_or_insert(jetzt);
}

fn ist_spielleitung(zustand: &Zustand) -> bool {
    sperre(&zustand.anmeldung).is_some() && sperre(&zustand.spieler).is_none()
}

fn erst_auf_klick(zustand: &Zustand) -> bool {
    zustand
        .datenordner_offen()
        .and_then(|d| d.lies_einstellungen())
        .map(|e| e.live.erst_auf_klick)
        .unwrap_or(false)
}

fn hat_server(zustand: &Zustand) -> bool {
    zustand
        .datenordner()
        .ok()
        .and_then(|d| d.dienstzugang().ok().flatten())
        .is_some()
}

fn stand(zustand: &Zustand) -> Livestand {
    let l = sperre(&zustand.live);
    Livestand {
        erst_auf_klick: erst_auf_klick(zustand),
        offen: l.offen,
        wartet: l.letzte.is_some(),
        sendet: l.sendet,
        problem: l.problem.clone(),
        wartet_auf_geraete: l.wartet_auf_geraete,
    }
}

/// Der Abgleich der Geräte ist gelungen: Was darauf wartet, geht gleich hinaus.
pub(crate) fn nach_dem_abgleich(zustand: &Zustand) {
    let mut l = sperre(&zustand.live);
    if l.wartet_auf_geraete {
        l.nicht_vor = None;
    }
}

fn melde_stand(app: &AppHandle) {
    let zustand = app.state::<Zustand>();
    melde(app, "livestand", "app", stand(&zustand));
}

/// Nach jedem Senden, auch über den Knopf: Was wartete, ist jetzt oben.
/// `begonnen` ist der Beginn des Sendens: Was seither geändert wurde, wartet weiter.
pub(crate) fn nach_dem_senden(
    app: &AppHandle,
    ergebnis: &Result<Hochgeladen, Fehler>,
    begonnen: Instant,
) {
    let zustand = app.state::<Zustand>();
    {
        let mut l = sperre(&zustand.live);
        l.sendet = false;
        match ergebnis {
            Ok(_) => {
                l.erledigt_bis(begonnen);
                l.nicht_vor = None;
                l.offen = Some(0);
                l.problem = None;
                l.wartet_auf_geraete = false;
            }
            Err(Fehler::GeraeteZuerst) => {
                l.wartet_auf_geraete = true;
                l.nicht_vor = Some(Instant::now() + GERAETETAKT);
            }
            Err(f) => {
                l.problem = Some(f.to_string());
                l.nicht_vor = Some(Instant::now() + NOCHMAL);
            }
        }
    }
    melde_stand(app);
}

/// Ist es Zeit zu senden?
fn faellig(l: &Livelage, jetzt: Instant, warten: Duration) -> bool {
    let Some(letzte) = l.letzte else { return false };
    if l.nicht_vor.is_some_and(|n| jetzt < n) {
        return false;
    }
    jetzt.duration_since(letzte) >= warten
        || l.erste.is_some_and(|e| jetzt.duration_since(e) >= HOECHSTENS)
}

/// Startet den Faden, der sendet. Läuft, bis die App endet.
pub(crate) fn starte_sender(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            let angemeldet = ist_spielleitung(&zustand);
            let jetzt = Instant::now();
            let senden = {
                let mut l = sperre(&zustand.live);
                // Nach der Anmeldung und alle zehn Minuten: nachsehen, ob
                // etwas wartet, auch was offline gespeichert wurde.
                if angemeldet
                    && (!l.angemeldet
                        || l.letzter_blick
                            .is_none_or(|b| jetzt.duration_since(b) >= SICHERHEITSNETZ))
                {
                    l.letzter_blick = Some(jetzt);
                    if l.letzte.is_none() {
                        // Gleich nachsehen, nicht erst in einer halben Minute.
                        l.letzte = Some(jetzt - WARTEN);
                        l.erste = Some(jetzt);
                    }
                }
                l.angemeldet = angemeldet;
                let los = angemeldet && !l.sendet && faellig(&l, jetzt, if zustand.wecker.ist_live() { WARTEN_LIVE } else { WARTEN });
                if los {
                    l.sendet = true;
                }
                los
            };
            if !senden {
                continue;
            }
            if !hat_server(&zustand) {
                // Ohne Server gibt es nichts zu senden.
                let mut l = sperre(&zustand.live);
                l.sendet = false;
                l.letzte = None;
                l.erste = None;
                continue;
            }
            let begonnen = Instant::now();
            if erst_auf_klick(&zustand) {
                let gezaehlt = archivbefehle::zaehle_offene(&app);
                {
                    let mut l = sperre(&zustand.live);
                    l.sendet = false;
                    l.erledigt_bis(begonnen);
                    match gezaehlt {
                        Ok(n) => l.offen = n,
                        // Gesperrt oder gewechselt: Es wird später neu gezählt.
                        Err(Fehler::Abgebrochen) => {}
                        Err(f) => l.problem = Some(f.to_string()),
                    }
                }
                melde_stand(&app);
            } else {
                if !crate::geraetebefehle::ist_auf_stand(&zustand) {
                    let schon = std::mem::replace(&mut sperre(&zustand.live).wartet_auf_geraete, true);
                    let mut l = sperre(&zustand.live);
                    l.sendet = false;
                    l.nicht_vor = Some(Instant::now() + GERAETETAKT);
                    drop(l);
                    if !schon {
                        melde_stand(&app);
                    }
                    continue;
                }
                melde_stand(&app);
                let ergebnis = archivbefehle::lade_jetzt_hoch(&app, false);
                nach_dem_senden(&app, &ergebnis, begonnen);
            }
        }
    });
}

/// Wie es um das Senden steht.
#[tauri::command]
pub(crate) fn live_stand(zustand: State<'_, Zustand>) -> Livestand {
    stand(&zustand)
}

/// Schalter „Erst nach Klick auf Senden“.
#[tauri::command]
pub(crate) fn live_einstellen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    erst_auf_klick: bool,
) -> Result<Livestand, Fehler> {
    zustand.aendere(|e| e.live.erst_auf_klick = erst_auf_klick)?;
    // Gleich neu zählen oder senden, was wartet.
    vormerken(&zustand);
    {
        let mut l = sperre(&zustand.live);
        l.letzte = Some(Instant::now() - WARTEN);
        l.nicht_vor = None;
    }
    let s = stand(&zustand);
    melde(&app, "livestand", "app", s.clone());
    Ok(s)
}

/// Wie lange Hinweise auf neue Inhalte stehen bleiben (dieses Gerät).
#[tauri::command]
pub(crate) fn hinweisdauer_setzen(
    fenster: WebviewWindow,
    zustand: State<'_, Zustand>,
    sekunden: u32,
) -> Result<kaiserreich_kern::einstellungen::Allgemein, Fehler> {
    // Eine Dauer, die es nicht gibt, wird beim Bereinigen zu 5 Sekunden.
    let neu = zustand.aendere(|e| e.allgemein.hinweisdauer = sekunden)?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

/// Welche Kacheln die Statistik-Seite zeigt (Schritt 13); `None` heißt:
/// wie ab Werk. Reist mit der persönlichen Cloud.
#[tauri::command]
pub(crate) fn statistikkacheln_setzen(
    fenster: WebviewWindow,
    zustand: State<'_, Zustand>,
    kacheln: Option<Vec<String>>,
) -> Result<kaiserreich_kern::einstellungen::Allgemein, Fehler> {
    let neu = zustand.aendere(|e| e.allgemein.statistikkacheln = kacheln)?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

/// Die gespeicherten Anordnungen für Charakterbögen (0.6.11). Sie gehören dem
/// Konto und reisen mit der persönlichen Cloud.
#[tauri::command]
pub(crate) fn bogenplaetze_setzen(
    fenster: WebviewWindow,
    zustand: State<'_, Zustand>,
    plaetze: Vec<kaiserreich_kern::einstellungen::Bogenplatz>,
) -> Result<kaiserreich_kern::einstellungen::Allgemein, Fehler> {
    let neu = zustand.aendere(|e| e.allgemein.bogenplaetze = plaetze)?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

/// Setzt oder nimmt den Stern eines Bogens (0.6.26), nur für die Spielleitung.
#[tauri::command]
pub(crate) fn bogenstern_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, bogen: String, an: bool) -> Result<kaiserreich_kern::einstellungen::Allgemein, Fehler> {
    let neu = zustand
        .aendere(|e| {
            e.allgemein.bogensterne.retain(|s| *s != bogen);
            if an {
                e.allgemein.bogensterne.push(bogen);
            }
        })?
        .allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gesendet_wird_eine_halbe_minute_nach_der_letzten_aenderung() {
        let t0 = Instant::now();
        let mut l = Livelage::default();
        assert!(!faellig(&l, t0, WARTEN), "ohne Änderung nie");
        l.erste = Some(t0);
        l.letzte = Some(t0);
        assert!(!faellig(&l, t0 + Duration::from_secs(29), WARTEN));
        assert!(faellig(&l, t0 + Duration::from_secs(30), WARTEN));
        // Wer weiterarbeitet, schiebt es hinaus, aber höchstens drei Minuten.
        l.letzte = Some(t0 + Duration::from_secs(170));
        assert!(!faellig(&l, t0 + Duration::from_secs(179), WARTEN));
        assert!(faellig(&l, t0 + Duration::from_secs(180), WARTEN));
        // Nach einem Fehlschlag erst nach zwei Minuten wieder.
        l.nicht_vor = Some(t0 + Duration::from_secs(300));
        assert!(!faellig(&l, t0 + Duration::from_secs(299), WARTEN));
        assert!(faellig(&l, t0 + Duration::from_secs(300), WARTEN));
    }

    #[test]
    fn was_waehrend_des_sendens_geaendert_wird_geht_mit_dem_naechsten_hinaus() {
        let t0 = Instant::now();
        let s = Duration::from_secs;
        let mut l = Livelage { letzte: Some(t0), erste: Some(t0), ..Default::default() };
        l.erledigt_bis(t0 + s(30));
        assert!(l.letzte.is_none() && l.erste.is_none(), "alles ist oben");
        // Zehn Sekunden nach Beginn des Sendens wird gespeichert.
        (l.letzte, l.erste) = (Some(t0 + s(40)), Some(t0));
        l.erledigt_bis(t0 + s(30));
        assert!(!faellig(&l, t0 + s(69), WARTEN));
        assert!(faellig(&l, t0 + s(70), WARTEN), "eine halbe Minute nach der Änderung");
    }

    #[test]
    fn nur_was_das_wiki_aendern_kann_merkt_ein_senden_vor() {
        for b in [
            "wiki_speichern",
            "wiki_sichten_setzen",
            "wiki_loeschen",
            "konto_anlegen",
            "gruppe_umbenennen",
            "spielleitung_gruppen",
            "papierkorb_wiederherstellen",
            "kanka_import_starten",
            "praesentation_speichern",
            "bild_speichern",
            "ki_annehmen",
            "ki_zuruecknehmen",
            "postfach_kommentar",
        ] {
            assert!(aendert_wiki(b), "{b}");
        }
        for b in [
            "wiki_artikel",
            "wiki_freigaben_fuer",
            "wiki_verlinkung",
            "ki_starten",
            "ki_blickwinkel_einholen",
            "ki_auftraege",
            "ki_bescheid",
            "ki_protokoll",
            "ki_entscheidung_speichern",
            "ki_uebersicht",
            // Bildangaben und Profile sieht kein Spieler, also geht nichts hinaus.
            "ki_bild_annehmen",
            "ki_bildangabe_entfernen",
            "ki_bildangaben_beiseitelegen",
            "ki_profil_speichern",
            "ki_figurbild_waehlen",
            "ki_figurbild_entfernen",
            "ki_vorlage_speichern",
            "postfach_liste",
            "postfach_notiz_status",
            "konten_stand",
            "archiv_hochladen",
            "live_stand",
            "dienst_stand",
            "update_stand",
            "sicherung_jetzt",
            "fenster_merken",
            "aussehen_speichern",
        ] {
            assert!(!aendert_wiki(b), "{b}");
        }
    }

    #[test]
    fn alle_genannten_befehle_gibt_es() {
        let quelle = include_str!("lib.rs");
        for b in NUR_LESEND.iter().chain(AENDERND) {
            assert!(
                quelle.contains(&format!("{b},")) || quelle.contains(&format!("{b}\n")),
                "„{b}“ gibt es nicht"
            );
        }
    }
}
