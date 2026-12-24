//! Abnahme der Kommentare (0.5.3) von Ende zu Ende: ein echter Dienst auf
//! diesem PC, die App der Spielleitung und zwei Spieler. Alles ist erfunden.

use super::*;
use crate::archivbefehle::tests::{Spieler, Welt, alles, jetzt, starte};
use crate::feedbackbefehle::{hole_mit, sende_ausgang_mit};
use kaiserreich_kern::geraete::Wache;

const TEXT: &str = "Am Brueckenzoll war ich schon einmal";
const HAFEN: &str = "hafen0001";
const KRONE: &str = "krone0001";

fn welt(s: &Spieler) -> Arbeitsbereich {
    s.daten.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap()
}

fn schreibe(w: &Welt, s: &Spieler, id: Option<&str>, artikel: &str, fassung: u32, text: Option<&str>) -> String {
    let id = id.map_or_else(feedback::neue_kennung, str::to_string);
    let e = Eigener { id: id.clone(), artikel: artikel.into(), text: text.unwrap_or_default().into(), fassung, zeit: jetzt(), weg: text.is_none() };
    lege_bereit(&s.daten, &welt(s), &s.anmeldung, e, jetzt()).unwrap();
    assert_eq!(sende_ausgang_mit(&s.daten, &w.fern(), &s.sitzung).unwrap(), 1);
    id
}

fn hole(w: &Welt) -> usize {
    hole_mit(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap().len()
}

/// Was `s` unter dem Artikel sieht: Text und ob er noch wartet.
fn sieht(s: &Spieler, artikel: &str) -> Vec<(String, bool)> {
    let b = welt(s);
    let eigene: Vec<Eigener> = b.lese_ecke(&nutzer(&s.anmeldung)).unwrap().kommentare.into_iter().filter(|e| e.artikel == artikel).collect();
    beim_spieler(b.gezeigte_kommentare(&Kennung::parse(artikel).unwrap()), &eigene, &s.anmeldung.anzeigename)
        .into_iter()
        .map(|k| (k.text, k.stand == Stand::Wartet))
        .collect()
}

/// Lädt hoch und lässt beide Spieler holen.
fn verteile(w: &Welt, spieler: &[&Spieler]) {
    w.hochladen();
    for s in spieler {
        w.hole(s);
    }
}

#[test]
fn ein_kommentar_erscheint_erst_nach_der_freigabe_und_nur_so_wie_freigegeben() {
    let w = starte();
    let (bena, cora) = (w.spieler("bena"), w.spieler("cora"));
    verteile(&w, &[&bena, &cora]);
    let id = schreibe(&w, &bena, None, HAFEN, 1, Some(TEXT));
    assert!(!alles(&w.dienstdaten).contains("brueckenzoll"), "der Dienst liest nichts");
    assert_eq!(hole(&w), 1);
    assert_eq!(hole(&w), 0, "beim Dienst ist er weg");
    assert_eq!((w.spielleitung.post_neu(), w.spielleitung.feedback_eingaenge().len()), (1, 0));

    // Ohne Freigabe kommt bei Cora nichts an, auch nicht in einer Datei.
    verteile(&w, &[&bena, &cora]);
    assert_eq!(sieht(&bena, HAFEN), [(TEXT.to_string(), true)]);
    assert!(sieht(&cora, HAFEN).is_empty() && !welt(&cora).ordner.join("kommentare").exists());

    w.bereich.entscheide_kommentar(&id, 1, Schritt::Freigeben).unwrap();
    assert_eq!(w.spielleitung.post_neu(), 0);
    verteile(&w, &[&bena, &cora]);
    assert_eq!(sieht(&bena, HAFEN), [(TEXT.to_string(), false)]);
    assert_eq!(sieht(&cora, HAFEN), [(TEXT.to_string(), false)]);
    let g = &welt(&cora).gezeigte_kommentare(&Kennung::parse(HAFEN).unwrap())[0];
    assert_eq!((g.name.as_str(), g.eigen), ("bena", false));
    assert!(welt(&bena).gezeigte_kommentare(&Kennung::parse(HAFEN).unwrap())[0].eigen);

    // Eine Änderung wartet wieder; Cora sieht weiter die alte Fassung.
    schreibe(&w, &bena, Some(&id), HAFEN, 2, Some("Neue Fassung"));
    assert_eq!(hole(&w), 1);
    verteile(&w, &[&bena, &cora]);
    assert_eq!(sieht(&bena, HAFEN), [("Neue Fassung".to_string(), true)]);
    assert_eq!(sieht(&cora, HAFEN), [(TEXT.to_string(), false)]);

    // Löscht Bena ihn, verschwindet er überall, ohne Freigabe und ohne Hinweis.
    schreibe(&w, &bena, Some(&id), HAFEN, 3, None);
    assert!(sieht(&bena, HAFEN).is_empty());
    assert_eq!(hole(&w), 0);
    verteile(&w, &[&bena, &cora]);
    assert!(sieht(&bena, HAFEN).is_empty() && sieht(&cora, HAFEN).is_empty());
    assert!(w.bereich.kommentare().is_empty());

    // Eine ältere Fassung von einem zweiten Gerät, die erst danach eintrifft,
    // bringt ihn nicht zurück.
    schreibe(&w, &bena, Some(&id), HAFEN, 2, Some("Neue Fassung"));
    assert_eq!(hole(&w), 0);
    assert!(w.bereich.kommentare().is_empty());
}

#[test]
fn zu_einem_geheimen_artikel_bekommt_niemand_einen_kommentar() {
    let w = starte();
    let (bena, cora) = (w.spieler("bena"), w.spieler("cora"));
    verteile(&w, &[&bena, &cora]);
    // Bena sah den Artikel früher einmal; jetzt gehört er der Spielleitung.
    let id = schreibe(&w, &bena, None, KRONE, 1, Some(TEXT));
    hole(&w);
    w.bereich.entscheide_kommentar(&id, 1, Schritt::Freigeben).unwrap();
    verteile(&w, &[&bena, &cora]);
    assert!(sieht(&cora, KRONE).is_empty());
    for s in [&bena, &cora] {
        assert!(!welt(s).ordner.join("kommentare").exists());
    }
}

#[test]
fn zurueckgezogenes_und_ein_geloeschtes_konto_verschwinden_bei_den_spielern() {
    let w = starte();
    let (bena, cora) = (w.spieler("bena"), w.spieler("cora"));
    verteile(&w, &[&bena, &cora]);
    let a = schreibe(&w, &bena, None, HAFEN, 1, Some(TEXT));
    hole(&w);
    w.bereich.entscheide_kommentar(&a, 1, Schritt::Freigeben).unwrap();
    verteile(&w, &[&cora]);
    assert_eq!(sieht(&cora, HAFEN).len(), 1);
    w.bereich.entscheide_kommentar(&a, 1, Schritt::Zurueckziehen).unwrap();
    verteile(&w, &[&cora]);
    assert!(sieht(&cora, HAFEN).is_empty());

    w.bereich.entscheide_kommentar(&a, 1, Schritt::Freigeben).unwrap();
    verteile(&w, &[&cora]);
    assert_eq!(sieht(&cora, HAFEN).len(), 1);
    w.spielleitung.loesche_konto(&bena.kennung, jetzt()).unwrap();
    verteile(&w, &[&cora]);
    assert!(sieht(&cora, HAFEN).is_empty());
    assert_eq!(w.bereich.kommentare().len(), 1, "gelöscht wird er nicht");
}

#[test]
fn eine_beschaedigte_datei_haelt_das_uebrige_nicht_auf() {
    let w = starte();
    let bena = w.spieler("bena");
    verteile(&w, &[&bena]);
    let a = schreibe(&w, &bena, None, HAFEN, 1, Some("Erste"));
    assert_eq!(hole(&w), 1);
    std::fs::write(w.bereich.ordner.join("kommentare").join(format!("{a}.json")), "{ kaputt").unwrap();
    schreibe(&w, &bena, Some(&a), HAFEN, 2, Some(TEXT));
    schreibe(&w, &bena, None, HAFEN, 1, Some("Ein anderer"));
    assert_eq!(hole(&w), 2);
    assert_eq!(w.bereich.kommentare()[0].text, "Ein anderer");
    assert!(w.spielleitung.feedback_eingaenge()[0].text.contains(TEXT), "der Text geht nicht verloren");
}

#[test]
fn ein_kommentar_ohne_arbeitsbereich_geht_nicht_verloren() {
    let w = starte();
    let bena = w.spieler("bena");
    verteile(&w, &[&bena]);
    schreibe(&w, &bena, None, HAFEN, 1, Some(TEXT));
    let datei = w.bereich.ordner.join("arbeitsbereich.toml");
    let weg = datei.with_extension("weg");
    std::fs::rename(&datei, &weg).unwrap();
    assert_eq!(hole(&w), 1);
    assert!(w.spielleitung.feedback_eingaenge()[0].text.contains(TEXT));
    std::fs::rename(&weg, &datei).unwrap();
}
