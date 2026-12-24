//! Der Bereich „KI“ (0.5.0, ab Schritt 5): Übersicht, Archiv der
//! Entscheidungen, Prüfstand, Profile und Vorlagen. Wer das darf, steht
//! bei `kibefehle::darf`.
//!
//! Offene Punkte zählt allein `kiauftraege.rs`.

use std::collections::BTreeMap;
use std::path::Path;

use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::ki::akte::Akte;
use kaiserreich_kern::ki::entscheidungen::{self, Entscheidung, Entwurf};
use kaiserreich_kern::ki::kosten::Ausgang;
use kaiserreich_kern::ki::ordner::{self, Kiordner};
use kaiserreich_kern::ki::preise::MODELLE;
use kaiserreich_kern::ki::pruefstand::{self, Pruefstand};
use kaiserreich_kern::ki::profile::Profil;
use kaiserreich_kern::ki::reaktionen::{self, Vorrat};
use kaiserreich_kern::ki::vorlagen::{self, Vorlage};
use kaiserreich_kern::ki::{Kifehler, profile};
use kaiserreich_kern::{Fehler, ablage};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::dienstbefehle::als_spielleitung;
use crate::kiauftraege::{abgewiesen, auftraege, melde_bericht, mit_welt};
use crate::kibefehle::im_hintergrund;
use crate::kiplatz::Kiplatz;
use crate::wikibefehle::mit_bereich;
use crate::{Zustand, sperre};

/// Statt der Kennung einer Akte, wenn sich nur das Archiv geändert hat.
const ARCHIV: &str = "entscheidungen";

#[derive(Serialize)]
pub(crate) struct Profilkosten {
    id: String,
    name: String,
    kosten: u64,
    auftraege: u32,
}

#[derive(Serialize)]
pub(crate) struct Modellkosten {
    id: String,
    name: String,
    kosten: u64,
}

#[derive(Serialize)]
pub(crate) struct Berichtzahl {
    anzahl: u32,
    /// Auch die unlesbaren.
    bytes: u64,
    /// Was in diesen offen ist, zählt niemand.
    unlesbar: u32,
}

/// Kosten und Aufträge gelten für diesen Monat.
#[derive(Serialize)]
pub(crate) struct Kiuebersicht {
    profile: Vec<Profilkosten>,
    modelle: Vec<Modellkosten>,
    verbraucht: u64,
    reserviert: u64,
    frei: u64,
    /// Davon für die Sätze der Figuren, siehe [`reaktionen`].
    reaktionen: u64,
    /// Offene Punkte aller Berichte, gezählt wie in der Liste der Aufträge.
    offen: u32,
    berichte: Berichtzahl,
}

#[derive(Serialize)]
pub(crate) struct Entscheidungsliste {
    /// Die zuletzt geänderte zuerst, auch aufgehobene.
    eintraege: Vec<Entscheidung>,
    /// Zu jeder genannten Kennung der Titel. Fehlt der Artikel, fehlt sie hier.
    titel: BTreeMap<Kennung, String>,
    unlesbar: Vec<String>,
}

/// Die Kosten eines Profils stehen im Kostenbuch unter „profil:<id>“.
const PROFIL: &str = "profil:";

fn uebersicht(zustand: &Zustand, ort: &Kiplatz, bereich: &str) -> Result<Kiuebersicht, Fehler> {
    let ordner = Kiordner::neu(&als_spielleitung(zustand)?)?;
    let liste = auftraege(zustand, bereich)?;
    let buch = ort.kostenbuch().uebersicht_jetzt().map_err(Kifehler::from)?;
    let mut profile: Vec<Profilkosten> = profile::alle(Some(&ordner))?.profile.into_iter().map(|p| Profilkosten { id: p.id, name: p.name, kosten: 0, auftraege: 0 }).collect();
    let mut modelle: Vec<Modellkosten> = Vec::new();
    // Was noch läuft, ist reserviert. Was nie ankam, war kein Auftrag.
    for e in buch.eintraege.iter().filter(|e| !matches!(e.ausgang, Ausgang::Laeuft | Ausgang::Gescheitert)) {
        if let Some(id) = e.zweck.strip_prefix(PROFIL) {
            let i = profile.iter().position(|p| p.id == id).unwrap_or_else(|| {
                // Das Profil gibt es nicht mehr, bezahlt ist es trotzdem.
                profile.push(Profilkosten { id: id.into(), name: id.into(), kosten: 0, auftraege: 0 });
                profile.len() - 1
            });
            profile[i].kosten += e.kosten;
            profile[i].auftraege += 1;
        }
        let i = modelle.iter().position(|m| m.id == e.modell).unwrap_or_else(|| {
            let name = MODELLE.iter().find(|(id, _)| *id == e.modell).map_or(e.modell.as_str(), |(_, name)| name);
            modelle.push(Modellkosten { id: e.modell.clone(), name: name.into(), kosten: 0 });
            modelle.len() - 1
        });
        modelle[i].kosten += e.kosten;
    }
    modelle.sort_by_key(|m| std::cmp::Reverse(m.kosten));
    Ok(Kiuebersicht {
        profile,
        modelle,
        verbraucht: buch.verbraucht,
        reserviert: buch.reserviert,
        frei: buch.frei,
        reaktionen: buch.eintraege.iter().filter(|e| e.zweck == reaktionen::ZWECK && e.ausgang != Ausgang::Laeuft).map(|e| e.kosten).sum(),
        offen: liste.akten.iter().map(|a| a.offen).sum(),
        berichte: Berichtzahl { anzahl: liste.akten.len() as u32, bytes: liste.bytes, unlesbar: liste.unlesbar.len() as u32 },
    })
}

fn entscheidungsliste(zustand: &Zustand, bereich: &str) -> Result<Entscheidungsliste, Fehler> {
    let ordner = Kiordner::neu(&als_spielleitung(zustand)?)?;
    let alle = entscheidungen::alle(&ordner, &Kennung::parse(bereich)?)?;
    let mut eintraege = alle.werte;
    eintraege.sort_by_key(|e| std::cmp::Reverse(e.geaendert));
    let titel = mit_bereich(zustand, bereich, |voll, _, _| {
        let titel = |k: &Kennung| Some((k.clone(), voll.verzeichnis.finde(k)?.titel.clone()));
        Ok(eintraege.iter().flat_map(|e| &e.artikel).filter_map(titel).collect())
    })?;
    Ok(Entscheidungsliste { eintraege, titel, unlesbar: alle.unlesbar })
}

/// Schreibt unter der `schreibsperre`.
fn speichere_entscheidung(zustand: &Zustand, bereich: &str, entwurf: Entwurf) -> Result<Entscheidung, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let daten = als_spielleitung(zustand)?;
    let bereich = daten.arbeitsbereich(bereich)?.angaben.id;
    entscheidungen::speichere(&Kiordner::neu(&daten)?, &bereich, entwurf)
}

fn pruefstand(zustand: &Zustand, bereich: &str) -> Result<Vec<Pruefstand>, Fehler> {
    let ordner = Kiordner::neu(&als_spielleitung(zustand)?)?;
    let akten = ordner::lies_alle::<Akte>(&ordner.auftraege(&Kennung::parse(bereich)?))?.werte;
    mit_welt(zustand, bereich, |welt, _| Ok(pruefstand::pruefstand(welt, &akten)))
}

// ---------- Profile und Vorlagen (Schritt 6) ----------

#[derive(Serialize)]
pub(crate) struct Profilanzeige {
    profil: Profil,
    /// Die App liefert eines mit dieser Kennung mit.
    standard: bool,
    /// Ein mitgeliefertes, das geändert ist und sich zurücksetzen lässt.
    geaendert: bool,
    /// Der ganze Pfad, zum Anzeigen.
    portraet_pfad: Option<String>,
    hintergrund_pfad: Option<String>,
    /// Je Lage das Bild, das es wirklich gibt (0.5.6).
    mimik_pfade: BTreeMap<String, String>,
    /// Neue Sätze, die Claude schrieb. Sie gehören nicht zum Profil.
    vorrat: Vorrat,
}

#[derive(Serialize)]
pub(crate) struct Profilliste {
    profile: Vec<Profilanzeige>,
    unlesbar: Vec<String>,
}

/// Eine Profildatei ist klein. Was größer ist, liest die App gar nicht erst.
const GROESSTE_PROFILDATEI: u64 = 1024 * 1024;

/// „Geändert“ gilt auch bei einer unlesbaren Datei: Nur so lässt sie sich zurücksetzen.
pub(crate) fn zeige(ordner: &Kiordner, profil: Profil) -> Profilanzeige {
    let bild = |name: Option<&String>| {
        let datei = ordner.profile().join("bilder").join(name.filter(|n| profile::ist_bildname(n))?);
        datei.is_file().then(|| datei.to_string_lossy().into_owned())
    };
    let standard = profile::ist_standard(&profil.id);
    let mimik_pfade = profil.figur.mimiken.iter().filter_map(|(lage, name)| Some((lage.clone(), bild(Some(name))?))).collect();
    Profilanzeige { standard, geaendert: standard && profile::hat_datei(ordner, &profil.id), portraet_pfad: bild(profil.figur.portraet.as_ref()), hintergrund_pfad: bild(profil.figur.hintergrund.as_ref()), mimik_pfade, vorrat: Vorrat::default(), profil }
}

fn liste(ordner: &Kiordner) -> Result<Profilliste, Fehler> {
    let alle = profile::alle(Some(ordner))?;
    let mut vorrat = reaktionen::vorrat(ordner);
    let zeige = |p: Profil| {
        let vorrat = vorrat.remove(&p.id).unwrap_or_default();
        Profilanzeige { vorrat, ..zeige(ordner, p) }
    };
    Ok(Profilliste { profile: alle.profile.into_iter().map(zeige).collect(), unlesbar: alle.unlesbar })
}

fn profilliste(zustand: &Zustand) -> Result<Profilliste, Fehler> {
    liste(&Kiordner::neu(&als_spielleitung(zustand)?)?)
}

/// Schreibt unter der `schreibsperre` und prüft darin noch einmal, wer es ist.
pub(crate) fn schreibend<T>(zustand: &Zustand, tu: impl FnOnce(&Kiordner) -> Result<T, Fehler>) -> Result<T, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    tu(&Kiordner::neu(&als_spielleitung(zustand)?)?)
}

fn speichere_profil(zustand: &Zustand, profil: Profil) -> Result<Profilanzeige, Fehler> {
    schreibend(zustand, |ordner| Ok(zeige(ordner, profile::speichere(ordner, profil)?)))
}

fn entferne_profil(zustand: &Zustand, id: &str) -> Result<Profilliste, Fehler> {
    schreibend(zustand, |ordner| {
        profile::entferne(ordner, id)?;
        liste(ordner)
    })
}

/// Wer die Sätze der Figuren schreibt und was das kostet.
#[derive(Debug, Serialize)]
pub(crate) struct Reaktionsstand {
    von: reaktionen::Quelle,
    limit: u64,
    hoechstes_limit: u64,
    /// In diesem Monat.
    verbraucht: u64,
}

fn reaktionsstand(ordner: &Kiordner, ort: &Kiplatz) -> Result<Reaktionsstand, Fehler> {
    let e = reaktionen::einstellung(ordner);
    Ok(Reaktionsstand { von: e.von, limit: e.limit, hoechstes_limit: reaktionen::HOECHSTES_LIMIT, verbraucht: reaktionen::verbraucht(ordner, &ort.kostenbuch())? })
}

#[tauri::command]
pub(crate) async fn ki_reaktionen(app: AppHandle) -> Result<Reaktionsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| reaktionsstand(&Kiordner::neu(&als_spielleitung(&hier.state::<Zustand>())?)?, ort)).await
}

#[tauri::command]
pub(crate) async fn ki_reaktionen_setzen(app: AppHandle, von: reaktionen::Quelle, limit: u64) -> Result<Reaktionsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| {
        schreibend(&hier.state::<Zustand>(), |ordner| {
            reaktionen::stelle_ein(ordner, von, limit)?;
            reaktionsstand(ordner, ort)
        })
    })
    .await
}

/// Fragt nach der Datei. `None`, wenn die Spielleitung abbricht.
fn profil_aus_datei(app: &AppHandle, zustand: &Zustand) -> Result<Option<Profilanzeige>, Fehler> {
    als_spielleitung(zustand)?;
    let wahl = app.dialog().file().set_title("Profil aus einer Datei hinzufügen").add_filter("Profil (.json)", &["json"]).blocking_pick_file();
    wahl.and_then(|w| w.into_path().ok()).map(|pfad| hole_profil(zustand, &pfad)).transpose()
}

fn hole_profil(zustand: &Zustand, pfad: &Path) -> Result<Profilanzeige, Fehler> {
    if std::fs::metadata(pfad).is_ok_and(|m| m.len() > GROESSTE_PROFILDATEI) {
        return abgewiesen("Diese Datei ist zu groß für ein Profil.");
    }
    let inhalt = ablage::lies_text(pfad)?;
    schreibend(zustand, |ordner| Ok(zeige(ordner, profile::aus_datei(ordner, &inhalt)?)))
}

#[derive(Serialize)]
pub(crate) struct Vorlagenliste {
    vorlagen: Vec<Vorlage>,
    unlesbar: Vec<String>,
}

fn vorlagenliste(ordner: &Kiordner) -> Result<Vorlagenliste, Fehler> {
    let alle = vorlagen::alle(ordner)?;
    Ok(Vorlagenliste { vorlagen: alle.werte, unlesbar: alle.unlesbar })
}

fn vorlagen(zustand: &Zustand) -> Result<Vorlagenliste, Fehler> {
    vorlagenliste(&Kiordner::neu(&als_spielleitung(zustand)?)?)
}

fn speichere_vorlage(zustand: &Zustand, vorlage: Vorlage) -> Result<Vorlagenliste, Fehler> {
    schreibend(zustand, |ordner| {
        vorlagen::speichere(ordner, vorlage)?;
        vorlagenliste(ordner)
    })
}

fn entferne_vorlage(zustand: &Zustand, id: &str) -> Result<Vorlagenliste, Fehler> {
    schreibend(zustand, |ordner| {
        vorlagen::entferne(ordner, &Kennung::parse(id)?)?;
        vorlagenliste(ordner)
    })
}

#[tauri::command]
pub(crate) async fn ki_profile(app: AppHandle) -> Result<Profilliste, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| profilliste(&hier.state::<Zustand>())).await
}

#[tauri::command]
pub(crate) async fn ki_profil_speichern(app: AppHandle, profil: Profil) -> Result<Profilanzeige, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| speichere_profil(&hier.state::<Zustand>(), profil)).await
}

#[tauri::command]
pub(crate) async fn ki_profil_entfernen(app: AppHandle, id: String) -> Result<Profilliste, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| entferne_profil(&hier.state::<Zustand>(), &id)).await
}

#[tauri::command]
pub(crate) async fn ki_profil_aus_datei(app: AppHandle) -> Result<Option<Profilanzeige>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| profil_aus_datei(&hier, &hier.state::<Zustand>())).await
}

#[tauri::command]
pub(crate) async fn ki_vorlagen(app: AppHandle) -> Result<Vorlagenliste, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| vorlagen(&hier.state::<Zustand>())).await
}

#[tauri::command]
pub(crate) async fn ki_vorlage_speichern(app: AppHandle, vorlage: Vorlage) -> Result<Vorlagenliste, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| speichere_vorlage(&hier.state::<Zustand>(), vorlage)).await
}

#[tauri::command]
pub(crate) async fn ki_vorlage_entfernen(app: AppHandle, id: String) -> Result<Vorlagenliste, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| entferne_vorlage(&hier.state::<Zustand>(), &id)).await
}

#[tauri::command]
pub(crate) async fn ki_uebersicht(app: AppHandle, bereich: String) -> Result<Kiuebersicht, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| uebersicht(&hier.state::<Zustand>(), ort, &bereich)).await
}

#[tauri::command]
pub(crate) async fn ki_entscheidungen(app: AppHandle, bereich: String) -> Result<Entscheidungsliste, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| entscheidungsliste(&hier.state::<Zustand>(), &bereich)).await
}

#[tauri::command]
pub(crate) async fn ki_entscheidung_speichern(app: AppHandle, bereich: String, entwurf: Entwurf) -> Result<Entscheidung, Fehler> {
    let (hier, b) = (app.clone(), bereich.clone());
    let neu = im_hintergrund(app.clone(), move |_| speichere_entscheidung(&hier.state::<Zustand>(), &bereich, entwurf)).await?;
    // Das Archiv in anderen Fenstern lädt daraufhin neu.
    melde_bericht(&app, &b, ARCHIV);
    Ok(neu)
}

#[tauri::command]
pub(crate) async fn ki_pruefstand(app: AppHandle, bereich: String) -> Result<Vec<Pruefstand>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| pruefstand(&hier.state::<Zustand>(), &bereich)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaiserreich_kern::datenordner::Art;
    use kaiserreich_kern::krypto::Kosten;
    use kaiserreich_kern::sicht::Betrachter;
    use serde_json::json;

    const MUEHLE: &str = "muehle0001";

    struct Aufbau {
        _tmp: tempfile::TempDir,
        zustand: Zustand,
        t: Kiplatz,
        bereich: String,
        ordner: Kiordner,
    }

    fn aufbau() -> Aufbau {
        let tmp = tempfile::tempdir().unwrap();
        let t = Kiplatz::der_testversion(kaiserreich_kern::testwelt::Testordner::neu(&tmp.path().join("Test")));
        std::fs::create_dir_all(&t.wurzel).unwrap();
        let pfad = tmp.path().join("Daten");
        let daten = crate::Datenordner::neu(&pfad);
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        std::fs::create_dir_all(welt.artikel_ordner()).unwrap();
        let text = format!("---\nkaiserreich: 1\nid: {MUEHLE}\ntitel: Mühle\ntyp: welt\nsicht: alle\nerstellt: \"2026-01-01T00:00:00Z\"\ngeaendert: \"2026-01-02T00:00:00Z\"\n---\n\nSie steht am Bach.\n");
        std::fs::write(welt.artikel_ordner().join("Muehle.md"), text).unwrap();
        let ort = crate::Datenort { pfad, art: crate::Ortsart::Vorgabe };
        Aufbau { zustand: Zustand::neu(Default::default(), Some(ort), false), t, bereich: welt.angaben.id.to_string(), ordner: Kiordner::neu(&daten).unwrap(), _tmp: tmp }
    }

    fn entwurf(thema: &str) -> Entwurf {
        serde_json::from_value(json!({ "thema": thema, "entscheidung": "Seit 1190.", "artikel": [MUEHLE, "gibtsnicht"], "status": "gilt", "sicht": "alle" })).unwrap()
    }

    fn vorlage() -> Vorlage {
        serde_json::from_value(json!({ "name": "Kürzen", "profil": "wiki-lektor", "text": "Fasse zusammen." })).unwrap()
    }

    impl Aufbau {
        fn akte(&self, id: &str, bescheid: &str) {
            let fund = |nr: u32, b: &str| json!({ "nr": nr, "stufe": "widerspruch", "titel": "t", "erklaerung": "e", "stellen": [], "bescheid": b, "bescheid_am": null });
            let akte = json!({
                "format": 1, "id": id, "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "m", "blick": "alles",
                "wunsch": { "bereich": self.bereich, "art": "widerspruch", "profil": "wiki-lektor", "artikel": MUEHLE }, "begonnen": "2026-12-22T12:00:00Z", "stand": "fertig", "hoechstens": 5,
                "artikel": [{ "kennung": MUEHLE, "titel": "Mühle", "grund": "geprueft", "geheim": false, "fassung": "alt" }], "ausgelassen": [], "entscheidungen": [],
                "bericht": { "modell": "m", "zusammenfassung": "z", "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 }, "funde": [fund(1, "offen"), fund(2, bescheid)], "vorschlaege": [], "bilder": [] }
            });
            self.ordner.schreibe(&self.ordner.auftraege(&Kennung::parse(&self.bereich).unwrap()).join(format!("{id}.json")), &akte).unwrap();
        }
    }

    #[test]
    fn uebersicht_nennt_kosten_punkte_und_berichte() {
        let a = aufbau();
        let leer = uebersicht(&a.zustand, &a.t, &a.bereich).unwrap();
        assert_eq!((leer.verbraucht, leer.offen, leer.berichte.anzahl, leer.modelle.len()), (0, 0, 0, 0));
        assert!(leer.profile.iter().any(|p| p.id == "wiki-lektor" && p.name == "Wiki-Lektor" && p.auftraege == 0), "auch ohne Auftrag stehen die Profile da");

        a.akte("aktea00000001", "offen");
        a.akte("aktea00000002", "zurueckgestellt");
        let (buch, jetzt) = (a.t.kostenbuch(), kaiserreich_kern::artikel::kopf::jetzt());
        let (sonnet, name) = MODELLE[0];
        let lege = |zweck: &str, modell: &str| buch.reserviere(jetzt, zweck, modell, 1000, None).unwrap();
        lege("profil:wiki-lektor", sonnet).fertig(300).unwrap();
        lege("profil:wiki-lektor", MODELLE[1].0).fertig(500).unwrap();
        lege("profil:wiki-lektor", sonnet).frei().unwrap();
        lege("profil:frueher", "altes-modell").fertig(7).unwrap();
        lege("Testfrage", sonnet).fertig(20).unwrap();
        let _laeuft = lege("profil:wiki-lektor", sonnet);
        let u = uebersicht(&a.zustand, &a.t, &a.bereich).unwrap();
        let profil = |id: &str| u.profile.iter().find(|p| p.id == id).map(|p| (p.name.as_str(), p.kosten, p.auftraege));
        assert_eq!((profil("wiki-lektor"), profil("frueher")), (Some(("Wiki-Lektor", 800, 2)), Some(("frueher", 7, 1))));
        let modelle: Vec<_> = u.modelle.iter().map(|m| (m.name.as_str(), m.kosten)).collect();
        assert_eq!(modelle, [(MODELLE[1].1, 500), (name, 320), ("altes-modell", 7)]);
        assert_eq!((u.verbraucht, u.reserviert, u.modelle.iter().map(|m| m.kosten).sum::<u64>()), (827, 1000, 827));
        assert_eq!((u.offen, u.berichte.anzahl), (3, 2), "Zurückgestelltes ist nicht offen");
        assert_eq!(u.offen, auftraege(&a.zustand, &a.bereich).unwrap().akten.iter().map(|z| z.offen).sum::<u32>());
        assert!(u.berichte.bytes > 0 && u.berichte.unlesbar == 0);
        std::fs::write(a.ordner.auftraege(&Kennung::parse(&a.bereich).unwrap()).join("kaputt.json"), "{").unwrap();
        let u = uebersicht(&a.zustand, &a.t, &a.bereich).unwrap();
        assert_eq!((u.offen, u.berichte.anzahl, u.berichte.unlesbar), (3, 2, 1));
    }

    #[test]
    fn alle_vier_profile_stehen_in_der_liste() {
        let a = aufbau();
        let l = profilliste(&a.zustand).unwrap();
        assert_eq!(l.profile.iter().map(|p| (p.profil.name.as_str(), p.standard, p.geaendert)).collect::<Vec<_>>(), [("Wiki-Lektor", true, false), ("Bildarchivar", true, false), ("Kreativ-Lektor", true, false), ("Entwicklungsassistent", true, false)]);
        assert!(l.unlesbar.is_empty());
    }

    #[test]
    fn profile_aendern_hinzufuegen_und_zuruecksetzen() {
        let a = aufbau();
        let zeile = |l: &Profilliste, id: &str| l.profile.iter().find(|p| p.profil.id == id).map(|p| (p.profil.name.clone(), p.standard, p.geaendert));
        let mut p = profile::finde(None, "kreativ-lektor").unwrap();
        p.name = "Feder".into();
        p.figur.portraet = Some("bild00000001.png".into());
        let neu = speichere_profil(&a.zustand, p.clone()).unwrap();
        assert_eq!((neu.standard, neu.geaendert, &neu.profil.figur.portraet), (true, true, &None), "Bilder kommen nie über das Speichern");
        // Etwa vom anderen Gerät, das Bild kommt erst danach.
        a.ordner.schreibe(&a.ordner.profile().join("kreativ-lektor.json"), &p).unwrap();
        let da = &profilliste(&a.zustand).unwrap().profile[2];
        assert_eq!((da.profil.figur.portraet.as_deref(), &da.portraet_pfad), (Some("bild00000001.png"), &None), "das Bild gibt es nicht");
        a.ordner.schreibe_bytes(&a.ordner.profile().join("bilder").join("bild00000001.png"), b"x").unwrap();
        let l = profilliste(&a.zustand).unwrap();
        assert_eq!((l.profile.len(), zeile(&l, "kreativ-lektor")), (4, Some(("Feder".into(), true, true))));
        assert!(l.profile[2].portraet_pfad.as_ref().unwrap().ends_with("bild00000001.png"));
        assert!(uebersicht(&a.zustand, &a.t, &a.bereich).unwrap().profile.iter().any(|p| p.name == "Feder"));

        let datei = a._tmp.path().join("fremd.json");
        std::fs::write(&datei, include_str!("../../docs/beispiel-ki-profil.json")).unwrap();
        assert!(!hole_profil(&a.zustand, &datei).unwrap().standard);
        assert!(hole_profil(&a.zustand, &datei).is_err(), "die Kennung ist vergeben");
        std::fs::write(&datei, " ".repeat(GROESSTE_PROFILDATEI as usize + 1)).unwrap();
        assert!(hole_profil(&a.zustand, &datei).is_err_and(|f| f.to_string().contains("zu groß")));

        // Auch eine unlesbare Datei lässt sich zurücksetzen.
        std::fs::write(a.ordner.profile().join("wiki-lektor.json"), "{").unwrap();
        let l = profilliste(&a.zustand).unwrap();
        assert_eq!((zeile(&l, "wiki-lektor"), &l.unlesbar), (Some(("Wiki-Lektor".into(), true, true)), &vec!["wiki-lektor.json".to_string()]));
        for id in ["wiki-lektor", "kreativ-lektor", "chronist"] {
            entferne_profil(&a.zustand, id).unwrap();
        }
        let l = profilliste(&a.zustand).unwrap();
        assert!(l.unlesbar.is_empty() && l.profile.len() == 4 && l.profile.iter().all(|p| p.standard && !p.geaendert));
        assert!(entferne_profil(&a.zustand, "../../Welt/arbeitsbereich").is_err());
    }

    #[test]
    fn vorlagen_kommen_als_ganze_liste_zurueck() {
        let a = aufbau();
        assert!(vorlagen(&a.zustand).unwrap().vorlagen.is_empty());
        let eine = speichere_vorlage(&a.zustand, vorlage()).unwrap().vorlagen.remove(0);
        let zwei = speichere_vorlage(&a.zustand, Vorlage { name: "Ablauf".into(), ..vorlage() }).unwrap();
        assert_eq!(zwei.vorlagen.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["Ablauf", "Kürzen"]);
        assert!(entferne_vorlage(&a.zustand, "../x").is_err());
        std::fs::write(a.ordner.vorlagen().join("kaputt.json"), "{").unwrap();
        let rest = entferne_vorlage(&a.zustand, eine.id.als_str()).unwrap();
        assert_eq!((rest.vorlagen.len(), rest.unlesbar), (1, vec!["kaputt.json".to_string()]), "Unlesbares wird genannt");
    }

    #[test]
    fn archiv_speichert_und_zeigt_die_neueste_zuerst() {
        let a = aufbau();
        let eine = speichere_entscheidung(&a.zustand, &a.bereich, entwurf("Mühle")).unwrap();
        let andere = speichere_entscheidung(&a.zustand, &a.bereich, entwurf("Bach")).unwrap();
        let eine = speichere_entscheidung(&a.zustand, &a.bereich, Entwurf { id: Some(eine.id), status: entscheidungen::Status::Aufgehoben, ..entwurf("Mühle") }).unwrap();
        std::fs::write(a.ordner.entscheidungen(&Kennung::parse(&a.bereich).unwrap()).join("kaputt.json"), "{").unwrap();
        let l = entscheidungsliste(&a.zustand, &a.bereich).unwrap();
        assert_eq!((l.eintraege, l.unlesbar), (vec![eine, andere], vec!["kaputt.json".to_string()]));
        assert_eq!(l.titel.into_iter().collect::<Vec<_>>(), [(Kennung::parse(MUEHLE).unwrap(), "Mühle".to_string())], "der fehlende Artikel hat keinen Titel");
        assert!(speichere_entscheidung(&a.zustand, "gibtsnicht", entwurf("Mühle")).is_err());
        assert!(!a.ordner.entscheidungen(&Kennung::parse("gibtsnicht").unwrap()).exists());
    }

    #[test]
    fn pruefstand_kommt_aus_den_berichten() {
        let a = aufbau();
        assert!(pruefstand(&a.zustand, &a.bereich).unwrap().is_empty());
        a.akte("aktea00000001", "offen");
        let p = pruefstand(&a.zustand, &a.bereich).unwrap();
        assert_eq!(p.iter().map(|p| (p.titel.as_str(), p.aktuell)).collect::<Vec<_>>(), [("Mühle", false)]);
    }

    #[test]
    fn nur_die_spielleitung_und_nur_aufgeschlossen() {
        let a = aufbau();
        speichere_entscheidung(&a.zustand, &a.bereich, entwurf("Mühle")).unwrap();
        let nichts = || {
            let fehler = [
                uebersicht(&a.zustand, &a.t, &a.bereich).err(),
                entscheidungsliste(&a.zustand, &a.bereich).err(),
                speichere_entscheidung(&a.zustand, &a.bereich, entwurf("Bach")).err(),
                pruefstand(&a.zustand, &a.bereich).err(),
                profilliste(&a.zustand).err(),
                speichere_profil(&a.zustand, profile::finde(None, "bildarchivar").unwrap()).err(),
                entferne_profil(&a.zustand, "bildarchivar").err(),
                vorlagen(&a.zustand).err(),
                speichere_vorlage(&a.zustand, vorlage()).err(),
                entferne_vorlage(&a.zustand, "vorlage000001").err(),
            ];
            fehler.map(|f| f.map(|f| f.art()))
        };
        *sperre(&a.zustand.betrachter) = Betrachter::Zuschauer;
        assert!(nichts().iter().all(|f| *f == Some(Fehler::NurSpielleitung.art())));
        *sperre(&a.zustand.betrachter) = Betrachter::Spielleiter;

        let daten = a.zustand.datenordner().unwrap();
        a.akte("aktea00000001", "offen");
        let (anmeldung, _) = daten.richte_schutz_ein_mit("Rabe mit Krone 1252", Kosten::PROBE, Kosten::PROBE).unwrap();
        daten.schliesse_auf(&anmeldung);
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        *sperre(&a.zustand.anmeldung) = Some(anmeldung.clone());
        let zahl = || entscheidungsliste(&a.zustand, &a.bereich).map(|l| (l.eintraege.len(), l.unlesbar.len())).unwrap();
        assert_eq!(zahl(), (1, 0));
        // Beim Sperren verschwindet der Schlüssel vor der Anmeldung.
        daten.schliesse_ab();
        assert!(speichere_entscheidung(&a.zustand, &a.bereich, entwurf("Bach")).is_err());
        *sperre(&a.zustand.anmeldung) = None;
        assert!(nichts().iter().all(|f| *f == Some(Fehler::Gesperrt.art())));
        daten.schliesse_auf(&anmeldung);
        *sperre(&a.zustand.anmeldung) = Some(anmeldung);
        assert_eq!(zahl(), (1, 0), "gesperrt entstand auch nichts Offenes");
        daten.schliesse_ab();
    }
}
