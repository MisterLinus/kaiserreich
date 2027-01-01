//! Prüfungen für das gemeinsame Archiv (Schritt 12c). Alle Daten sind
//! erfunden; der Server ist hier eine Liste im Speicher. Den echten Dienst
//! prüfen die Tests der App (`src-tauri/src/archiv_tests.rs`).

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::krypto::Kosten;
use crate::spielerpaket::tests::{JETZT, Welt, welt};
use crate::wiki::tests::{CODEWORT, artikel};

/// Was auf dem Server läge.
#[derive(Default)]
struct Server {
    teile: BTreeMap<String, Vec<u8>>,
    /// Konto: erlaubte Teile, Stand, verschlossener Bund.
    buende: BTreeMap<String, (BTreeSet<String>, String, Vec<u8>)>,
    hochgeladen: usize,
}

impl Server {
    fn lade_hoch(&mut self, daten: &Datenordner, plan: &Archivplan) {
        for t in &plan.teile {
            if !self.teile.contains_key(&t.id) {
                self.teile.insert(t.id.clone(), t.verschlossen().unwrap());
                self.hochgeladen += 1;
            }
        }
        for b in &plan.buende {
            let l = u32::from_le_bytes(b.inhalt[..4].try_into().unwrap()) as usize;
            let kopf: serde_json::Value = serde_json::from_slice(&b.inhalt[4..4 + l]).unwrap();
            let teile: BTreeSet<String> = kopf["teile"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t.as_str().unwrap().to_string())
                .collect();
            assert!(teile.iter().all(|t| self.teile.contains_key(t)));
            self.buende.insert(
                b.konto.clone(),
                (teile, b.stand.clone(), b.inhalt[4 + l..].to_vec()),
            );
            daten.merke_spielerarchiv(b).unwrap();
        }
    }

    /// Alles, was der Server speichert, als ein Text.
    fn alles(&self) -> String {
        let mut roh = Vec::new();
        for t in self.teile.values() {
            roh.extend_from_slice(t);
        }
        for (teile, stand, bund) in self.buende.values() {
            roh.extend_from_slice(format!("{teile:?}{stand}").as_bytes());
            roh.extend_from_slice(bund);
        }
        String::from_utf8_lossy(&roh).to_lowercase()
    }

    /// Lädt wie die Spieler-App, aber höchstens `bis` Teile.
    fn gleiche_ab(&self, sp: &Datenordner, konto: &Kennung, bis: usize) -> Option<Archivergebnis> {
        let (erlaubt, _, bund) = &self.buende[konto.als_str()];
        let mut a = sp.beginne_archivabgleich(bund).unwrap();
        for id in a.fehlende().into_iter().take(bis) {
            assert!(erlaubt.contains(&id), "der Server gibt nur Erlaubtes");
            a.lege_ab(sp, &id, &self.teile[&id]).unwrap();
        }
        if !a.fehlende().is_empty() {
            return None;
        }
        Some(a.schliesse(sp, JETZT).unwrap())
    }

    fn fehlende(&self, sp: &Datenordner, konto: &Kennung) -> Vec<String> {
        sp.beginne_archivabgleich(&self.buende[konto.als_str()].2)
            .unwrap()
            .fehlende()
    }
}

/// Ein Spielerordner, wie ihn die Einladung über den Server anlegt, mit
/// dem Kontoschlüssel im Bund (angemeldet).
fn spielerordner(w: &Welt, konto: &Kennung, name: &str) -> Datenordner {
    let pk = w.daten.paketkonto(konto).unwrap();
    let sp = Datenordner::neu(w._tmp.path().join(name).join("Kaiserreich-Daten"));
    sp.lege_spielerkonto_ab(&pk.kontoakte).unwrap();
    let id = schluessel_id(konto, pk.generation);
    krypto::merke_schluessel(id, pk.schluessel.clone());
    krypto::verschluessle_unter(&sp.wurzel, id);
    sp
}

fn zweites_konto(w: &Welt) -> Kennung {
    w.daten
        .lege_konto_an_mit("carl", "Carl", &[], JETZT, Kosten::PROBE, Kosten::PROBE)
        .unwrap()
        .konto
        .kennung
}

fn bund_von<'a>(plan: &'a Archivplan, konto: &Kennung) -> &'a Archivbund {
    plan.buende
        .iter()
        .find(|b| b.konto == konto.als_str())
        .unwrap()
}

/// Öffnet den Bund wie die Spieler-App, mit dem Kontoschlüssel.
fn offener_bund(w: &Welt, b: &Archivbund) -> Bund {
    let konto = Kennung::parse(&b.konto).unwrap();
    let pk = w.daten.paketkonto(&konto).unwrap();
    krypto::merke_schluessel(schluessel_id(&konto, pk.generation), pk.schluessel);
    let l = u32::from_le_bytes(b.inhalt[..4].try_into().unwrap()) as usize;
    let offen = krypto::entschluessle(&b.inhalt[4 + l..], Path::new("bund")).unwrap();
    serde_json::from_slice(&offen).unwrap()
}

fn medienteil(plan: &Archivplan, endung: &str) -> String {
    plan.teile
        .iter()
        .find(|t| t.pfad.ends_with(endung))
        .unwrap_or_else(|| panic!("{endung} fehlt"))
        .id
        .clone()
}

fn aendere(w: &Welt, rel: &str, von: &str, nach: &str) {
    let pfad = w.bereich.artikel_ordner().join(rel);
    let text = ablage::lies_text(&pfad).unwrap();
    assert!(text.contains(von), "{rel}: {von}");
    ablage::schreibe_atomar(&pfad, text.replace(von, nach).as_bytes()).unwrap();
}

#[test]
fn auf_dem_server_steht_kein_geheimnis_und_jedes_bild_nur_einmal() {
    let w = welt();
    let carl = zweites_konto(&w);
    let plan = w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap();
    assert_eq!(plan.buende.len(), 2);
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &plan);

    // Der Server sieht nichts offen: weder Geheimes noch Offenes.
    let alles = server.alles();
    for wort in [CODEWORT, "graf offen", "offenes bild", "testwelt", "bena"] {
        assert!(!alles.contains(wort), "{wort} steht offen auf dem Server");
    }
    // Auch geöffnet mit allen Schlüsseln aus Benas Bund steht kein Geheimnis darin.
    let bund = offener_bund(&w, bund_von(&plan, &w.konto));
    let mut offen = String::new();
    for (pfad, e) in &bund.dateien {
        let s = Schluessel::aus(&schutz::aus_hex(&e.schluessel).unwrap()).unwrap();
        let b = oeffne(&s, &server.teile[&e.teil], Path::new(pfad)).unwrap();
        offen.push_str(&format!("== {pfad}\n{}\n", String::from_utf8_lossy(&b)));
    }
    let offen = offen.to_lowercase();
    if let Some(stelle) = offen.find(CODEWORT) {
        panic!(
            "Das Codewort steht im Bund:\n{}",
            &offen[stelle.saturating_sub(300)..(stelle + 100).min(offen.len())]
        );
    }
    assert!(offen.contains("graf offen") && offen.contains("offenes bild"));
    assert!(!offen.contains("altstand"), "keine Bearbeitungsstände");

    // Das Bild, das beide sehen, liegt genau einmal da und steht in beiden Bünden.
    let bild = medienteil(&plan, "medien/orte/offen.png");
    assert_eq!(plan.teile.iter().filter(|t| t.id == bild).count(), 1);
    assert!(server.buende[w.konto.als_str()].0.contains(&bild));
    assert!(server.buende[carl.als_str()].0.contains(&bild));
    // Das geheime Bild reist verschlossen mit, ohne Pfad und Schlüssel.
    let geheim = medienteil(&plan, "medien/karten/xylofant.png");
    assert!(bund.gesperrt.contains(&geheim));
    assert!(bund.dateien.values().all(|e| e.teil != geheim));
    assert!(server.buende[w.konto.als_str()].0.contains(&geheim));
    // Unbenutzte Bilder bleiben daheim.
    assert!(!plan.teile.iter().any(|t| t.pfad.contains("unbenutzt")));

    // Ein zweites Hochladen ohne Änderung schickt nichts Neues.
    let nochmal = w.daten.plane_spielerarchiv(JETZT + 10, &Default::default()).unwrap();
    assert!(nochmal.buende.iter().all(|b| b.unveraendert));
    let vorher = server.hochgeladen;
    server.lade_hoch(&w.daten, &nochmal);
    assert_eq!(server.hochgeladen, vorher);
}

#[test]
fn ein_spieler_kann_fremde_teile_nicht_oeffnen() {
    let w = welt();
    let carl = zweites_konto(&w);
    std::fs::write(
        w.bereich.artikel_ordner().join("Welt/Brief.md"),
        artikel(
            "brief0001",
            "Brief an Bena",
            "ereignisse",
            "",
            "",
            "Nur Bena liest vom Schattenpakt.",
        )
        .replace(
            "sicht: alle",
            &format!("sicht:\n  spieler: [{}]", w.konto.als_str()),
        ),
    )
    .unwrap();
    let plan = w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap();
    let bena = offener_bund(&w, bund_von(&plan, &w.konto));
    let carls = offener_bund(&w, bund_von(&plan, &carl));
    let brief = &bena
        .dateien
        .iter()
        .find(|(p, _)| p.ends_with("brief0001.md"))
        .unwrap()
        .1
        .teil;
    assert!(!carls.dateien.values().any(|e| &e.teil == brief));
    assert!(!bund_von(&plan, &carl).teile.contains(brief));
    // Selbst mit dem Teil in der Hand öffnet keiner von Carls Schlüsseln ihn.
    let teil = plan
        .teile
        .iter()
        .find(|t| &t.id == brief)
        .unwrap()
        .verschlossen()
        .unwrap();
    for e in carls.dateien.values() {
        let s = Schluessel::aus(&schutz::aus_hex(&e.schluessel).unwrap()).unwrap();
        assert!(oeffne(&s, &teil, Path::new("x")).is_err());
    }
    // Und Carls Bund lässt sich ohne seinen Kontoschlüssel nicht lesen.
    let pk = w.daten.paketkonto(&carl).unwrap();
    krypto::vergiss_schluessel(schluessel_id(&carl, pk.generation));
    let roh = &bund_von(&plan, &carl).inhalt;
    let l = u32::from_le_bytes(roh[..4].try_into().unwrap()) as usize;
    assert!(krypto::entschluessle(&roh[4 + l..], Path::new("bund")).is_err());
}

#[test]
fn erst_alles_dann_nur_aenderungen_freigaben_und_entzug() {
    let w = welt();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");

    // Erst-Download: alles.
    let alle = server.fehlende(&sp, &w.konto);
    assert!(alle.len() > 5, "{alle:?}");
    let ergebnis = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(ergebnis.welten, vec!["Testwelt".to_string()]);
    assert!(ergebnis.neu > 3);
    assert_eq!(sp.archivstand().as_deref(), Some(ergebnis.stand.as_str()));
    let bereich = sp
        .arbeitsbereiche()
        .unwrap()
        .into_iter()
        .find_map(|e| e.ergebnis.ok())
        .unwrap();
    let graf = bereich.artikel_ordner().join("graf00001.md");
    assert!(
        krypto::datei_ist_verschluesselt(&graf),
        "beim Spieler liegt alles verschlüsselt"
    );
    // Offline lesbar: ohne Server, nur mit seinem Schlüssel.
    assert!(ablage::lies_text(&graf).unwrap().contains("Graf Offen"));
    assert_eq!(
        ablage::lies_bytes(&bereich.medien_ordner().join("orte/offen.png")).unwrap(),
        b"offenes Bild"
    );
    let karte = bereich.medien_ordner().join("karten/xylofant.png");
    assert!(
        !karte.exists(),
        "das geheime Bild liegt nur verschlossen da"
    );
    assert_eq!(
        std::fs::read_dir(sp.wurzel.join(GESPERRT)).unwrap().count(),
        1
    );
    assert!(
        server.fehlende(&sp, &w.konto).is_empty(),
        "nichts fehlt mehr"
    );

    // Eine Änderung: nur dieser eine Teil kommt.
    aendere(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und kennt",
        "treu und fürchtet",
    );
    let plan = w.daten.plane_spielerarchiv(JETZT + 100, &Default::default()).unwrap();
    assert!(!bund_von(&plan, &w.konto).unveraendert);
    server.lade_hoch(&w.daten, &plan);
    let fehlend = server.fehlende(&sp, &w.konto);
    assert_eq!(fehlend.len(), 1, "{fehlend:?}");
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!((e.neu, e.geaendert, e.entfernt), (0, 1, 0));
    assert!(ablage::lies_text(&graf).unwrap().contains("fürchtet"));
    // „Neu für dich“ sammelt seit 12d: Der Graf steht oben, und nur einmal.
    let liste = sp.neu_fuer_dich();
    assert_eq!(
        (
            liste.eintraege[0].titel.as_str(),
            liste.eintraege[0].art.as_str()
        ),
        ("Graf Offen", "geaendert")
    );
    assert_eq!(
        liste
            .eintraege
            .iter()
            .filter(|n| n.titel == "Graf Offen")
            .count(),
        1
    );

    // Die Karte wird frei: Das Bild ist schon da, nur der Schlüssel kommt.
    aendere(&w, "Geheim/Karte.md", "sicht: spielleiter", "sicht: alle");
    let plan = w.daten.plane_spielerarchiv(JETZT + 200, &Default::default()).unwrap();
    let bild = medienteil(&plan, "medien/karten/xylofant.png");
    server.lade_hoch(&w.daten, &plan);
    let fehlend = server.fehlende(&sp, &w.konto);
    // Der Artikel der Karte, dazu der Graf, der jetzt auf sie verweist.
    assert!(!fehlend.is_empty() && fehlend.len() <= 2, "{fehlend:?}");
    assert!(!fehlend.contains(&bild), "das Bild kommt nicht noch einmal");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(
        ablage::lies_bytes(&karte).unwrap(),
        b"geheimes Bild vom xylofant"
    );
    assert_eq!(
        std::fs::read_dir(sp.wurzel.join(GESPERRT)).unwrap().count(),
        0,
        "das verschlossene Bild ist aufgegangen"
    );

    // Entzug: Der Graf ist wieder geheim.
    let graf_vorher = bund_von(&w.daten.plane_spielerarchiv(JETZT + 250, &Default::default()).unwrap(), &w.konto)
        .teile
        .clone();
    aendere(
        &w,
        "Lebewesen/NPC/Graf.md",
        "sicht: alle",
        "sicht: spielleiter",
    );
    let plan = w.daten.plane_spielerarchiv(JETZT + 300, &Default::default()).unwrap();
    server.lade_hoch(&w.daten, &plan);
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert!(e.entfernt >= 1);
    assert!(!graf.exists(), "der entzogene Artikel ist beim Spieler weg");
    // Eine neue Fassung bekommt einen neuen Teil, und den darf er nicht laden.
    aendere(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und fürchtet",
        "treu und hasst",
    );
    let plan = w.daten.plane_spielerarchiv(JETZT + 400, &Default::default()).unwrap();
    let erlaubt = &bund_von(&plan, &w.konto).teile;
    let neue_teile: Vec<&Archivteil> = plan
        .teile
        .iter()
        .filter(|t| !graf_vorher.contains(&t.id) && t.pfad.ends_with("graf00001.md"))
        .collect();
    assert!(neue_teile.iter().all(|t| !erlaubt.contains(&t.id)));
    let bund = offener_bund(&w, bund_von(&plan, &w.konto));
    assert!(!bund.dateien.keys().any(|p| p.ends_with("graf00001.md")));
}

#[test]
fn ein_abgebrochener_download_geht_weiter_ohne_fertiges_neu_zu_laden() {
    let w = welt();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    let alle = server.fehlende(&sp, &w.konto);
    // Abbruch nach drei Teilen.
    assert!(server.gleiche_ab(&sp, &w.konto, 3).is_none());
    assert_eq!(
        sp.archivstand(),
        None,
        "der Stand gilt erst, wenn alles da ist"
    );
    let rest = server.fehlende(&sp, &w.konto);
    assert_eq!(rest.len(), alle.len() - 3);
    assert!(rest.iter().all(|t| alle.contains(t)));
    assert!(server.gleiche_ab(&sp, &w.konto, usize::MAX).is_some());
    assert!(server.fehlende(&sp, &w.konto).is_empty());
}

#[test]
fn ein_fremder_oder_veraenderter_bund_wird_abgelehnt() {
    let w = welt();
    let carl = zweites_konto(&w);
    let plan = w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &plan);
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    // Carls Schlüssel liegt hier im gemeinsamen Bund der Prüfung; trotzdem
    // nimmt Benas App Carls Bund nicht an.
    assert!(matches!(
        sp.beginne_archivabgleich(&server.buende[carl.als_str()].2),
        Err(Fehler::ArchivPasstNicht)
    ));
    let mut kaputt = server.buende[w.konto.als_str()].2.clone();
    let n = kaputt.len() - 5;
    kaputt[n] ^= 1;
    assert!(matches!(
        sp.beginne_archivabgleich(&kaputt),
        Err(Fehler::ArchivPasstNicht)
    ));
    // Ein vertauschter Teil fällt an der Prüfsumme auf.
    let mut a = sp
        .beginne_archivabgleich(&server.buende[w.konto.als_str()].2)
        .unwrap();
    // Ein noch gesperrtes Bild wird nur verschlossen abgelegt und nicht
    // geprüft; der Tausch muss deshalb einen offenen Teil treffen.
    let f: Vec<String> = a
        .fehlende()
        .into_iter()
        .filter(|id| !a.bedarf[id].is_empty())
        .collect();
    let (eins, zwei) = (&f[0], &f[1]);
    assert!(a.lege_ab(&sp, eins, &server.teile[zwei]).is_err());
}

// ---------- Schritt 12d: Live-Inhalte und Hinweise ----------

/// Ändert einen Artikel wie der Editor: über `speichere_datei`, das auch
/// die Zeiten im Kopf setzt.
fn speichere_wie_editor(w: &Welt, rel: &str, von: &str, nach: &str) {
    let pfad = w.bereich.artikel_ordner().join(rel);
    let mut a = Artikel::lies_datei(&pfad).unwrap();
    let alt = a
        .absaetze
        .iter()
        .map(|x| x.text.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(alt.contains(von), "{rel}: {von}");
    for x in &mut a.absaetze {
        x.text = x.text.replace(von, nach);
    }
    // Der Editor speichert nie in derselben Sekunde wie der Aufbau der Welt.
    a.kopf.geaendert = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    a.speichere_datei(&pfad).unwrap();
}

#[test]
fn eine_aenderung_nur_an_geheimem_ergibt_fuer_spieler_nichts_neues() {
    let w = welt();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    let erst = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert!(erst.erster, "der erste Abgleich braucht keinen Hinweis");
    let stand = sp.archivstand();

    // Nur der geheime Absatz ändert sich; Datei und Zeiten der Spielleitung schon.
    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "plant den Umsturz",
        "plant die Krönung",
    );
    let plan = w.daten.plane_spielerarchiv(JETZT + 100, &Default::default()).unwrap();
    assert!(
        bund_von(&plan, &w.konto).unveraendert,
        "für Bena ist nichts anders, auch nicht die Zeit im Kopf"
    );
    server.lade_hoch(&w.daten, &plan);
    assert!(server.fehlende(&sp, &w.konto).is_empty());
    assert_eq!(server.buende[w.konto.als_str()].1, stand.clone().unwrap());

    // Eine sichtbare Änderung: genau ein Hinweis, und die Zeit ist die neue.
    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und kennt",
        "treu und fürchtet",
    );
    let plan = w.daten.plane_spielerarchiv(JETZT + 200, &Default::default()).unwrap();
    assert!(!bund_von(&plan, &w.konto).unveraendert);
    server.lade_hoch(&w.daten, &plan);
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert!(!e.erster);
    assert_eq!(e.geaendert, 1);
    assert_eq!(e.neuigkeiten.len(), 1, "{:?}", e.neuigkeiten);
    assert_eq!(e.neuigkeiten[0].titel, "Graf Offen");
    assert_eq!(e.neuigkeiten[0].zeit, JETZT);
    let bereich = sp
        .arbeitsbereiche()
        .unwrap()
        .into_iter()
        .find_map(|x| x.ergebnis.ok())
        .unwrap();
    let graf = Artikel::lies_datei(&bereich.artikel_ordner().join("graf00001.md")).unwrap();
    assert_ne!(
        graf.kopf.geaendert.as_second(),
        1_700_000_000,
        "die Zeit ist die vom Speichern"
    );
}

#[test]
fn eine_kleine_aenderung_kommt_an_aber_ohne_hinweis() {
    let w = welt();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let vorher = sp.neu_fuer_dich().eintraege.len();

    w.daten.merke_leise("graf00001", true, JETZT + 50).unwrap();
    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und kennt",
        "treu und kent",
    );
    let plan = w.daten.plane_spielerarchiv(JETZT + 100, &Default::default()).unwrap();
    server.lade_hoch(&w.daten, &plan);
    w.daten.vergiss_leise(JETZT + 100).unwrap();
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(e.geaendert, 1, "die Änderung ist da");
    assert!(e.neuigkeiten.is_empty(), "aber ohne Hinweis");
    assert_eq!(sp.neu_fuer_dich().eintraege.len(), vorher);

    // Danach ist die nächste Änderung wieder eine normale.
    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und kent",
        "treu und kennt",
    );
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 200, &Default::default()).unwrap());
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(e.neuigkeiten.len(), 1);
    // Ein normales Speichern hebt ein leises auf.
    w.daten.merke_leise("graf00001", true, JETZT + 300).unwrap();
    w.daten
        .merke_leise("graf00001", false, JETZT + 301)
        .unwrap();
    assert!(w.daten.lies_leise().artikel.is_empty());
}

#[test]
fn neu_fuer_dich_sammelt_und_zeigt_nur_was_er_sehen_darf() {
    let w = welt();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();

    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und kennt",
        "treu und fürchtet",
    );
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 100, &Default::default()).unwrap());
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    aendere(&w, "Geheim/Karte.md", "sicht: spielleiter", "sicht: alle");
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 200, &Default::default()).unwrap());
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let liste = sp.neu_fuer_dich();
    // Die Karte und der Graf, der jetzt auf sie verweist, kamen zuletzt.
    let oben: Vec<&str> = liste.eintraege[..2]
        .iter()
        .map(|n| n.titel.as_str())
        .collect();
    assert!(
        oben.contains(&"Xylofant-Karte"),
        "das Neueste oben: {oben:?}"
    );
    assert_eq!(
        liste
            .eintraege
            .iter()
            .filter(|n| n.titel == "Graf Offen")
            .count(),
        1,
        "jeder Artikel nur einmal"
    );

    // Der Graf wird wieder geheim: Er verschwindet auch aus der Liste.
    aendere(
        &w,
        "Lebewesen/NPC/Graf.md",
        "sicht: alle",
        "sicht: spielleiter",
    );
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 300, &Default::default()).unwrap());
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let liste = sp.neu_fuer_dich();
    assert!(
        !liste.eintraege.iter().any(|n| n.titel == "Graf Offen"),
        "{liste:?}"
    );
    let alles = format!("{liste:?}").to_lowercase();
    assert!(!alles.contains("umsturz"));
}

#[test]
fn die_zahl_offener_aenderungen_zaehlt_artikel_seit_dem_letzten_senden() {
    let w = welt();
    let carl = zweites_konto(&w);
    let plan = w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap();
    assert_eq!(w.daten.offene_aenderungen(&plan), None, "noch nie gesendet");
    w.daten.merke_gesendet(&plan).unwrap();
    assert_eq!(
        w.daten
            .offene_aenderungen(&w.daten.plane_spielerarchiv(JETZT + 1, &Default::default()).unwrap()),
        Some(0)
    );

    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und kennt",
        "treu und fürchtet",
    );
    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und fürchtet",
        "treu und hasst",
    );
    // Geheimes zählt nicht mit.
    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "plant den Umsturz",
        "plant die Krönung",
    );
    let plan = w.daten.plane_spielerarchiv(JETZT + 2, &Default::default()).unwrap();
    assert_eq!(
        w.daten.offene_aenderungen(&plan),
        Some(1),
        "ein Artikel, auch für zwei Konten"
    );
    aendere(&w, "Geheim/Karte.md", "sicht: spielleiter", "sicht: alle");
    let plan = w.daten.plane_spielerarchiv(JETZT + 3, &Default::default()).unwrap();
    // Die Karte wird frei; der Graf war schon offen geändert und verweist jetzt
    // zusätzlich sichtbar auf sie: zusammen zwei Artikel.
    assert_eq!(w.daten.offene_aenderungen(&plan), Some(2));
    assert!(!bund_von(&plan, &carl).teile.is_empty());
    w.daten.merke_gesendet(&plan).unwrap();
    assert_eq!(
        w.daten
            .offene_aenderungen(&w.daten.plane_spielerarchiv(JETZT + 4, &Default::default()).unwrap()),
        Some(0)
    );
}

#[test]
fn die_hauptmenue_hintergruende_kommen_beim_spieler_an() {
    let w = welt();
    let quelle = w._tmp.path().join("Nachtlager.png");
    std::fs::write(&quelle, b"kein echtes Bild, nur Bytes").unwrap();
    w.daten.uebernimm_menue_hintergrund(&quelle, "Kampagne").unwrap();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    assert!(server.gleiche_ab(&sp, &w.konto, usize::MAX).is_some());
    let bei_ihm = sp.alle_menue_hintergruende();
    assert_eq!(bei_ihm.len(), 1, "{bei_ihm:?}");
    assert_eq!(bei_ihm[0].pfad.file_name().unwrap(), "Nachtlager.png");
    assert_eq!(bei_ihm[0].markierung, "Kampagne", "die Liste reist mit");
    assert_eq!(
        crate::ablage::lies_bytes(&bei_ihm[0].pfad).unwrap(),
        b"kein echtes Bild, nur Bytes"
    );
}

#[test]
fn spieler_bekommen_statt_eines_videos_nur_das_standbild() {
    let w = welt();
    let lege = |name: &str, inhalt: &[u8]| {
        let p = w._tmp.path().join(name);
        std::fs::write(&p, inhalt).unwrap();
        p
    };
    w.daten.uebernimm_menue_hintergrund(&lege("Ohne.mp4", b"film ohne"), "").unwrap();
    let video = w.daten.uebernimm_menue_hintergrund(&lege("Sturm.webm", b"film"), "Kampagne").unwrap();
    w.daten.uebernimm_menue_hintergrund(&lege("Burg.png", b"burg"), "").unwrap();
    w.daten.setze_standbild(&video, &lege("still.jpg", b"still")).unwrap();
    let plan = w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &plan);
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let bei_ihm: Vec<_> = sp
        .alle_menue_hintergruende()
        .into_iter()
        .map(|h| (h.pfad.file_name().unwrap().to_string_lossy().into_owned(), h.art, h.markierung))
        .collect();
    let bild = crate::hauptmenue::Medienart::Bild;
    assert_eq!(bei_ihm, [("Sturm.webm.jpg".to_string(), bild, "Kampagne".to_string()), ("Burg.png".to_string(), bild, String::new())]);
    let liste = String::from_utf8(crate::ablage::lies_bytes(&sp.menue_ordner().join("hintergruende.toml")).unwrap()).unwrap();
    assert!(!liste.contains("Ohne.mp4") && !liste.contains("\"Sturm.webm\""), "{liste}");
}

/// F1, F3, F5 (0.6.27): Was ein Spieler nicht bekommt, liegt nicht bei ihm, auch nicht sein Name.
#[test]
fn gesperrte_hintergruende_kommen_nur_zu_wem_sie_sollen() {
    use crate::aussehensfreigaben::{MENUE, kennung};
    use crate::spielerwelt::{Freigabe, Verweis, Weltordner};
    let w = welt();
    let carl = zweites_konto(&w);
    for (name, inhalt) in [("Burg.png", "burg"), ("Verrat im Turm.png", "turm")] {
        let p = w._tmp.path().join(name);
        std::fs::write(&p, inhalt).unwrap();
        w.daten.uebernimm_menue_hintergrund(&p, "").unwrap();
    }
    let ordner = Weltordner::neu(&w.daten).unwrap();
    let setze = |fuer: &[&Kennung]| {
        let da = ordner.lies().unwrap();
        let mut neu = da.clone();
        let fuer = fuer.iter().map(|k| Verweis { id: k.to_string(), ..Default::default() }).collect();
        neu.freigaben = vec![Freigabe { id: kennung(MENUE, "Verrat im Turm.png"), art: MENUE.into(), name: "Verrat im Turm.png".into(), fuer, ..Default::default() }];
        ordner.speichere_akten(&da, &neu, crate::bogen::Schreiber { wer: "spielleitung", geraet: "g" }).unwrap();
    };
    let mut server = Server::default();
    let (bena, bei_carl) = (spielerordner(&w, &w.konto, "Bei Bena"), spielerordner(&w, &carl, "Bei Carl"));
    let mut runde = |jetzt: u64| {
        server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(jetzt, &Default::default()).unwrap());
        [(&bena, &w.konto), (&bei_carl, &carl)].map(|(sp, k)| {
            server.gleiche_ab(sp, k, usize::MAX).unwrap();
            sp.alle_menue_hintergruende().into_iter().map(|h| h.pfad.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>()
        })
    };
    let alle = vec!["Burg.png".to_string(), "Verrat im Turm.png".to_string()];
    setze(&[&carl]);
    assert_eq!(runde(JETZT), [vec!["Burg.png".to_string()], alle.clone()]);
    for datei in std::fs::read_dir(bena.menue_ordner()).unwrap().filter_map(|d| d.ok()).filter(|d| d.path().is_file()) {
        let text = String::from_utf8_lossy(&crate::ablage::lies_bytes(&datei.path()).unwrap()).to_lowercase();
        assert!(!text.contains("verrat") && !text.contains("turm"), "LECK in {:?}: {text}", datei.file_name());
    }
    // Entzogen und neu vergeben: Bei Carl verschwindet er, bei Bena erscheint er.
    setze(&[&w.konto]);
    assert_eq!(runde(JETZT + 1), [alle, vec!["Burg.png".to_string()]]);
    assert!(!bei_carl.menue_ordner().join("Verrat im Turm.png").exists());
}

#[test]
fn ein_freigeschaltetes_video_kommt_an_die_4k_fassung_nie() {
    use crate::hauptmenue::Listeneintrag;
    let w = welt();
    let lege = |name: &str, inhalt: &[u8]| {
        let p = w._tmp.path().join(name);
        std::fs::write(&p, inhalt).unwrap();
        p
    };
    let offen = w.daten.uebernimm_menue_hintergrund(&lege("Offen.mp4", b"film offen"), "").unwrap();
    let zu = w.daten.uebernimm_menue_hintergrund(&lege("Geheim.mp4", b"film geheim"), "").unwrap();
    for (v, n) in [(&offen, "o"), (&zu, "z")] {
        w.daten.setze_standbild(v, &lege(&format!("{n}.jpg"), n.as_bytes())).unwrap();
        w.daten.setze_vierk(v, &lege(&format!("{n}4k.mp4"), b"film in 4k")).unwrap();
    }
    let schalte = |an: bool| {
        w.daten.ordne_menue_hintergruende(vec![Listeneintrag { spieler: an, ..Listeneintrag::neu("Offen.mp4", true, "") }]).unwrap();
    };
    schalte(true);
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let bei_ihm = || {
        sp.alle_menue_hintergruende()
            .into_iter()
            .map(|h| (h.pfad.file_name().unwrap().to_string_lossy().into_owned(), h.standbild.is_some(), h.vierk.is_some()))
            .collect::<Vec<_>>()
    };
    assert_eq!(bei_ihm(), [("Offen.mp4".to_string(), true, false), ("Geheim.mp4.jpg".to_string(), false, false)]);
    assert!(!sp.menue_ordner().join("4k").exists() && !sp.menue_ordner().join("Geheim.mp4").exists());

    // Wieder abgeschaltet, verschwindet das Video beim nächsten Abgleich.
    schalte(false);
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 1, &Default::default()).unwrap());
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(bei_ihm(), [("Offen.mp4.jpg".to_string(), false, false), ("Geheim.mp4.jpg".to_string(), false, false)]);
    assert!(!sp.menue_ordner().join("Offen.mp4").exists());
}

#[test]
fn eine_lange_fassung_laedt_ein_spieler_nur_auf_wunsch() {
    use crate::hauptmenue::Listeneintrag;
    let w = welt();
    let film = w._tmp.path().join("Offen.mp4");
    std::fs::write(&film, b"kurzer film").unwrap();
    let video = w.daten.uebernimm_menue_hintergrund(&film, "").unwrap();
    let ordner = w._tmp.path().join("Lang");
    std::fs::create_dir(&ordner).unwrap();
    for (n, i) in [("film.mp4", "langer film"), ("film-4k.mp4", "langer film in 4k"), ("szene.json", "{}"), ("bild.png", "blatt")] {
        std::fs::write(ordner.join(n), i).unwrap();
    }
    w.daten.setze_lang(&video, &ordner).unwrap();
    let schalte = |an: bool| {
        w.daten.ordne_menue_hintergruende(vec![Listeneintrag { spieler: an, ..Listeneintrag::neu("Offen.mp4", true, "") }]).unwrap();
    };
    let mut server = Server::default();
    let sende = |jetzt: u64, server: &mut Server| server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(jetzt, &Default::default()).unwrap());
    sende(JETZT, &mut server);
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert!(sp.langfassungen_im_angebot().is_empty(), "nicht freigeschaltet, nicht angeboten");
    assert!(sp.wuensche_langfassung("Offen.mp4", true).is_err());

    schalte(true);
    sende(JETZT + 1, &mut server);
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let hier = sp.menue_ordner().join("Offen.mp4");
    assert!(hier.is_file() && sp.lang_zu(&hier).is_none(), "ungefragt kommt nur die kurze");
    assert_eq!(sp.langfassungen_im_angebot(), BTreeMap::from([("Offen.mp4".to_string(), (18, false))]));

    // Auf Wunsch: alles außer der 4K-Fassung, und der Stand gilt danach wieder.
    sp.wuensche_langfassung("Offen.mp4", true).unwrap();
    assert_eq!(server.fehlende(&sp, &w.konto).len(), 3);
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(sp.archivstand(), Some(e.stand));
    let lang = sp.lang_zu(&hier).unwrap();
    assert_eq!((crate::ablage::lies_bytes(&lang.film).unwrap(), lang.vierk, lang.szene.is_some()), (b"langer film".to_vec(), None, true));
    assert!(server.fehlende(&sp, &w.konto).is_empty());

    // Ein Wunsch während eines Abgleichs geht nicht verloren.
    let a = sp.beginne_archivabgleich(&server.buende[w.konto.als_str()].2).unwrap();
    sp.wuensche_langfassung("Offen.mp4", false).unwrap();
    a.schliesse(&sp, JETZT).unwrap();
    assert_eq!(sp.archivstand().as_deref(), Some("nachsehen"));
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert!(sp.lang_zu(&hier).is_none() && hier.is_file());

    // Nimmt die Spielleitung das Video zurück, verschwindet auch die lange.
    sp.wuensche_langfassung("Offen.mp4", true).unwrap();
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    schalte(false);
    sende(JETZT + 2, &mut server);
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert!(!sp.menue_ordner().join("lang/Offen.mp4/film.mp4").exists());
    assert!(sp.langfassungen_im_angebot().is_empty());
}

#[test]
fn nur_neue_tags_oder_schlagworte_ergeben_keinen_hinweis() {
    let w = welt();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();

    let pfad = w.bereich.artikel_ordner().join("Lebewesen/NPC/Graf.md");
    let mut a = Artikel::lies_datei(&pfad).unwrap();
    a.kopf.tags = vec!["Adel".into()];
    a.kopf.schlagworte = vec!["Graf".into(), "treu".into()];
    a.kopf.geaendert = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    a.speichere_datei(&pfad).unwrap();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 100, &Default::default()).unwrap());
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(e.geaendert, 1, "die Tags kommen an");
    assert!(e.neuigkeiten.is_empty(), "aber ohne Hinweis: {:?}", e.neuigkeiten);

    // Eine echte Änderung meldet sich weiter.
    speichere_wie_editor(&w, "Lebewesen/NPC/Graf.md", "treu und kennt", "treu und kannte");
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 200, &Default::default()).unwrap());
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(e.neuigkeiten.len(), 1);
}

#[test]
fn eine_freigabe_meldet_nur_den_freigegebenen_artikel() {
    let w = welt();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let titel = |e: &Archivergebnis| {
        e.neuigkeiten
            .iter()
            .map(|n| (n.titel.clone(), n.art.clone()))
            .collect::<Vec<_>>()
    };

    // Der Graf verweist auf die Karte. Wird sie frei, bekommt er einen
    // sichtbaren Verweis, aber neu ist nur die Karte (E-143).
    aendere(&w, "Geheim/Karte.md", "sicht: spielleiter", "sicht: alle");
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 100, &Default::default()).unwrap());
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!((e.neu, e.geaendert), (1, 1), "der neue Verweis kommt an");
    let neu = titel(&e);
    assert_eq!(neu.len(), 1, "{neu:?}");
    assert_eq!(neu[0].1, "neu");

    // Ebenso, wenn sie wieder verschwindet.
    aendere(&w, "Geheim/Karte.md", "sicht: alle", "sicht: spielleiter");
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 200, &Default::default()).unwrap());
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert!(titel(&e).is_empty(), "{:?}", titel(&e));

    // Ändert sich zugleich wirklich etwas am Grafen, meldet er sich auch.
    aendere(&w, "Geheim/Karte.md", "sicht: spielleiter", "sicht: alle");
    speichere_wie_editor(
        &w,
        "Lebewesen/NPC/Graf.md",
        "treu und kennt",
        "treu und kannte",
    );
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 300, &Default::default()).unwrap());
    let e = server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(titel(&e).len(), 2, "{:?}", titel(&e));
}

/// 0.4.7: Alle Stücke der Menümusik reisen mit, und was Linus entfernt,
/// verschwindet auch beim Spieler.
#[test]
fn die_menuemusik_kommt_beim_spieler_an() {
    let w = welt();
    let ordner = w.daten.menue_musik_ordner();
    std::fs::create_dir_all(&ordner).unwrap();
    crate::ablage::schreibe_atomar(&ordner.join("Aufbruch.mp3"), b"erstes Lied").unwrap();
    crate::ablage::schreibe_atomar(&ordner.join("Rast.ogg"), b"zweites Lied").unwrap();
    std::fs::write(ordner.join("Notiz.txt"), b"keine Musik").unwrap();
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    let sp = spielerordner(&w, &w.konto, "Bei Bena");
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let namen = |d: &Datenordner| d.menue_musik().iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
    assert_eq!(namen(&sp), ["Aufbruch.mp3", "Rast.ogg"]);
    assert_eq!(crate::ablage::lies_bytes(&sp.menue_musik()[0]).unwrap(), b"erstes Lied");
    assert!(!sp.menue_musik_ordner().join("Notiz.txt").exists());

    std::fs::remove_file(ordner.join("Rast.ogg")).unwrap();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT + 100, &Default::default()).unwrap());
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    assert_eq!(namen(&sp), ["Aufbruch.mp3"]);
}

/// 0.4.7: Das Weltdatum aus Kanka kommt an, ohne dass es jemand einträgt;
/// gemerkte Suchen der Spielleitung kommen nicht an (E-191).
#[test]
fn weltdatum_kommt_an_gemerkte_suchen_nicht() {
    for sicht in ["alle", "spielleiter"] {
        let w = welt();
        let kalender = artikel(
            "aaazeit01",
            "Zeitlauf",
            "welt-zeit",
            "Kalender",
            "herkunft:\n  daten:\n    date: 1252-3-22\nkalender:\n  monate:\n  - { name: Eins, tage: 30 }\n  - { name: Zwei, tage: 30 }\n  - { name: Drei, tage: 30 }\n",
            "",
        )
        .replace("sicht: alle", &format!("sicht: {sicht}"));
        let ziel = w.bereich.artikel_ordner().join("Welt-Zeit/Kalender/Zeitlauf.md");
        std::fs::create_dir_all(ziel.parent().unwrap()).unwrap();
        crate::ablage::schreibe_atomar(&ziel, kalender.as_bytes()).unwrap();
        let alt = w.daten.arbeitsbereich(w.bereich.angaben.id.als_str()).unwrap().angaben;
        let mut angaben = alt.einstellungen;
        angaben.wiki.standardkalender = Some("aaazeit01".into());
        angaben.wiki.suchen.push(crate::wiki::GemerkteSuche { name: "Verräter im Rat".into(), anfrage: Default::default(), alle_bereiche: false });
        w.daten.aendere_arbeitsbereich(alt.id.als_str(), &alt.name, alt.art, angaben).unwrap();
        let mut server = Server::default();
        server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
        let sp = spielerordner(&w, &w.konto, "Bei Bena");
        server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
        let bei_ihm = sp.arbeitsbereiche().unwrap().into_iter().find_map(|e| e.ergebnis.ok()).unwrap();
        let einst = &bei_ihm.angaben.einstellungen.wiki;
        assert!(einst.suchen.is_empty());
        let mut v = crate::wiki::Verzeichnis::neu(bei_ihm.artikel_ordner());
        v.aktualisiere().unwrap();
        let aufbau = bei_ihm.aufbau().unwrap();
        let medien = bei_ihm.medien_ordner();
        let datum = crate::wiki::Wiki::neu(&v, &aufbau, &medien).gegenwart(einst).map(|(d, _)| d);
        let erwartet = (sicht == "alle").then(|| crate::zeit::Weltdatum::tag(1252, 3, 22));
        assert_eq!(datum, erwartet, "ein geheimer Kalender verrät nichts");
        // Bei der Spielleitung bleibt alles, wie es war.
        let hier = w.daten.arbeitsbereich(w.bereich.angaben.id.als_str()).unwrap().angaben.einstellungen.wiki;
        assert_eq!((hier.suchen.len(), hier.gegenwart), (1, None));
    }
}

/// Bricht ein Laden ab und wird danach etwas geheim, liegt am Ende nichts
/// davon mehr beim Spieler. Seine eigenen Dateien bleiben.
#[test]
fn nach_einem_abgebrochenen_laden_bleibt_nichts_uebrig() {
    for schon_einmal_geladen in [false, true] {
        let w = welt();
        let sp = spielerordner(&w, &w.konto, "Bena");
        let mut server = Server::default();
        if schon_einmal_geladen {
            server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
            server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
        }
        let turm = w.bereich.artikel_ordner().join("Welt/Turm.md");
        ablage::schreibe_atomar(&turm, artikel("turmort01", "Turmort", "welt", "Orte", "bild: orte/turm.png\n", "Turmtext.").as_bytes()).unwrap();
        ablage::schreibe_atomar(&w.bereich.medien_ordner().join("orte/turm.png"), b"Turmbild").unwrap();
        server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());

        // Alles kommt an, nur das letzte Teil nicht: Das Laden bricht ab.
        let welt = w.bereich.ordnername();
        let (artikeldatei, bild) = (sp.wurzel.join(&welt).join("artikel/turmort01.md"), sp.wurzel.join(&welt).join("medien/orte/turm.png"));
        let bund = &server.buende[w.konto.als_str()].2;
        let mut a = sp.beginne_archivabgleich(bund).unwrap();
        let mut offen = a.fehlende();
        let mitte = offen.len() - 1;
        for id in offen.drain(..) {
            if artikeldatei.is_file() && bild.is_file() || a.fehlende().len() == 1 {
                break;
            }
            a.lege_ab(&sp, &id, &server.teile[&id]).unwrap();
        }
        drop(a);
        assert!(artikeldatei.is_file() || bild.is_file(), "{mitte}: etwas liegt schon da");
        let eigen = [sp.wurzel.join(&welt).join("lese-ecke/meins.toml"), sp.wurzel.join("entwurf-eigen.txt")];
        for e in &eigen {
            ablage::schreibe_atomar(e, b"eigen").unwrap();
        }

        // Inzwischen ist der Turm geheim.
        aendere(&w, "Welt/Turm.md", "sicht: alle", "sicht: spielleiter");
        server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
        server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
        assert!(!artikeldatei.exists() && !bild.exists(), "{schon_einmal_geladen}");
        for e in &eigen {
            assert!(e.is_file(), "Eigenes bleibt");
        }
        // Genau die Dateien des Bundes liegen da.
        let plan = w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap();
        let bund = offener_bund(&w, bund_von(&plan, &w.konto));
        for ordner in ["artikel", "medien"] {
            for d in crate::archiv::sammle(&sp.wurzel.join(&welt).join(ordner), &|_| false).unwrap() {
                assert!(bund.dateien.contains_key(&format!("{welt}/{ordner}/{}", d.rel)), "{ordner}/{}", d.rel);
            }
        }
        assert!(sp.lies_archivstand().angefangen.is_empty());
    }
}

/// Verschwindet eine ganze Welt nach einem abgebrochenen ersten Laden,
/// bleibt auch von ihr nichts.
#[test]
fn eine_verschwundene_welt_hinterlaesst_nichts() {
    let w = welt();
    let sp = spielerordner(&w, &w.konto, "Bena");
    let mut server = Server::default();
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    assert!(server.gleiche_ab(&sp, &w.konto, 8).is_none(), "abgebrochen");
    for d in crate::archiv::sammle(&w.bereich.artikel_ordner(), &|_| false).unwrap() {
        let t = ablage::lies_text(&d.pfad).unwrap();
        ablage::schreibe_atomar(&d.pfad, t.replace("sicht: alle", "sicht: spielleiter").as_bytes()).unwrap();
    }
    server.lade_hoch(&w.daten, &w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap());
    server.gleiche_ab(&sp, &w.konto, usize::MAX).unwrap();
    let uebrig = crate::archiv::sammle(&sp.wurzel, &|_| false).unwrap();
    assert!(!uebrig.iter().any(|d| d.rel.contains("/artikel/") || d.rel.contains("/medien/") || d.rel.starts_with("gesperrt/")), "{:?}", uebrig.iter().map(|d| &d.rel).collect::<Vec<_>>());
}
