//! „Blickwinkel“ (0.5.9): Vorschau, Einholen und die gespeicherten Runden.
//! Eine Runde steht als ein Auftrag bei den laufenden, die vier Stimmen darin
//! kommen nacheinander. Nach jeder liegt der Stand auf der Platte.

use kaiserreich_kern::ki::blickwinkel::{self, Anfrage, Blickwinkel, Plan, Stimmenstand, Vorschau, Wunsch, Zutaten};
use kaiserreich_kern::ki::material::Gesendet;

use super::*;

/// So heißt er im Testprotokoll.
const NAME: &str = "blickwinkel";

pub(super) fn plane(zustand: &Zustand, ort: &Kiplatz, wunsch: &Wunsch) -> Result<Plan, Fehler> {
    let ordner = Kiordner::neu(&zustand.datenordner()?)?;
    let kosten = ort.kostenbuch().uebersicht_jetzt().map_err(Kifehler::from)?;
    let bisher = wunsch.zu.as_ref().map(|id| blickwinkel::lies(&ordner, &wunsch.bereich, id)).transpose()?;
    let titelbild = mit_welt(zustand, wunsch.bereich.als_str(), |welt, _| Ok(welt.voll.verzeichnis.finde(&wunsch.artikel).and_then(|e| e.bild.clone())))?;
    // Lässt sich das Titelbild nicht lesen, geht es ohne. Die Vorschau sagt, ob eines dabei ist.
    let bild = titelbild.filter(|_| bisher.as_ref().is_none_or(|b| b.mit_bild)).and_then(|p| lies_bilder(zustand, &wunsch.bereich, &[p]).ok()?.pop());
    let zutaten = Zutaten {
        profile: &profile::alle(Some(&ordner))?.profile,
        entscheidungen: &entscheidungen::alle(&ordner, &wunsch.bereich)?.werte,
        bild,
        grenzen: Grenzen { auftrag: kosten.limits.auftrag, frei: kosten.frei },
        verhaeltnis: material::verhaeltnis(&ort.kostenbuch(), blickwinkel::MODELL),
        bisher,
    };
    mit_welt_nebenher(zustand, wunsch.bereich.als_str(), |welt| blickwinkel::stelle_zusammen(welt, wunsch, &zutaten))
}

fn vorschau(zustand: &Zustand, ort: &Kiplatz, wunsch: &Wunsch) -> Result<Vorschau, Fehler> {
    let mut vorschau = plane(zustand, ort, wunsch)?.vorschau;
    vorschau.hindernis = sendesperre(ort).map(Into::into).or(vorschau.hindernis);
    Ok(vorschau)
}

/// Legt den Stand ab, wie [`schreibe_akte`] einen Bericht.
fn schreibe(zustand: &Zustand, wurzel: &Path, bereich: &Kennung, b: &Blickwinkel) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let daten = als_spielleitung(zustand)?;
    if daten.wurzel != wurzel {
        return Err(Fehler::Gesperrt);
    }
    if !daten.kennt_bereich(bereich, &|_| false) {
        // Inzwischen ist der Arbeitsbereich endgültig gelöscht, samt allen Runden.
        return Ok(());
    }
    blickwinkel::lege_ab(&Kiordner::neu(&daten)?, bereich, b)
}

struct Start {
    bereich: Kennung,
    anfragen: Vec<Anfrage>,
    gesendet: Vec<Gesendet>,
    blickwinkel: Blickwinkel,
    wurzel: PathBuf,
    abbruch: Arc<AtomicBool>,
}

fn beginne(zustand: &Zustand, ort: &Kiplatz, wunsch: &Wunsch, abdruck: &str) -> Result<Start, Fehler> {
    let wurzel = als_spielleitung(zustand)?.wurzel;
    let Plan { vorschau, anfragen, gesendet, blickwinkel } = plane(zustand, ort, wunsch)?;
    if vorschau.abdruck != abdruck {
        return abgewiesen("Seit der Vorschau hat sich etwas geändert. Es wurde nichts gesendet. Sieh sie dir noch einmal an.");
    }
    if let Some(grund) = vorschau.hindernis {
        return abgewiesen(grund);
    }
    let (id, abbruch) = (blickwinkel.id.to_string(), Arc::new(AtomicBool::new(false)));
    let titel = blickwinkel.gelesen.first().map(|g| g.titel.clone()).unwrap_or_default();
    if !zustand.ki.trage_ein(Laufend { id: id.clone(), bereich: wunsch.bereich.to_string(), art: None, titel, profil: None, auszug: None, stufe: Laufstufe::Wartet, abbruch: abbruch.clone() }) {
        return abgewiesen("Dieser Blickwinkel wird gerade schon eingeholt.");
    }
    if let Err(f) = schreibe(zustand, &wurzel, &wunsch.bereich, &blickwinkel) {
        zustand.ki.nimm_weg(&id);
        return Err(f);
    }
    Ok(Start { bereich: wunsch.bereich.clone(), anfragen, gesendet, blickwinkel, wurzel, abbruch })
}

/// Fragt eine Stimme nach der anderen. Nach einem Abbruch geht nichts mehr
/// hinaus, was schon da ist, bleibt.
fn fuehre_durch(zustand: &Zustand, ort: &Kiplatz, anbieter: &dyn Anbieter, start: Start, sage: Sage) {
    let Start { bereich, anfragen, gesendet, blickwinkel: mut runde, wurzel, abbruch } = start;
    let platz = Platz::neu(&zustand.ki, runde.id.als_str(), bereich.als_str(), None, sage);
    let gesamt = anfragen.len() as u32;
    platz.teile(0, gesamt);
    let ende = halte_lauf_fest(ort.test(), NAME, || {
        platz.nachricht(Laufstufe::Wartet.name());
        zustand.ki.warte_auf_platz(&platz.id, &abbruch);
        let mut abgebrochen = false;
        for (anfrage, fertig) in anfragen.iter().zip(1..) {
            abgebrochen |= abbruch.load(Ordering::SeqCst);
            // Beim Ablegen gilt ein Abbruch dem Ergebnis. Für die nächste Stimme gilt er weiter.
            abbruch.store(abgebrochen, Ordering::SeqCst);
            runde.nimm(blickwinkel::frage(&Beobachtet { anbieter, platz: &platz }, &ort.kostenbuch(), anfrage, &gesendet, &abbruch, &std::thread::sleep));
            abgebrochen |= abbruch.load(Ordering::SeqCst);
            if !lege_ab(zustand, &platz, &abbruch, || schreibe(zustand, &wurzel, &bereich, &runde)) {
                return ("gescheitert", Ausgang::Gescheitert, "datei".into());
            }
            platz.teile(fertig, gesamt);
            platz.stufe(Laufstufe::Unterwegs);
        }
        let da = runde.stimmen.iter().filter(|s| s.stand == Stimmenstand::Fertig).count();
        let angaben = format!("{da} von {} Stimmen, {}", runde.stimmen.len(), in_dollar(runde.stimmen.iter().map(|s| s.kosten).sum()));
        match (abgebrochen, da) {
            (true, _) => ("abgebrochen", Ausgang::Abgebrochen, angaben),
            (_, 0) => ("gescheitert", Ausgang::Gescheitert, angaben),
            _ => ("fertig", Ausgang::Fertig, angaben),
        }
    });
    platz.ende(ende);
}

/// Eine gespeicherte Runde, wie der Dialog sie zeigt.
#[derive(Debug, Serialize)]
pub(crate) struct Rundenansicht {
    #[serde(flatten)]
    runde: Blickwinkel,
    /// Der Artikel sieht heute anders aus als beim Fragen.
    geaendert: bool,
    laeuft: bool,
}

fn runden(zustand: &Zustand, bereich: &str, artikel: &Kennung) -> Result<Vec<Rundenansicht>, Fehler> {
    let ordner = Kiordner::neu(&als_spielleitung(zustand)?)?;
    // Vor dem Lesen gemerkt: Endet eine dazwischen, heißt sie nicht unterbrochen.
    let vorher = zustand.ki.alle();
    mit_welt(zustand, bereich, |welt, _| {
        let v = welt.voll.verzeichnis;
        let gemeint = v.echt(artikel).clone();
        let jetzt = v.lies(&gemeint).ok().map(|a| absatz::fassung(&a)).transpose()?;
        let alle = blickwinkel::zu_artikel(&ordner, &welt.bereich, |k| *v.echt(k) == gemeint)?;
        Ok(alle
            .into_iter()
            .map(|b| Rundenansicht {
                geaendert: b.gelesen.first().map(|g| &g.fassung) != jetzt.as_ref(),
                laeuft: vorher.iter().any(|l| l.id == b.id.als_str()) || zustand.ki.laeuft(b.id.als_str()),
                runde: b,
            })
            .collect())
    })
}

#[tauri::command]
pub(crate) async fn ki_blickwinkel_vorschau(app: AppHandle, wunsch: Wunsch) -> Result<Vorschau, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| vorschau(&hier.state::<Zustand>(), ort, &wunsch)).await
}

/// Startet nur, wenn `abdruck` noch der aus der Vorschau ist. Liefert die
/// Kennung der Runde.
#[tauri::command]
pub(crate) async fn ki_blickwinkel_einholen(app: AppHandle, wunsch: Wunsch, abdruck: String) -> Result<String, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| {
        let claude = zum_senden(ort)?;
        let zustand = hier.state::<Zustand>();
        let start = beginne(&zustand, ort, &wunsch, &abdruck)?;
        let id = start.blickwinkel.id.to_string();
        let (app, ort) = (hier.clone(), ort.clone());
        let faden = move || ohne_inhalt(|| fuehre_durch(&app.state::<Zustand>(), &ort, &claude, start, &|n| melde(&app, "kiauftrag", "app", n)));
        if std::thread::Builder::new().name("ki-blickwinkel".into()).spawn(faden).is_err() {
            // Ohne Lauf sind die Stimmen offen und lassen sich neu fragen.
            zustand.ki.nimm_weg(&id);
            return abgewiesen("Der Blickwinkel ließ sich auf diesem PC nicht starten. Es wurde nichts gesendet.");
        }
        Ok(id)
    })
    .await
}

/// Was zu einem Artikel gespeichert ist, die neueste Runde zuerst.
#[tauri::command]
pub(crate) async fn ki_blickwinkel(app: AppHandle, bereich: String, artikel: String) -> Result<Vec<Rundenansicht>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| runden(&hier.state::<Zustand>(), &bereich, &Kennung::parse(&artikel)?)).await
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use kaiserreich_kern::ki::probe::Nachgestellt;
    use kaiserreich_kern::ki::{Ende, Verbrauch};
    use serde_json::json;

    use super::super::tests::{Aufbau, MUEHLE, WORT, beide, grund, schreibe_artikel};
    use super::*;

    fn wunsch(a: &Aufbau, zu: Option<&str>) -> Wunsch {
        serde_json::from_value(json!({ "bereich": a.bereich, "artikel": MUEHLE, "zu": zu })).unwrap()
    }

    fn gut() -> Antwort {
        let text = json!({ "belege": [{ "zitat": "steht seit 1190 am Bach", "was": "Nur ein Satz.", "artikel": MUEHLE, "absatz": 1 }], "urteil": "kleinigkeiten", "saetze": ["A.", "B.", "C.", "D."] });
        Antwort { text: text.to_string(), ende: Ende::Fertig, modell: blickwinkel::MODELL.into(), grund: None, verbrauch: Verbrauch { eingabe: 100, ausgabe: 200, ..Default::default() } }
    }

    fn starte(a: &Aufbau, zu: Option<&str>) -> Start {
        let w = wunsch(a, zu);
        beginne(&a.zustand, &a.t, &w, &plane(&a.zustand, &a.t, &w).unwrap().vorschau.abdruck).unwrap()
    }

    fn zeige(a: &Aufbau) -> Vec<Rundenansicht> {
        runden(&a.zustand, a.bereich.als_str(), &Kennung::parse(MUEHLE).unwrap()).unwrap()
    }

    fn stand(r: &Rundenansicht) -> Vec<Stimmenstand> {
        r.runde.stimmen.iter().map(|s| s.stand).collect()
    }

    /// G10, G13: gespeichert nach jeder Stimme, kein Artikel ändert sich, und
    /// im Protokoll steht nichts aus der Welt.
    #[test]
    fn eine_runde_von_der_vorschau_bis_zum_nachfragen() {
        use Stimmenstand::*;
        for a in beide() {
            let vorher = std::fs::read(a.artikel.join(format!("{MUEHLE}.md"))).unwrap();
            let start = starte(&a, None);
            let id = start.blickwinkel.id.to_string();
            assert!(zeige(&a)[0].laeuft && stand(&zeige(&a)[0]) == [Offen; 4]);
            assert!(grund(beginne(&a.zustand, &a.t, &wunsch(&a, Some(&id)), &plane(&a.zustand, &a.t, &wunsch(&a, Some(&id))).unwrap().vorschau.abdruck)).contains("gerade schon"));
            let claude = Nachgestellt::mit_antworten(vec![gut(), Antwort { ende: Ende::Abgelehnt, ..gut() }, gut(), gut()]);
            let gesagt = Mutex::new(Vec::new());
            fuehre_durch(&a.zustand, &a.t, &claude, start, &|n| gesagt.lock().unwrap().push((n.stufe, n.fertig)));
            assert_eq!(gesagt.lock().unwrap().last(), Some(&("fertig", Some(4))));
            assert!(gesagt.lock().unwrap().contains(&("unterwegs", Some(2))));
            let r = zeige(&a);
            assert_eq!((r.len(), r[0].laeuft, r[0].geaendert, stand(&r[0])), (1, false, false, vec![Fertig, Gescheitert, Fertig, Fertig]));
            assert!(a.zustand.ki.alle().is_empty());

            let claude = Nachgestellt::mit_antworten(vec![gut()]);
            let start = starte(&a, Some(&id));
            assert_eq!(stand(&zeige(&a)[0]), [Fertig, Offen, Fertig, Fertig], "die alte Meldung steht nicht mehr da");
            fuehre_durch(&a.zustand, &a.t, &claude, start, &|_| ());
            assert_eq!(claude.gesendet.load(Ordering::SeqCst), 1);
            let r = zeige(&a);
            assert_eq!((r.len(), stand(&r[0])), (1, vec![Fertig; 4]));

            assert_eq!(std::fs::read(a.artikel.join(format!("{MUEHLE}.md"))).unwrap(), vorher);
            assert!(!a.protokoll().contains(WORT) && !a.protokoll().contains("steht seit 1190"));
            schreibe_artikel(&a.artikel, MUEHLE, &format!("Mühle {WORT}"), "<!--^st0001-->\nDie Mühle steht seit 1290 am Bach.");
            a.zustand.wiki.0.lock().unwrap().clear();
            assert!(zeige(&a)[0].geaendert);
        }
    }

    #[test]
    fn nach_dem_abbruch_bleibt_was_da_ist() {
        for a in beide() {
            let start = starte(&a, None);
            let abbruch = start.abbruch.clone();
            let claude = Nachgestellt::mit_antworten(vec![gut(), gut(), gut(), gut()]);
            fuehre_durch(&a.zustand, &a.t, &claude, start, &|n| {
                if n.fertig == Some(1) {
                    abbruch.store(true, Ordering::SeqCst);
                }
            });
            assert_eq!(claude.gesendet.load(Ordering::SeqCst), 1);
            let r = &zeige(&a)[0];
            assert!(stand(r)[0] == Stimmenstand::Fertig && stand(r)[1..].iter().all(|s| *s == Stimmenstand::Gescheitert));
        }
    }

    /// G12: Mit dem Arbeitsbereich verschwinden auch seine Runden.
    #[test]
    fn mit_dem_arbeitsbereich_verschwinden_die_runden() {
        for a in beide() {
            let start = starte(&a, None);
            let daten = a.zustand.datenordner().unwrap();
            let ordner = Kiordner::neu(&daten).unwrap();
            let id = start.blickwinkel.id.clone();
            assert!(blickwinkel::lies(&ordner, &a.bereich, &id).is_ok());
            let eintrag = daten.loesche_arbeitsbereich(a.bereich.als_str()).unwrap();
            crate::loesche_endgueltig(&a.zustand, Some(&eintrag)).map(|_| ()).unwrap();
            fuehre_durch(&a.zustand, &a.t, &Nachgestellt::neu(), start, &|_| ());
            assert!(blickwinkel::lies(&ordner, &a.bereich, &id).is_err(), "kommt nicht zurück");
        }
    }
}
