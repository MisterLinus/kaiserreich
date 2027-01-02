//! Wer welchen Befehl aufrufen darf (P-14, Schritt 4c).
//!
//! Jeder Befehl der Oberfläche läuft durch [`darf`]. Die Spielleitung darf
//! alles. Jeder andere Betrachter darf nur die Befehle aus [`FUER_SPIELER`]:
//! lesen, anmelden und das eigene Fenster bedienen. Alles andere, also jedes
//! Speichern, Löschen, Importieren und das Debug-Menü, lehnt der Kern ab,
//! auch wenn die Oberfläche einmal fälschlich einen Knopf zeigt. Ein neuer
//! Befehl ist damit von selbst nur für die Spielleitung, bis er hier steht.
//!
//! Die lesenden Befehle bekommen für Spieler nur die Sicht des Betrachters
//! (siehe `Verzeichnis::fuer` im Kern); Geheimes verlässt den Kern nicht.

use kaiserreich_kern::sicht::Betrachter;

/// Die Befehle, die auch Spieler aufrufen dürfen.
pub(crate) const FUER_SPIELER: &[&str] = &[
    // App und Anmeldung
    "app_info",
    "arbeitsbereiche",
    "schutz_stand",
    "schutz_anmelden",
    "schutz_merken_beenden",
    "sperren",
    // Das eigene Spielerkonto (Schritt 8). Diese Befehle wirken nur auf das
    // Konto, mit dem jemand angemeldet ist.
    "spieler_anmelden",
    "spieler_passwort_vergessen",
    "spieler_konto",
    "spieler_passwort_aendern",
    "spieler_email",
    "spieler_zweifaktor_beginnen",
    "spieler_zweifaktor_bestaetigen",
    "spieler_zweifaktor_entfernen",
    // Konto über den Server (Schritt 12b): Einladung, Passwort per Mail,
    // die eigenen Geräte und ob ein Pflicht-Update ansteht.
    "spieler_server",
    "spieler_einladung_pruefen",
    "spieler_einladung_annehmen",
    "spieler_reset_anfordern",
    "spieler_reset",
    "spieler_geraete",
    "spieler_geraet_umbenennen",
    "spieler_geraete_abmelden",
    "spieler_lage",
    "spieler_alte_daten_oeffnen",
    "pflichtversion",
    // Das gemeinsame Archiv (Schritt 12c): den eigenen Stand vom Server
    // holen und sehen, wie weit das ist. Hochladen darf nur die Spielleitung.
    "archiv_lage",
    "spieler_archiv_abgleichen",
    // Lädt oder entfernt die lange Fassung eines Hintergrunds, nur bei sich (0.5.4).
    "spieler_langfassung",
    // Live-Inhalte (Schritt 12d): wie lange Hinweise stehen bleiben (nur
    // dieses Gerät) und die Neuerungen der App-Version für „Neu für dich“.
    "hinweisdauer_setzen",
    "statistikkacheln_setzen",
    "bogenplaetze_setzen",
    // Der eigene Bogen als PDF (0.6.26): druckt nur, was ohnehin im Fenster steht.
    "bogen_als_pdf",
    "app_versionsnotizen",
    "app_patchnotes",
    // Die persönliche Cloud (Schritt 12e): nur die eigene. Feed und Notizen
    // der Spieler (`cloud_konten`) sieht nur die Spielleitung.
    "cloud_stand",
    "cloud_einstellen",
    "cloud_abgleichen",
    // Die eigenen Charakterbögen (0.6.4). Jeder Befehl prüft, dass der Bogen
    // dem Konto gehört. Umhängen, Verlauf, geteilte Zauber und das Ändern
    // der Regeln bleiben der Spielleitung.
    // 0.6.8: Kampagnen, so wie die Spielleitung sie diesem Konto zeigt.
    "kampagnen_stand",
    "kampagne_datei",
    "kampagne_bitte",
    // 0.6.9: Dateien, die die eigene Sicht nennt, und der eigene Blog.
    "kampagne_ablage_zeigen",
    "kampagne_ablage_oeffnen",
    "kampagne_ablage_sichern",
    "blog_stand",
    // 0.6.12: eigene Einträge in einem Buch der Kampagne.
    "buch_stand",
    // 0.6.28: das eigene Tagebuch in einer Kampagne.
    "tagebuch_stand",
    "tagebuch_datum",
    "tagebuch_speichern",
    "tagebuch_loeschen",
    "tagebuch_entscheiden",
    "tagebuch_entwurf",
    // 0.6.17: eigene Zeichnungen auf einem Blatt, das die Spielleitung dafür freigab.
    "blatt_stand",
    "blatt_speichern",
    // Unterschriften (0.6.14): nur am eigenen Bogen.
    "unterschriften_eigene",
    "unterschrift_abgeben",
    "unterschrift_vorlage",
    "unterschrift_vorlage_zurueck",
    "buch_eintrag_speichern",
    "buch_eintrag_loeschen",
    "blog_beitrag_speichern",
    "blog_beitrag_loeschen",
    "blog_bild_waehlen",
    "boegen_liste",
    "bogen_lesen",
    "welt_stand",
    "welt_bild",
    "welt_fest",
    // Nur an eigenen Bögen (0.6.26).
    "fest_kopievorschau",
    "fest_kopieren",
    "bogen_lebenslauf",
    "welt_blume",
    "welt_profil",
    "bogen_anlegen",
    "bogen_alten_lesen",
    "bogen_excel_vergleichen",
    "bogen_excel_auffrischen",
    "bogen_bei_level",
    "bogen_kacheln_lesen",
    "bogen_kacheln_sichern",
    "bogen_alten_anlegen",
    "bogen_speichern",
    "bogen_kopieren",
    "bogen_wegwerfen",
    "bogen_bild_waehlen",
    // PDFs nur an eigenen Bögen; lesen auch, was die eigene Sicht nennt (0.6.26).
    "bogen_pdf_waehlen",
    "bogen_pdf_pfad",
    "bogen_bild",
    "bogen_pruefen",
    "bogen_aufstieg",
    "bogenreise_stand",
    "live_verbunden",
    "bogenreise_jetzt",
    "regelwerk_stand",
    // Feedback an die Spielleitung (Schritt 12g): nur schicken. Lesen,
    // abholen und löschen (`feedback_liste` usw.) bleibt der Spielleitung.
    "feedback_bildschirmfoto",
    "feedback_bild_einfuegen",
    "feedback_bild_entfernen",
    "feedback_entwurf_verwerfen",
    "feedback_senden",
    "feedback_ausgang_stand",
    // Kommentare unter Artikeln (0.5.3): lesen, was er sehen darf, und die
    // eigenen schreiben oder löschen. Freigeben (`postfach_…`) darf nur die
    // Spielleitung.
    "artikel_kommentare",
    "kommentar_freigaben",
    "kommentar_schreiben",
    "kommentar_loeschen",
    // Wiki-Statistiken (Schritt 13): die Seite und die Listen dahinter.
    // Werkstatt-Listen lehnt der Befehl für Spieler selbst ab.
    // Kaiserle (0.4.6): spielen, nicht ausschließen.
    "raetsel_seite",
    "raetsel_raten",
    "raetsel_aufloesung",
    "raetsel_abgleichen",
    "raetsel_vorschlaege",
    // Die Spiele neben Kaiserle (0.6.24).
    "spiele_seite",
    "spiele_hoeher",
    "spiele_hoeher_antworten",
    "spiele_raten",
    "spiele_raten_antworten",
    "spiele_namen",
    "spiele_kartenbild",
    "spiele_ratebild",
    "spiele_zeitstrahl",
    "spiele_zeitstrahl_beginnen",
    "spiele_zeitstrahl_legen",
    "spiele_blind",
    "spiele_blind_zahl",
    "spiele_blind_beginnen",
    "spiele_blind_code",
    "spiele_blind_setzen",
    "spiele_blind_abbrechen",
    "spiele_blind_loeschen",
    "spiele_rangliste",
    // Seit 0.6.25; einlesen darf nur die Spielleitung.
    "spiele_wettlauf",
    "spiele_wettlauf_schritt",
    "spiele_jahr",
    "spiele_jahr_schaetzen",
    "spiele_vierer",
    "spiele_vierer_pruefen",
    "spiele_abgleichen",
    "wiki_statistik",
    "wiki_statistik_liste",
    "wiki_statistik_text",
    // Der Datensammler (Schritt 13) zählt still mit, was der Spieler liest
    // und ob er den Kalender öffnet. Jahresrückblick und Zähler bleiben
    // der Spielleitung.
    "sammler_gelesen",
    "sammler_kalender",
    "sammler_zuletzt",
    "sammler_oft",
    // Ein Formular für alle (Schritt 9): wohin ein Name gehört, und die
    // Anmeldung, die mit „Angemeldet bleiben“ bereitliegt.
    "schutz_ist_spielleitung",
    "schutz_gemerkt_anmelden",
    // Die Spieleransicht verlassen. Der Befehl prüft selbst, dass die
    // Spielleitung angemeldet ist; ein Spieler kommt damit nirgends hin.
    "ansicht_als",
    // Wo die Daten liegen, für die Anzeige im Fenster
    "datenort",
    // Fenster, Aussehen und Tabs dieses Geräts
    "aussehen",
    "aussehen_frei",
    "bedienung",
    "hauptmenue",
    "fenster_wiederherstellen",
    "fenster_merken",
    "fenstermodus_setzen",
    "fenster_aktion",
    "fenster_ungespeichert",
    "fenster_anderswo_ungespeichert",
    "fenster_schliessfrage",
    "fenster_loesen",
    "fenster_andocken",
    "seitenleiste_merken",
    "sitzung",
    "sitzung_speichern",
    // Fehler der Oberfläche melden
    "fehler_melden",
    "protokoll_melden",
    // Das Wiki lesen, immer in der Sicht des Betrachters
    "oeffne_adresse",
    "wiki_uebersicht",
    "wiki_suche",
    "wiki_suchfilter",
    "wiki_liste",
    "wiki_artikel",
    // 0.4.1: Bilder, die er sieht, darf ein Spieler bei sich ablegen.
    "wiki_bild_sichern",
    // 0.6.5: eigene Notizen am Charakter formatiert zeigen. Verweise zeigen nur, was er sieht.
    "wiki_vorschau",
    "wiki_zuletzt",
    "wiki_kinder",
    "wiki_zufall",
    "wiki_lebende_liste",
    "wiki_listenblock",
    "wiki_listenabfrage",
    "wiki_stammbaum",
    "wiki_historikbaum",
    "wiki_historik_tage",
    "wiki_kalenderblatt",
    "wiki_kalenderdatum",
    // Die eigene Lese-Ecke mit Favoriten und Notizen (Schritt 10). Jeder
    // Spieler hat seine eigene Datei; die der Spielleitung sieht er nie.
    "lese_ecke",
    "lese_ecke_speichern",
    "grosse_lese_ecke",
    // Das Spielerpaket einlesen und sehen, was es Neues brachte (Schritt 10).
    "spielerpaket_oeffnen",
    "spielerpaket_einlesen",
    "spieler_zuwachs",
    // Präsentationen ansehen, vorführen und als PDF speichern, nur die
    // eigenen (Schritt 11). Bearbeiten und Freigeben bleibt zu.
    "praesentationen",
    "praesentation",
    "praesentation_als_pdf",
    "praesentationen_zu_artikel",
    // Das Wiki beim Start im Hintergrund vorlesen. Gibt nur eine Zahl heraus.
    "wiki_vorwaermen",
    // Das Weltjahr gilt nur für diese Ansicht und ändert keine Datei.
    "weltjahr",
    "weltjahr_setzen",
    // Der Einrichtungsassistent (Schritt 15): lesen und den eigenen
    // Fortschritt merken. Anpassen bleibt der Spielleitung.
    // Setzt nur „eingerichtet“ für dieses Gerät, sonst käme der Assistent bei jedem Start.
    "einrichtung_abschliessen",
    "einrichtung_stand",
    "einrichtung_fortschritt",
    // Aussehen, Hauptmenü und Startseite dieses Geräts (Schritt 15): Der
    // Spieler-Assistent und seine Einstellungen stellen sie ein. Sie wirken
    // nur auf `einstellungen.toml` des Spielers, nie auf die Welt.
    "aussehen_speichern",
    "hauptmenue_speichern",
    "startseite_setzen",
    "einstellungsliste_setzen",
    // App-Updates (Schritt 14): Der Server verlangt von Spielern mindestens
    // die Version der Spielleitung, also müssen sie selbst aktualisieren
    // können. Das tauscht nur die .exe auf diesem Gerät, nie die Welt.
    "update_stand",
    "update_pruefen",
    "update_einstellen",
    "update_einspielen",
    "update_abbrechen",
    // Die Testversion (0.5.0, Schritt 1): Diese Befehle gibt es in der
    // gewöhnlichen App nicht. Sie betreffen nur die Testwelt, und die Seite
    // „Testwelt“ muss auch vor der Anmeldung und als Spieler gehen.
    "testversion_stand",
    "testwelt_neustart",
    "testwelt_ausfuehren",
    "testwelt_abbrechen",
    "testprotokoll",
    "testprotokoll_speichern",
    "testlaeufe",
];

/// Was ein Spieler an Bögen, Kampagnen und seinem Profil ändert (0.6.13). In
/// der Spieleransicht der Spielleitung ist all das zu.
pub(crate) const AENDERT_BOEGEN: &[&str] = &[
    "bogen_pdf_waehlen",
    "fest_kopieren",
    "blatt_speichern",
    "kampagne_bitte",
    "unterschrift_abgeben",
    "unterschrift_vorlage",
    "unterschrift_vorlage_zurueck",
    "buch_eintrag_speichern",
    "buch_eintrag_loeschen",
    "tagebuch_speichern",
    "tagebuch_loeschen",
    "tagebuch_entscheiden",
    "tagebuch_entwurf",
    "blog_beitrag_speichern",
    "blog_beitrag_loeschen",
    "blog_bild_waehlen",
    "welt_blume",
    "welt_profil",
    "bogen_anlegen",
    "bogen_alten_lesen",
    "bogen_excel_vergleichen",
    "bogen_excel_auffrischen",
    "bogen_alten_anlegen",
    "bogen_speichern",
    "bogen_kopieren",
    "bogen_wegwerfen",
    "bogen_bild_waehlen",
    "bogenreise_jetzt",
];

/// Darf der Betrachter diesen Befehl aufrufen?
pub(crate) fn darf(betrachter: &Betrachter, befehl: &str) -> bool {
    betrachter.ist_spielleiter() || FUER_SPIELER.contains(&befehl)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaiserreich_kern::kennung::Kennung;

    /// Alle Befehle, die die App der Oberfläche anbietet, aus dem Quelltext.
    fn alle_befehle() -> Vec<String> {
        let quelle = include_str!("lib.rs");
        let start =
            quelle.find("generate_handler![").expect("Befehlsliste") + "generate_handler![".len();
        let ende = start + quelle[start..].find(']').unwrap();
        quelle[start..ende]
            .split(',')
            .map(|b| b.trim().rsplit("::").next().unwrap_or_default().to_string())
            .filter(|b| !b.is_empty())
            .collect()
    }

    fn spieler() -> Betrachter {
        Betrachter::Spieler {
            konto: Kennung::parse("benbenben").unwrap(),
            gruppen: vec![],
        }
    }

    /// Ein neuer Befehl für Bögen oder Kampagnen muss sich entscheiden: Er
    /// liest nur, oder er ist in der Spieleransicht zu.
    #[test]
    fn in_der_spieleransicht_ist_jedes_aendern_an_boegen_zu() {
        const LIEST: &[&str] = &[
            "kampagnen_stand", "kampagne_datei", "kampagne_ablage_zeigen", "kampagne_ablage_oeffnen", "kampagne_ablage_sichern", "blog_stand", "buch_stand", "tagebuch_stand", "tagebuch_datum", "blatt_stand", "boegen_liste", "bogen_lesen", "welt_stand",
            "welt_bild", "welt_fest", "bogen_bei_level", "bogen_bild", "bogen_pruefen", "bogen_aufstieg", "bogenreise_stand", "bogen_lebenslauf", "bogen_kacheln_lesen", "bogen_kacheln_sichern", "bogen_als_pdf", "bogen_pdf_pfad",
        ];
        for b in FUER_SPIELER.iter().filter(|b| ["kampagne", "blog_", "buch_", "tagebuch_", "blatt_", "boegen_", "bogen", "welt_"].iter().any(|v| b.starts_with(v)) && !b.starts_with("bogenplaetze")) {
            assert!(LIEST.contains(b) != AENDERT_BOEGEN.contains(b), "„{b}“ liest oder ändert, genau eines davon");
        }
        assert!(AENDERT_BOEGEN.iter().all(|b| FUER_SPIELER.contains(b)));
    }

    #[test]
    fn die_spielleitung_darf_alles() {
        let alle = alle_befehle();
        assert!(
            alle.len() > 150,
            "die Befehlsliste wurde gefunden: {}",
            alle.len()
        );
        assert!(alle.iter().all(|b| darf(&Betrachter::Spielleiter, b)));
    }

    #[test]
    fn freigaben_und_das_eigene_konto_bleiben_der_spielleitung() {
        // Schritt 9: In der Spieleransicht ist die Spielleitung ein Spieler.
        // Dann setzt sie keine Freigabe, sieht keine Übersicht „Was sieht …“
        // und benennt ihr Konto nicht um; zurück geht es über „ansicht_als“.
        for b in [
            "wiki_sichten_setzen",
            "wiki_freigaben_fuer",
            "spielleitung_benennen",
            "spielleitung_gruppen",
            "konten_stand",
        ] {
            assert!(alle_befehle().iter().any(|x| x == b), "„{b}“ gibt es nicht");
            assert!(!darf(&spieler(), b), "„{b}“ ist für Spieler zu");
            assert!(darf(&Betrachter::Spielleiter, b));
        }
        assert!(
            darf(&spieler(), "ansicht_als"),
            "der Weg zurück zur Spielleitung bleibt offen"
        );
    }

    #[test]
    fn der_server_bleibt_der_spielleitung() {
        // Schritt 12a: Zugang, Übersicht und Rück-Sicherungen des Dienstes.
        for b in [
            "dienst_stand",
            "dienst_einrichten",
            "dienst_entfernen",
            "dienst_ruecksichern",
            "dienst_zurueckspielen",
            // Der KI-Export (0.4.5) kann Geheimes enthalten.
            "wiki_ki_export",
            "raetsel_ausschluss",
            "raetsel_ausschliessen",
            "raetsel_tippstand",
            "raetsel_tipps_einlesen",
            "spiele_vorrat",
            "spiele_raetsel_einlesen",
            // Der Ordner „Wiki-Texte“ (0.5.5) enthält Geheimes.
            "wikitexte_stand",
            "wikitexte_einschalten",
            "wikitexte_ausschalten",
            // Kampagnen (0.6.9): Lieferungen und Texte enthalten Geheimes.
            "kampagne_ablage_waehlen",
            // Eigene Regeln einer Kampagne (0.6.12) enthalten Späteres und Verdecktes.
            "kampagne_regeln_einlesen",
            "kampagne_werkzeuge_einlesen",
            // Ein Kampagnenpaket (0.6.14) enthält alles Geheime.
            "kampagne_paket_sichern",
            "kampagne_paket_lesen",
            "kampagne_paket_einlesen",
            "kampagne_regeln_pruefen",
            "bogen_auf_null",
            // Machtapparat und Tag der Handlung (0.6.19) sieht nur die Spielleitung.
            "kampagne_lage",
            "kampagne_kartensicht",
            "kampagne_reise",
            "kampagne_ziele",
            "kampagne_tage_verschieben",
            // Beute (0.6.23) verteilt nur die Spielleitung.
            "beute_verteilen",
            "beute_zuruecknehmen",
            "beute_pruefen",
            "rueckgabe_lesen",
            "rueckgabe_uebernehmen",
            "rueckgabe_ansehen",
            "rueckgabe_abhaken",
            "buch_eintraege_einlesen",
            "buch_eintraege_uebernehmen",
            "kampagnentexte_stand",
            "kampagnentexte_schalten",
        ] {
            assert!(alle_befehle().iter().any(|x| x == b), "„{b}“ gibt es nicht");
            assert!(!darf(&spieler(), b), "„{b}“ ist für Spieler zu");
            assert!(darf(&Betrachter::Spielleiter, b));
        }
    }

    #[test]
    fn spieler_lesen_ihr_paket_ein_und_pflegen_ihre_lese_ecke() {
        // Schritt 10: Die eigene Lese-Ecke und das Einlesen des eigenen
        // Pakets sind offen, das Erstellen von Paketen nicht.
        for b in [
            "lese_ecke",
            "lese_ecke_speichern",
            "grosse_lese_ecke",
            "spielerpaket_oeffnen",
            "spielerpaket_einlesen",
            "spieler_zuwachs",
        ] {
            assert!(darf(&spieler(), b), "„{b}“ ist für Spieler offen");
        }
        for b in ["paket_stand", "paket_erstellen", "spielerordner_einrichten"] {
            assert!(!darf(&spieler(), b), "„{b}“ bleibt der Spielleitung");
        }
    }

    #[test]
    fn spieler_sehen_und_speichern_ihre_praesentationen() {
        // Schritt 11: ansehen, vorführen, als PDF speichern; das Wiki
        // vorlesen. Alles, was eine Präsentation ändert, bleibt zu.
        for b in [
            "praesentationen",
            "praesentation",
            "praesentation_als_pdf",
            "wiki_vorwaermen",
        ] {
            assert!(darf(&spieler(), b), "„{b}“ ist für Spieler offen");
        }
        for b in alle_befehle()
            .iter()
            .filter(|b| b.starts_with("praesentation"))
        {
            let offen =
                ["praesentationen", "praesentation", "praesentation_als_pdf", "praesentationen_zu_artikel"].contains(&b.as_str());
            assert_eq!(darf(&spieler(), b), offen, "{b}");
        }
    }

    /// 0.5.0: Weder Schlüssel noch Kosten noch Berichte gehen Spieler etwas an.
    #[test]
    fn spieler_duerfen_nichts_mit_der_ki() {
        let ki: Vec<String> = alle_befehle().into_iter().filter(|b| b.starts_with("ki_")).collect();
        assert!(ki.len() >= 36, "{ki:?}");
        for b in &ki {
            assert!(!darf(&spieler(), b), "{b}");
        }
    }

    #[test]
    fn spieler_duerfen_nur_lesen() {
        let alle = alle_befehle();
        for b in FUER_SPIELER {
            assert!(alle.iter().any(|x| x == b), "„{b}“ gibt es nicht");
        }
        // Was nach Schreiben klingt, ist für Spieler zu. Ausnahmen betreffen
        // nur dieses Gerät (Fenster, Tabs, Seitenleiste), nie die Welt.
        let nur_geraet = [
            "welt_bild",
            // 0.6.24: die Spiele. Alles bleibt im eigenen Spielstand.
            "spiele_kartenbild",
            "spiele_ratebild",
            "spiele_blind_setzen",
            "spiele_blind_loeschen",
            // 0.6.4: der eigene Charakterbogen. Jeder dieser Befehle prüft selbst, wem der Bogen gehört.
            "bogen_anlegen",
            "bogen_alten_lesen",
            "bogen_excel_vergleichen",
            "bogen_excel_auffrischen",
            "bogen_bei_level",
            "bogen_kacheln_lesen",
            "bogen_kacheln_sichern",
            "bogen_alten_anlegen",
            "bogen_bild",
            "bogen_bild_waehlen",
            // Ein PDF am eigenen Charakter (0.6.26).
            "bogen_pdf_waehlen",
            "bogen_speichern",
            "bogen_kopieren",
            "bogen_wegwerfen",
            // 0.6.9: der eigene Blog, und eine Kopie einer freigegebenen Datei außerhalb der Welt.
            "blog_beitrag_speichern",
            "blog_beitrag_loeschen",
            "blog_bild_waehlen",
            "buch_eintrag_speichern",
            "blatt_speichern",
            "unterschrift_abgeben",
            "unterschrift_vorlage",
            "unterschrift_vorlage_zurueck",
            "buch_eintrag_loeschen",
            "tagebuch_speichern",
            "tagebuch_loeschen",
            "tagebuch_entscheiden",
            "tagebuch_entwurf",
            "kampagne_ablage_sichern",
            // Nur in der Testversion, nur für die Testwelt.
            "testwelt_neustart",
            "testwelt_ausfuehren",
            "testwelt_abbrechen",
            "testprotokoll_speichern",
            "weltjahr_setzen",
            "fenster_merken",
            "fenstermodus_setzen",
            "sitzung_speichern",
            "seitenleiste_merken",
            "fenster_loesen",
            "fenster_andocken",
            "schutz_merken_beenden",
            // Das eigene Spielerkonto, nie ein fremdes und nie die Welt.
            "spieler_passwort_aendern",
            "spieler_zweifaktor_entfernen",
            "spieler_geraet_umbenennen",
            "spieler_geraete_abmelden",
            // Die eigene Lese-Ecke (Schritt 10), nie die der Spielleitung.
            "lese_ecke_speichern",
            // Wie lange Hinweise auf diesem Gerät stehen bleiben (12d).
            "hinweisdauer_setzen",
            "statistikkacheln_setzen",
            "bogenplaetze_setzen",
            // Der eigene Feedback-Entwurf (12g): Bilder darin, nie im Wiki.
            "feedback_bildschirmfoto",
            "feedback_bild_einfuegen",
            "feedback_bild_entfernen",
            "feedback_entwurf_verwerfen",
            // Der eigene Kommentar (0.5.3), nie der eines anderen.
            "kommentar_loeschen",
            // 0.4.1: ein sichtbares Bild als Kopie außerhalb des Wikis ablegen.
            "wiki_bild_sichern",
            // Aussehen, Hauptmenü und Startseite dieses Geräts (15).
            "aussehen_speichern",
            "hauptmenue_speichern",
            "startseite_setzen",
            "einstellungsliste_setzen",
            // App-Updates dieses Geräts (Schritt 14).
            "update_stand",
            "update_pruefen",
            "update_einstellen",
            "update_einspielen",
            "update_abbrechen",
        ];
        let schreibend = [
            "speichern",
            "setzen",
            "loeschen",
            "anlegen",
            "aendern",
            "entscheiden",
            "waehlen",
            "starten",
            "uebernehmen",
            "leeren",
            "einspielen",
            "zurueck",
            "loesen",
            "knuepfen",
            "umwandeln",
            "ablegen",
            "hinzufuegen",
            "erzeugen",
            "verlinken",
            "entlinken",
            "wechseln",
            "sichern",
            "neu",
            "einrichten",
            "entfernen",
            "debug",
            "kanka",
            "sicherung",
            "papierkorb",
            "export",
            "update",
            "entwurf",
            "bild",
            "merken",
        ];
        let mut zu = 0;
        for b in &alle {
            let erlaubt = darf(&spieler(), b);
            if schreibend.iter().any(|w| b.contains(w)) && !nur_geraet.contains(&b.as_str()) {
                assert!(
                    !erlaubt,
                    "„{b}“ klingt nach Schreiben und muss für Spieler zu sein"
                );
            }
            if !erlaubt {
                zu += 1;
                assert!(!darf(&Betrachter::Zuschauer, b));
            }
        }
        assert!(zu > 120, "fast alle Befehle sind für Spieler zu: {zu}");
        // Schritt 14: Spieler halten ihre App selbst aktuell (nur dieses Gerät).
        for b in ["update_stand", "update_pruefen", "update_einspielen", "update_abbrechen"] {
            assert!(darf(&spieler(), b), "{b}");
        }
        for b in [
            "wiki_speichern",
            "wiki_loeschen",
            "kanka_import_starten",
            "debug_pruefen",
            "sicherung_zurueckspielen",
            "wiki_entwurf",
            "papierkorb",
            "wiki_kalender_speichern",
            "wiki_verlinkung",
            // Präsentationen bearbeitet nur die Spielleitung (Schritt 11).
            "praesentation_aendern",
            "praesentation_speichern",
            "praesentation_ablegen",
            "praesentation_wegwerfen",
            "praesentationen_waehlen",
            "praesentationsordnung_speichern",
            // Pakete erstellt nur die Spielleitung (Schritt 10).
            "paket_stand",
            "paket_erstellen",
            "spielerordner_einrichten",
            // Konten verwaltet nur die Spielleitung (Schritt 8).
            "konten_stand",
            "konto_anlegen",
            "konto_aendern",
            "konto_sperren",
            "konto_zuruecksetzen",
            "konto_loeschen",
            "konto_wiederherstellen",
            "konto_endgueltig_loeschen",
            "dienst_konto_loeschen",
            "gruppe_anlegen",
            "gruppe_umbenennen",
            "gruppe_loeschen",
        ] {
            assert!(!darf(&spieler(), b), "{b}");
        }
    }
}
