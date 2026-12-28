//! Prüfungen für das Lesen des Wikis. Alle Daten sind erfunden.

use std::fs;
use std::path::Path;

use super::darstellung::{Darsteller, Ziel};
use super::*;

const AUFBAU: &str = r#"
    formatversion = 1
    staende = ["Altstand", "Neu"]

    [[kategorie]]
    kennung = "lebewesen"
    name = "Lebewesen"
    unter = ["NPC", "Held", "Sonstiges"]
    [[kategorie.feld]]
    kennung = "status"
    name = "Status"
    art = "auswahl"
    optionen = ["lebendig", "tot"]
    [[kategorie.feld]]
    kennung = "volk"
    name = "Volk"
    art = "verweis"
    ziel = ["voelker"]
    mehrfach = true
    [[kategorie.feld]]
    kennung = "mitgliedschaft"
    name = "Mitgliedschaft"
    art = "verweis"
    ziel = ["voelker"]
    mehrfach = true
    mit_rolle = true
    [[kategorie.feld]]
    kennung = "alter"
    name = "Alter"
    art = "text"

    [[kategorie]]
    kennung = "voelker"
    name = "Völker"
    unter = ["Sterbliche"]

    [[kategorie]]
    kennung = "welt"
    name = "Welt"
    unter = ["Länder", "Orte", "Karten"]

    [[kategorie]]
    kennung = "welt-zeit"
    name = "Welt-Zeit"
    unter = ["Kalender"]

    [[beziehung]]
    kennung = "ehe"
    name = "Ehe"
"#;

fn schreibe(ordner: &Path, name: &str, inhalt: &str) {
    let datei = ordner.join(name);
    fs::create_dir_all(datei.parent().unwrap()).unwrap();
    fs::write(datei, inhalt).unwrap();
}

pub(crate) fn artikel(id: &str, titel: &str, typ: &str, unter: &str, weiteres: &str, text: &str) -> String {
    let unter = if unter.is_empty() { String::new() } else { format!("unter: {unter}\n") };
    format!(
        "---\nkaiserreich: 1\nid: {id}\ntitel: {titel}\ntyp: {typ}\n{unter}sicht: alle\nstand: Altstand\n{weiteres}erstellt: \"2026-01-01T00:00:00Z\"\ngeaendert: \"2026-01-0{}T00:00:00Z\"\n---\n\n{text}\n",
        1 + (titel.len() % 8)
    )
}

/// Eine kleine erfundene Welt: Reich mit Stadt und Stadtteil, zwei Figuren,
/// ein Volk, ein Kalender und eine Karte.
pub(crate) fn welt() -> (tempfile::TempDir, Verzeichnis, Aufbau) {
    let ort = tempfile::tempdir().unwrap();
    let a = ort.path();
    schreibe(
        a,
        "Welt/Länder/Nordreich.md",
        &artikel("nordreich1", "Nordreich", "welt", "Länder", "herkunft:\n  kanka:\n    ordner: locations\n    nummer: 7\n", "Ein kaltes Reich."),
    );
    schreibe(a, "Welt/Orte/Eishafen.md", &artikel("eishafen1", "Eishafen", "welt", "Orte", "uebergeordnet: nordreich1\n", "Hafenstadt."));
    schreibe(a, "Welt/Orte/Altstadt.md", &artikel("altstadt1", "Altstadt", "welt", "Orte", "uebergeordnet: eishafen1\n", "Ein Viertel."));
    schreibe(
        a,
        "Welt/Karten/Karte.md",
        &artikel(
            "karte0001",
            "Karte des Nordens",
            "welt",
            "Karten",
            "bild: karten/nord.png\nherkunft:\n  kanka:\n    ordner: maps\n    nummer: 3\n  daten:\n    location_id: 7\n",
            "",
        ),
    );
    schreibe(a, "Völker/Sterbliche/Eisvolk.md", &artikel("eisvolk01", "Eisvolk", "voelker", "Sterbliche", "", "Ein Volk."));
    schreibe(
        a,
        "Welt-Zeit/Kalender/Kalender.md",
        &artikel("kalender1", "Nordkalender", "welt-zeit", "Kalender", "herkunft:\n  daten:\n    months:\n    - name: Frostmond\n      length: 41\n    - name: Tauwind\n      length: 41\n", ""),
    );
    schreibe(
        a,
        "Lebewesen/NPC/Berta.md",
        &artikel(
            "berta0001",
            "Berta",
            "lebewesen",
            "NPC",
            "uebergeordnet: eishafen1\nbild: figuren/berta.png\nbildmitte:\n  x: 40\n  \"y\": 20\nzeit:\n  von: \"-200-02-03\"\n  bis: 1250\n  kalender: kalender1\nfelder:\n  status: lebendig\n  alter: \"\"\n  volk:\n  - eisvolk01\n  mitgliedschaft:\n  - wert: eisvolk01\n    rolle: Älteste\n  - wert: fehlt0001\n    sicht: spielleiter\nbeziehungen:\n- art: ehe\n  ziel: kurt00001\nabsaetze:\n  ab0002:\n    sicht: spielleiter\n",
            "<!--^ab0001-->\n## Leben\n\n<!--^ab0002-->\nGeheim: [Kurt](artikel:kurt00001) ist ihr Mann.\n\n<!--^ab0003-->\n## Leben\n\n<!--^ab0004-->\nSie lebt in [Eishafen](artikel:eishafen1) und kennt [Niemand](artikel:niemand01).",
        ),
    );
    schreibe(a, "Lebewesen/NPC/Kurt.md", &artikel("kurt00001", "Kurt", "lebewesen", "NPC", "uebergeordnet: berta0001\n", "Kurt."));
    schreibe(a, "Lebewesen/Held/Ärni.md", &artikel("aerni0001", "Ärni", "lebewesen", "Held", "uebergeordnet: berta0001\n", "Held."));
    schreibe(a, "Lebewesen/Sonstiges/Zora.md", &artikel("zora00001", "Zora", "lebewesen", "Sonstiges", "", "Zora."));
    let mut v = Verzeichnis::neu(a);
    v.aktualisiere().unwrap();
    let aufbau = Aufbau::aus_toml(AUFBAU).unwrap();
    (ort, v, aufbau)
}

// ---------- Darstellung ----------

fn html(text: &str) -> String {
    let ziel = |k: &str| (k == "da0000001").then(|| Ziel { titel: "Da".into(), geloescht: false });
    Darsteller::neu(&ziel).absatz(text).0
}

#[test]
fn hervorhebungen_und_maskierung() {
    assert_eq!(
        html("Ein **fetter** und *kursiver* und ~~alter~~ Text."),
        "<p>Ein <strong>fetter</strong> und <em>kursiver</em> und <del>alter</del> Text.</p>"
    );
    assert_eq!(html("**Fett mit *kursiv* darin**"), "<p><strong>Fett mit <em>kursiv</em> darin</strong></p>");
    assert_eq!(html(r"Ein \*Stern\* und 3 \* 4"), "<p>Ein *Stern* und 3 * 4</p>");
    assert_eq!(html("<script>alert(1)</script> & \"x\""), "<p>&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;x&quot;</p>");
    assert_eq!(html("mein_name_ist und 2 * 3"), "<p>mein_name_ist und 2 * 3</p>");
    assert_eq!(html("Ein `**code**`"), "<p>Ein <code>**code**</code></p>");
    assert_eq!(html("offen **ohne Ende"), "<p>offen **ohne Ende</p>");
    assert_eq!(html("**Wer sie kennt,\\\nwer sie bricht.**"), "<p><strong>Wer sie kennt,<br>wer sie bricht.</strong></p>");
    assert_eq!(html("> ***„Wehe,\\\n> wehe.“***"), "<blockquote><p><strong><em>„Wehe,<br>wehe.“</em></strong></p></blockquote>");
}

#[test]
fn verweise() {
    assert_eq!(html("[Da](artikel:da0000001)"), r##"<p><a class="verweis" href="#" data-artikel="da0000001" title="Da">Da</a></p>"##);
    assert_eq!(html("[weg](artikel:weg000001)"), r##"<p><a class="verweis fehlt" href="#" data-artikel="weg000001">weg</a></p>"##);
    assert_eq!(html("[**Da**](artikel:da0000001)"), r##"<p><a class="verweis" href="#" data-artikel="da0000001" title="Da"><strong>Da</strong></a></p>"##);
    assert_eq!(
        html("[Seite](https://example.org/a?b=1&c=2)"),
        r#"<p><a class="extern" href="https://example.org/a?b=1&amp;c=2" data-extern="1" rel="noopener noreferrer">Seite</a></p>"#
    );
    assert_eq!(html("[böse](javascript:alert(1))"), "<p>böse</p>");
    assert_eq!(
        html(r"[eckige \] Klammer](artikel:da0000001)"),
        r##"<p><a class="verweis" href="#" data-artikel="da0000001" title="Da">eckige ] Klammer</a></p>"##
    );
}

#[test]
fn bloecke() {
    let ziel = |_: &str| None;
    let mut d = Darsteller::neu(&ziel);
    let (h, u) = d.absatz("### Herkunft *und* Ärger");
    assert_eq!(h, r#"<h3 id="a-herkunft-und-aerger">Herkunft <em>und</em> Ärger</h3>"#);
    assert_eq!(u.unwrap().text, "Herkunft und Ärger");
    assert_eq!(d.absatz("### Herkunft und Ärger").0, r#"<h3 id="a-herkunft-und-aerger-2">Herkunft und Ärger</h3>"#, "gleiche Überschrift, eigener Anker");
    assert_eq!(html("---"), "<hr>");
    assert_eq!(html("Zeile eins\\\nZeile zwei"), "<p>Zeile eins<br>Zeile zwei</p>");
    assert_eq!(html(r"\# keine Überschrift"), "<p># keine Überschrift</p>");
    assert_eq!(
        html("- eins\n- zwei\n  - zwei a\n  - zwei b\n- drei"),
        "<ul><li>eins</li><li>zwei<ul><li>zwei a</li><li>zwei b</li></ul></li><li>drei</li></ul>"
    );
    assert_eq!(html("3. drei\n4. vier"), r#"<ol start="3"><li>drei</li><li>vier</li></ol>"#);
    assert_eq!(html("1. eins\n   - lose"), "<ol><li>eins<ul><li>lose</li></ul></li></ol>");
    assert_eq!(html("> Ein Zitat\n> - mit Liste"), "<blockquote><p>Ein Zitat</p><ul><li>mit Liste</li></ul></blockquote>");
    assert_eq!(
        html("| A | B |\n| --- | --- |\n| x \\| y | **z** |"),
        r#"<div class="tabelle"><table><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>x | y</td><td><strong>z</strong></td></tr></tbody></table></div>"#
    );
    assert_eq!(html("```\n<b>roh</b>\n```"), "<pre><code>&lt;b&gt;roh&lt;/b&gt;</code></pre>");
}

// ---------- Verzeichnis ----------

#[test]
fn verzeichnis_folgt_den_dateien() {
    let (ort, mut v, _) = welt();
    assert_eq!(v.anzahl(), 10);
    let berta = v.finde_str("berta0001").unwrap();
    assert_eq!((berta.titel.as_str(), berta.unter.as_deref(), berta.teils_geheim), ("Berta", Some("NPC"), true));
    assert_eq!(berta.bildmitte, Some(Bildmitte { x: 40.0, y: 20.0, zoom: None }));
    assert_eq!(berta.beginn, Some(Weltdatum::tag(-200, 2, 3)));

    fs::remove_file(ort.path().join("Lebewesen/Sonstiges/Zora.md")).unwrap();
    schreibe(ort.path(), "Lebewesen/NPC/Kurt.md", &artikel("kurt00001", "Kurt der Zweite", "lebewesen", "NPC", "", "Neu."));
    schreibe(ort.path(), "Kaputt.md", "kein Kopf");
    v.aktualisiere().unwrap();
    assert_eq!(v.anzahl(), 9);
    assert!(v.finde_str("zora00001").is_none());
    assert_eq!(v.finde_str("kurt00001").unwrap().titel, "Kurt der Zweite");
    assert_eq!(v.unlesbar().len(), 1);
    v.aktualisiere().unwrap();
    assert_eq!(v.unlesbar().len(), 1, "Unlesbares bleibt gemeldet, auch ohne neues Lesen");
}

// ---------- Übersicht und Listen ----------

#[test]
fn uebersicht_zaehlt_je_kategorie() {
    let (_ort, v, aufbau) = welt();
    let medien = Path::new("M");
    let w = Wiki::neu(&v, &aufbau, medien);
    let einst = Wikieinstellungen { ausgeblendet: vec!["voelker".into()], ..Default::default() };
    let u = w.uebersicht(&einst);
    let leb = &u.kategorien[0];
    assert_eq!((leb.anzahl, leb.unter.iter().map(|x| (x.name.as_str(), x.anzahl)).collect::<Vec<_>>()), (4, vec![("NPC", 2), ("Held", 1), ("Sonstiges", 1)]));
    assert!(u.kategorien[1].ausgeblendet);
    assert_eq!((u.gesamt, u.ohne_kategorie), (10, 0));
}

fn anfrage(kategorie: &str, unter: Option<&str>) -> Listenanfrage {
    Listenanfrage { kategorie: kategorie.into(), unter: unter.map(Into::into), merkmale: Default::default(), sortierung: Sortierung::Name, seite: 1, je_seite: 15 }
}

#[test]
fn liste_gruppiert_unter_oberartikeln() {
    let (_ort, v, aufbau) = welt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));

    // In „Orte“ klappt die Altstadt unter Eishafen; Eishafen gehört zum Nordreich in „Länder“.
    let orte = w.liste(&anfrage("welt", Some("Orte")));
    assert_eq!(orte.kacheln.len(), 1);
    assert_eq!(orte.kacheln[0].artikel.titel, "Eishafen");
    assert_eq!(orte.kacheln[0].gehoert_zu.as_ref().map(|b| b.titel.as_str()), Some("Nordreich"));
    assert_eq!(orte.kacheln[0].kinder[0].artikel.titel, "Altstadt");
    assert_eq!((orte.gesamt, orte.artikel), (1, 2));

    // In „NPC“ hängt Kurt unter Berta; Ärni steht als Held woanders.
    let npc = w.liste(&anfrage("lebewesen", Some("NPC")));
    assert_eq!(npc.kacheln.iter().map(|k| k.artikel.titel.as_str()).collect::<Vec<_>>(), ["Berta"]);
    assert_eq!(npc.kacheln[0].kinder[0].artikel.titel, "Kurt");
    assert_eq!(npc.kacheln[0].artikel.untereintraege, 2);
    assert_eq!(npc.kacheln[0].artikel.bild.as_deref(), Some(Path::new("M").join("figuren/berta.png").to_string_lossy().as_ref()));

    // Ganze Kategorie, sortiert und in Seiten.
    let mut alle = anfrage("lebewesen", None);
    alle.je_seite = 1;
    alle.seite = 2;
    alle.sortierung = Sortierung::NameAbsteigend;
    let l = w.liste(&alle);
    assert_eq!((l.gesamt, l.seiten, l.seite), (2, 2, 2));
    assert_eq!(l.kacheln[0].artikel.titel, "Berta", "Zora, dann Berta (mit Kurt und Ärni darunter)");
    assert_eq!(l.kacheln[0].kinder.iter().map(|k| k.artikel.titel.as_str()).collect::<Vec<_>>(), ["Kurt", "Ärni"]);

    // Filter nach Stand.
    let mut neu = anfrage("lebewesen", None);
    neu.merkmale.stand = Some("Neu".into());
    assert_eq!(w.liste(&neu).gesamt, 0);
}

#[test]
fn ring_aus_oberartikeln_verschluckt_nichts() {
    let ort = tempfile::tempdir().unwrap();
    schreibe(ort.path(), "a.md", &artikel("ringaaaaa", "A", "welt", "Orte", "uebergeordnet: ringbbbbb\n", ""));
    schreibe(ort.path(), "b.md", &artikel("ringbbbbb", "B", "welt", "Orte", "uebergeordnet: ringaaaaa\n", ""));
    let mut v = Verzeichnis::neu(ort.path());
    v.aktualisiere().unwrap();
    let aufbau = Aufbau::aus_toml(AUFBAU).unwrap();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let l = w.liste(&anfrage("welt", Some("Orte")));
    assert_eq!(l.artikel, 2);
    let gezeigt: usize = l.kacheln.iter().map(|k| 1 + k.kinder.len()).sum();
    assert_eq!(gezeigt, 2);
    assert!(w.ansicht("ringaaaaa", &Wikieinstellungen::default()).is_ok());
}

// ---------- Artikelansicht ----------

#[test]
fn ansicht_eines_artikels() {
    let (_ort, v, aufbau) = welt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let a = w.ansicht("berta0001", &Wikieinstellungen::default()).unwrap();
    assert_eq!(a.kategorie.as_deref(), Some("Lebewesen"));
    assert_eq!(a.pfad.iter().map(|b| b.titel.as_str()).collect::<Vec<_>>(), ["Nordreich", "Eishafen"]);
    assert_eq!(
        a.zeit.iter().map(|z| (z.art.as_str(), z.text.as_str())).collect::<Vec<_>>(),
        [("Geboren", "3. Tauwind 200 v.d.g.K"), ("Gestorben", "1250 n.d.g.K")]
    );
    assert_eq!(a.zeit[0].kalender, None, "der meistgenutzte Kalender ist Standard und steht nicht eigens da");
    let anders = Wikieinstellungen { standardkalender: Some("eisvolk01".into()), ..Default::default() };
    assert_eq!(w.ansicht("berta0001", &anders).unwrap().zeit[0].kalender.as_deref(), Some("Nordkalender"));
    let u = w.uebersicht(&Wikieinstellungen::default());
    assert_eq!((u.standardkalender.as_deref(), u.kalender.len()), (Some("kalender1"), 1));
    assert_eq!(u.staende.iter().map(|s| (s.name.as_str(), s.anzahl)).collect::<Vec<_>>(), [("Altstand", 10), ("Neu", 0)]);
    assert_eq!(w.bilder().iter().map(|k| k.titel.as_str()).collect::<Vec<_>>(), ["Berta", "Karte des Nordens"]);

    // Leere Felder fehlen, Verweise sind aufgelöst, Rollen und Geheimes markiert.
    assert_eq!(a.felder.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Status", "Volk", "Mitgliedschaft"]);
    let m = &a.felder[2].werte;
    assert_eq!((m[0].text.as_str(), m[0].rolle.as_deref(), m[0].nur_spielleitung), ("Eisvolk", Some("Älteste"), false));
    assert!(m[1].fehlt && m[1].nur_spielleitung);
    assert_eq!(a.beziehungen[0].art, "Ehe");
    assert_eq!(a.beziehungen[0].ziel.titel, "Kurt");

    // Inhaltsverzeichnis mit eigenen Ankern, geheimer Abschnitt markiert.
    assert_eq!(a.inhalt.iter().map(|u| u.anker.as_str()).collect::<Vec<_>>(), ["a-leben", "a-leben-2"]);
    assert!(a.absaetze[1].nur_spielleitung && !a.absaetze[3].nur_spielleitung);
    assert!(a.absaetze[3].html.contains(r##"class="verweis fehlt" href="#" data-artikel="niemand01""##));

    // Untereinträge nach Kategorie und Unter-Kategorie.
    assert_eq!(a.untereintraege.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Lebewesen › NPC", "Lebewesen › Held"]);

    // Die Karte erscheint beim Ort, den Kanka bei ihr nennt.
    let reich = w.ansicht("nordreich1", &Wikieinstellungen::default()).unwrap();
    assert_eq!(reich.karten.iter().map(|k| k.titel.as_str()).collect::<Vec<_>>(), ["Karte des Nordens"]);
    assert_eq!(reich.untereintraege[0].eintraege[0].kinder[0].artikel.titel, "Altstadt", "tiefere Ebenen sind dabei");
    // Je Stufe nur die direkten Untereinträge, aus allen Kategorien.
    let kinder = w.kinder_von(&Kennung::parse("nordreich1").unwrap());
    assert!(!kinder.is_empty() && kinder.iter().all(|k| k.titel != "Altstadt"), "Altstadt hängt eine Stufe tiefer");
    assert!(kinder.iter().any(|k| k.untereintraege > 0));
    assert!(matches!(w.ansicht("unbekannt1", &Wikieinstellungen::default()), Err(Fehler::ArtikelFehlt(_))));
}

#[test]
fn bildmitte_setzen() {
    let (_ort, mut v, aufbau) = welt();
    setze_bildmitte(&v, "eishafen1", Some(Bildmitte { x: 120.0, y: 33.33, zoom: Some(9.0) })).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.finde_str("eishafen1").unwrap().bildmitte, Some(Bildmitte { x: 100.0, y: 33.3, zoom: Some(4.0) }));
    // Der Ausschnitt gleich beim Bearbeiten (0.4.8): Nur eine neue Wahl zählt.
    let medien = _ort.path().join("medien");
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("eishafen1").unwrap();
    assert_eq!(e.bildmitte.and_then(|m| m.zoom), Some(4.0));
    e.bildmitte = None;
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    assert!(v.finde_str("eishafen1").unwrap().bildmitte.is_some(), "ein alter Entwurf löscht den Ausschnitt nicht");
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("eishafen1").unwrap();
    (e.bildmitte, e.bildmitte_neu) = (Some(Bildmitte { x: 10.0, y: 20.0, zoom: Some(1.0) }), true);
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.finde_str("eishafen1").unwrap().bildmitte, Some(Bildmitte { x: 10.0, y: 20.0, zoom: None }));
    setze_bildmitte(&v, "eishafen1", None).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.finde_str("eishafen1").unwrap().bildmitte, None);
}

/// 0.4.9: Das Maß kommt mit dem Artikel, damit der Rahmen beim Laden nicht springt.
#[test]
fn bildmass_kommt_mit_dem_artikel() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    std::fs::create_dir_all(&medien).unwrap();
    std::fs::write(medien.join("hafen.png"), crate::bildmass::tests::png(1000, 1040)).unwrap();
    std::fs::write(medien.join("kaputt.png"), b"kein Bild").unwrap();
    for (bild, mass) in [(Some("hafen.png"), Some((1000, 1040))), (Some("kaputt.png"), None), (Some("fehlt.png"), None), (None, None)] {
        let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("eishafen1").unwrap();
        e.bild = bild.map(String::from);
        Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
        v.aktualisiere().unwrap();
        let a = Wiki::neu(&v, &aufbau, &medien).ansicht("eishafen1", &Wikieinstellungen::default()).unwrap();
        assert_eq!((a.bild.is_some(), a.bildmass), (bild.is_some(), mass), "{bild:?}");
    }
}

/// 0.4.8: Der Haken „Ehemalig“ geht durch Editor, Steckbrief, Mitgliederliste und KI-Export.
#[test]
fn ehemalige_mitgliedschaft() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    let f = e.felder.iter_mut().find(|f| f.kennung == "mitgliedschaft").unwrap();
    f.werte.truncate(1);
    f.werte[0].rolle = None;
    f.werte[0].ehemalig = true;
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let wieder = w.entwurf("berta0001").unwrap();
    assert!(wieder.felder.iter().find(|f| f.kennung == "mitgliedschaft").unwrap().werte[0].ehemalig);
    let a = w.ansicht("berta0001", &Wikieinstellungen::default()).unwrap();
    assert!(a.felder.iter().find(|f| f.kennung == "mitgliedschaft").unwrap().werte[0].ehemalig);
    let mitglieder = w.mitglieder(&Kennung::parse("eisvolk01").unwrap());
    let berta: Vec<_> = mitglieder.iter().filter(|m| m.artikel.titel == "Berta").map(|m| (m.feld.clone(), m.ehemalig)).collect();
    assert!(berta.contains(&("Mitgliedschaft".to_string(), true)), "{berta:?}");
    // Haken wieder weg: Die Datei sieht aus wie vorher.
    let mut e = wieder;
    e.felder.iter_mut().find(|f| f.kennung == "mitgliedschaft").unwrap().werte[0].ehemalig = false;
    w.speichere(&e, false).unwrap();
    assert!(!fs::read_to_string(v.datei(&Kennung::parse("berta0001").unwrap()).unwrap()).unwrap().contains("ehemalig"));
}

// ---------- Dashboard ----------

#[test]
fn dashboard() {
    let (_ort, v, aufbau) = welt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let z = w.zuletzt(0, 3);
    assert_eq!(z.len(), 3);
    assert!(z.windows(2).all(|p| p[0].geaendert >= p[1].geaendert));
    assert_eq!(w.zuletzt(8, 50).len(), 2);

    let quellen = vec![
        Zufallsquelle { kategorie: "lebewesen".into(), unter: Some("NPC".into()), frage: Some("Wer ist heute zu Gast?".into()) },
        Zufallsquelle { kategorie: "voelker".into(), unter: None, frage: None },
        Zufallsquelle { kategorie: "welt".into(), unter: Some("Gibt es nicht".into()), frage: None },
    ];
    let k = w.zufall(&quellen, 0);
    assert_eq!(k.iter().map(|x| x.quelle.as_str()).collect::<Vec<_>>(), ["Lebewesen › NPC", "Völker", "Welt › Gibt es nicht"]);
    assert!(["Berta", "Kurt"].contains(&k[0].artikel.as_ref().unwrap().titel.as_str()));
    assert_eq!(k[1].anriss, "<p>Ein Volk.</p>");
    assert!(k[2].artikel.is_none());
    assert_eq!(k[0].frage.as_deref(), Some("Wer ist heute zu Gast?"));
    // Aufgefüllt wird nur mit Artikeln, die noch nicht dastehen, und nie endlos (0.6.16).
    let voll = w.zufall(&quellen, 30);
    assert_eq!(voll[..3].iter().map(|x| x.quelle.clone()).collect::<Vec<_>>(), k.iter().map(|x| x.quelle.clone()).collect::<Vec<_>>());
    let da: Vec<_> = voll.iter().filter_map(|x| x.artikel.as_ref()).map(|a| a.kennung.clone()).collect();
    assert_eq!(da.iter().collect::<HashSet<_>>().len(), da.len());
    assert!(voll.len() > 3 && voll[3..].iter().all(|x| x.artikel.is_some()));
    assert_eq!(w.zufall(&quellen, 4).len(), 4);
}

#[test]
fn einstellungen_bleiben_in_grenzen_und_reisen_mit() {
    let e = Wikieinstellungen { schriftgrad: 20, je_seite: 7, zufall: vec![Zufallsquelle { kategorie: "a".into(), unter: None, frage: None }; 8], ..Default::default() }
        .bereinigt();
    assert_eq!((e.schriftgrad, e.je_seite, e.zufall.len()), (50, 15, 5));
    assert_eq!(jahr_in_worten(-1), "1 v.d.g.K");
    assert_eq!(jahr_in_worten(0), "1 n.d.g.K");

    let mut b = crate::datenordner::Bereichseinstellungen::default();
    b.wiki.schriftgrad = 80;
    b.wiki.zufall.push(Zufallsquelle { kategorie: "lebewesen".into(), unter: Some("NPC".into()), frage: None });
    let text = toml::to_string(&b).unwrap();
    let zurueck: crate::datenordner::Bereichseinstellungen = toml::from_str(&text).unwrap();
    assert_eq!(zurueck, b);
    let alt: crate::datenordner::Bereichseinstellungen = toml::from_str("menue_hintergruende = false").unwrap();
    assert_eq!(alt.wiki, Wikieinstellungen::default());
}

// ---------- Verweise und Rückverweise ----------

#[test]
fn verweisziele_im_text() {
    let text = "[A](artikel:aaaa00001) und [B](artikel: bbbb00001 ) und [A](artikel:aaaa00001)\n```\n[C](artikel:cccc00001)\n```\n[außen](https://x.de)";
    assert_eq!(darstellung::verweisziele(text), ["aaaa00001", "bbbb00001"]);
}

#[test]
fn erwaehnungen_mit_reihenfolge_und_geheimvermerk() {
    let (ort, mut v, aufbau) = welt();
    let a = ort.path();
    // Zora und Altstadt verweisen auf Eishafen, Eishafen selbst auf Zora,
    // Kurt auf Berta. Berta verweist offen auf Eishafen und geheim auf Kurt.
    schreibe(a, "Lebewesen/Sonstiges/Zora.md", &artikel("zora00001", "Zora", "lebewesen", "Sonstiges", "", "Aus [Eishafen](artikel:eishafen1)."));
    schreibe(a, "Welt/Orte/Altstadt.md", &artikel("altstadt1", "Altstadt", "welt", "Orte", "uebergeordnet: eishafen1\n", "Teil von [E](artikel:eishafen1)."));
    schreibe(a, "Welt/Orte/Eishafen.md", &artikel("eishafen1", "Eishafen", "welt", "Orte", "uebergeordnet: nordreich1\n", "Heimat von [Zora](artikel:zora00001)."));
    schreibe(a, "Lebewesen/NPC/Kurt.md", &artikel("kurt00001", "Kurt", "lebewesen", "NPC", "uebergeordnet: berta0001\n", "Mann von [Berta](artikel:berta0001)."));
    v.aktualisiere().unwrap();
    let medien = a.join("medien");
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let einst = Wikieinstellungen::default();

    let eishafen = wiki.ansicht("eishafen1", &einst).unwrap();
    let namen: Vec<_> = eishafen.erwaehnungen.iter().map(|e| (e.titel.as_str(), e.gegenseitig, e.nur_spielleitung)).collect();
    // Zora zuerst (Eishafen verweist zurück), dann Berta (selbst einmal erwähnt), dann Altstadt.
    assert_eq!(namen, [("Zora", true, false), ("Berta", false, false), ("Altstadt", false, false)]);
    assert_eq!(eishafen.erwaehnungen[1].kategorie.as_deref(), Some("Lebewesen"));
    assert_eq!(eishafen.erwaehnungen[1].unter.as_deref(), Some("NPC"));

    // Bertas Verweis auf Kurt steht nur in einem geheimen Abschnitt.
    let kurt = wiki.ansicht("kurt00001", &einst).unwrap();
    assert_eq!(kurt.erwaehnungen.len(), 1);
    assert!(kurt.erwaehnungen[0].nur_spielleitung);
    assert!(kurt.erwaehnungen[0].gegenseitig);

    // Das Verzeichnis folgt den Dateien: Fällt ein Verweis weg, fehlt die Erwähnung.
    drop(wiki);
    schreibe(a, "Lebewesen/Sonstiges/Zora.md", &artikel("zora00001", "Zora", "lebewesen", "Sonstiges", "", "Aus dem Norden, nur [ich](artikel:zora00001)."));
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let namen: Vec<_> = wiki.erwaehnungen(&Kennung::parse("eishafen1").unwrap()).into_iter().map(|e| e.titel).collect();
    assert_eq!(namen, ["Berta", "Altstadt"]);
    // Ein Verweis auf sich selbst zählt nicht: Zora erwähnt nur noch Eishafen.
    let namen: Vec<_> = wiki.erwaehnungen(&Kennung::parse("zora00001").unwrap()).into_iter().map(|e| e.titel).collect();
    assert_eq!(namen, ["Eishafen"]);
}

#[test]
fn nur_webseiten_und_mail_gehen_nach_aussen() {
    for gut in ["https://example.org/a?b=1", "HTTP://example.org", "mailto:jemand@example.org"] {
        assert!(darstellung::adresse_erlaubt(gut), "{gut}");
    }
    for schlecht in ["file:///C:/Windows/system32/calc.exe", "C:\\Programme\\x.exe", "javascript:alert(1)", "https://", "https://a b.de", "mailto:niemand", "ms-settings:", "https://\\\\server\\freigabe"] {
        assert!(!darstellung::adresse_erlaubt(schlecht), "{schlecht}");
    }
}

// ---------- Suche ----------

fn such(wiki: &Wiki, text: &str) -> Vec<String> {
    wiki.suche(&suche::Suchanfrage { text: text.into(), ..Default::default() }).treffer.into_iter().map(|t| t.artikel.titel).collect()
}

#[test]
fn suche_nach_titeln_mit_tippfehlern_und_umlauten() {
    let (ort, v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(such(&wiki, "nord"), ["Nordkalender", "Nordreich", "Karte des Nordens"]);
    assert_eq!(such(&wiki, "arni"), ["Ärni"], "Umlaute gelten wie ihre Grundbuchstaben");
    assert_eq!(such(&wiki, "ÄRNI"), ["Ärni"]);
    assert_eq!(such(&wiki, "Eishafn")[0], "Eishafen", "ein Tippfehler im Titel");
    assert_eq!(such(&wiki, "karte nord"), ["Karte des Nordens"], "alle Wörter müssen passen");
    assert!(such(&wiki, "").is_empty(), "ohne Suchwort und Filter nichts");
    assert_eq!(suche::abstand("kaiserreich", "kaisrereich", 2), 1, "vertauschte Buchstaben sind ein Fehler");
    assert_eq!(suche::abstand("kaiserreich", "kaiser", 2), 3);
}

#[test]
fn suche_im_text_mit_fundstelle_und_geheimvermerk() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    {
        let wiki = Wiki::neu(&v, &aufbau, &medien);
        let e = wiki.suche(&suche::Suchanfrage { text: "hafenstadt".into(), ..Default::default() });
        assert_eq!(e.gesamt, 1);
        assert_eq!(e.treffer[0].artikel.titel, "Eishafen");
        assert!(!e.treffer[0].im_titel);
        assert_eq!(e.treffer[0].ausschnitt.as_deref(), Some("<mark>Hafenstadt</mark>."));

        let e = wiki.suche(&suche::Suchanfrage { text: "Mann".into(), ..Default::default() });
        assert_eq!(e.treffer[0].artikel.titel, "Berta");
        assert!(e.treffer[0].ausschnitt_geheim, "die Fundstelle steht im Teil der Spielleitung");
        assert!(e.treffer[0].ausschnitt.as_deref().unwrap().contains("<mark>Mann</mark>"));

        let nur_titel = wiki.suche(&suche::Suchanfrage { text: "kaltes".into(), umfang: suche::Umfang::NurTitel, ..Default::default() });
        assert_eq!(nur_titel.gesamt, 0);
        assert_eq!(such(&wiki, "kaltes"), ["Nordreich"]);
        assert_eq!(such(&wiki, "Viertl"), ["Altstadt"], "Tippfehler im Text");
    }
    // Der Index folgt den Dateien sofort.
    schreibe(ort.path(), "Lebewesen/Sonstiges/Zora.md", &artikel("zora00001", "Zora", "lebewesen", "Sonstiges", "", "Zora reitet einen Greifen."));
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(such(&wiki, "greif"), ["Zora"]);
}

#[test]
fn suche_mit_filtern() {
    let (ort, v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let anfrage = |f: &dyn Fn(&mut suche::Suchanfrage)| {
        let mut a = suche::Suchanfrage::default();
        f(&mut a);
        wiki.suche(&a).treffer.into_iter().map(|t| t.artikel.titel).collect::<Vec<_>>()
    };
    assert_eq!(anfrage(&|a| a.kategorie = Some("lebewesen".into())), ["Ärni", "Berta", "Kurt", "Zora"], "nur Filter: alle nach Titel");
    assert_eq!(anfrage(&|a| (a.kategorie, a.unter) = (Some("lebewesen".into()), Some("NPC".into()))), ["Berta", "Kurt"]);
    assert_eq!(anfrage(&|a| (a.feld, a.wert) = (Some("volk".into()), Some("eisvolk01".into()))), ["Berta"], "alle eines Volkes");
    assert_eq!(anfrage(&|a| a.sicht = suche::Sichtfilter::Geheim), ["Berta"]);
    assert_eq!(anfrage(&|a| (a.sicht, a.text) = (suche::Sichtfilter::Offen, "berta".into())), Vec::<String>::new());

    let filter = wiki.suchfilter(Some("lebewesen"));
    let volk = filter.felder.iter().find(|f| f.kennung == "volk").unwrap();
    assert_eq!(volk.werte.len(), 1);
    assert_eq!((volk.werte[0].wert.as_str(), volk.werte[0].text.as_str(), volk.werte[0].anzahl), ("eisvolk01", "Eisvolk", 1));
    assert!(filter.felder.iter().any(|f| f.kennung == "status"));
}

// ---------- Schreiben ----------

use super::schreiben::{Absatzeingabe, Werteingabe, ordne_ids};

#[test]
fn entwurf_zeigt_kopf_und_absaetze() {
    let (ort, v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let e = wiki.entwurf("berta0001").unwrap();
    assert_eq!(e.titel, "Berta");
    assert_eq!(e.von.as_deref(), Some("3.2.200 v.d.g.K"));
    assert_eq!(e.bis.as_deref(), Some("1250"));
    assert_eq!(e.kalender.as_deref(), Some("kalender1"));
    let feld = |k: &str| e.felder.iter().find(|f| f.kennung == k).unwrap();
    assert_eq!(feld("status").werte[0].wert, "lebendig");
    assert_eq!(feld("volk").werte[0].wert, "eisvolk01");
    let m = &feld("mitgliedschaft").werte;
    assert_eq!((m[0].rolle.as_deref(), m[0].nur_spielleitung), (Some("Älteste"), false));
    assert!(m[1].nur_spielleitung);
    assert!(feld("alter").werte.is_empty(), "leere Felder stehen trotzdem im Formular");
    assert_eq!(e.absaetze.len(), 4);
    assert!(e.absaetze[1].nur_spielleitung);
    assert_eq!(e.absaetze[1].id.as_deref(), Some("ab0002"));
    assert_eq!(e.namen.get("eisvolk01").map(String::as_str), Some("Eisvolk"), "Verweise zeigen Namen");
    let form = wiki.formular("lebewesen");
    assert_eq!(form.staende.last().map(String::as_str), Some("Neu"));
    let volk = form.felder.iter().find(|f| f.kennung == "volk").unwrap();
    assert!(volk.vorschlaege.iter().any(|v| v.text == "Eisvolk"));
    assert!(wiki.formular("gibtsnicht").felder.is_empty());
}

#[test]
fn speichern_behaelt_was_der_editor_nicht_kennt_und_zieht_um() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let alt = fs::read_to_string(ort.path().join("Lebewesen/NPC/Berta.md")).unwrap();
    let mut e = {
        let wiki = Wiki::neu(&v, &aufbau, &medien);
        let e = wiki.entwurf("berta0001").unwrap();
        // Unverändert gespeichert bleibt alles erhalten, nur die Zeit des Speicherns ist neu.
        wiki.speichere(&e, false).unwrap();
        e
    };
    let neu = fs::read_to_string(ort.path().join("Lebewesen/NPC/Berta.md")).unwrap();
    let ohne_zeit = |t: &str| t.lines().filter(|z| !z.starts_with("geaendert")).collect::<Vec<_>>().join("\n");
    let a = Artikel::lies(&alt).unwrap();
    let b = Artikel::lies(&neu).unwrap();
    assert_eq!(a.absaetze, b.absaetze);
    let mut felder = a.kopf.felder.clone();
    felder.remove("alter");
    assert_eq!(felder, b.kopf.felder, "Felder bleiben in ihrer Form, nur leere fallen weg");
    assert_eq!(a.kopf.beziehungen, b.kopf.beziehungen);
    assert_eq!(a.kopf.zeit, b.kopf.zeit);
    assert_eq!(a.kopf.absaetze, b.kopf.absaetze);
    assert!(ohne_zeit(&neu).contains("ehe"));

    // Wer mit einem alten Stand speichert, überschreibt nichts.
    let fehler = Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap_err();
    assert!(matches!(fehler, Fehler::ArtikelGeaendert(_)));

    // Neuer Titel, neue Unter-Kategorie, ein geänderter und ein neuer geheimer Absatz.
    v.aktualisiere().unwrap();
    e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    e.titel = "Berta die Kluge".into();
    e.unter = Some("Held".into());
    e.von = Some("200 v.d.g.K".into());
    e.absaetze[3].text = "Sie lebt in Eishafen.".into();
    e.absaetze.push(Absatzeingabe { id: None, text: "Geheimer Nachtrag.\n\nUnd noch einer.".into(), nur_spielleitung: true, freigabe: None, beitrag: false });
    e.absaetze[1].nur_spielleitung = false;
    let g = Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    assert!(g.verschoben);
    assert_eq!(g.ids.len(), 5, "eine ID je Block des Entwurfs");
    assert_eq!(g.ids[3].as_deref(), Some("ab0004"));
    assert!(g.ids[4].is_some());
    assert!(!ort.path().join("Lebewesen/NPC/Berta.md").exists());
    let a = Artikel::lies_datei(&ort.path().join("Lebewesen/Held/Berta die Kluge.md")).unwrap();
    assert_eq!(a.kopf.id.als_str(), "berta0001", "die Kennung bleibt");
    assert_eq!(a.kopf.zeit.as_ref().unwrap().von, Some(Weltdatum::jahr(-200)));
    assert_eq!(a.absaetze.len(), 6);
    assert_eq!(a.absaetze[3].id.as_ref().unwrap().als_str(), "ab0004", "geänderter Absatz behält seine ID");
    let geheim = |i: usize| a.kopf.absaetze.get(a.absaetze[i].id.as_ref().unwrap()).and_then(|x| x.sicht.clone());
    assert_eq!(geheim(1), None, "das Geheimnis ist aufgehoben");
    assert_eq!(geheim(4), Some(Sicht::Spielleiter));
    assert_eq!(geheim(5), Some(Sicht::Spielleiter), "ein geteilter Block bleibt geheim");
}

#[test]
fn quelltext_behaelt_ids_gleicher_und_ersetzter_absaetze() {
    let alt: Vec<_> = ["A", "B", "C"].iter().enumerate().map(|(i, t)| crate::artikel::text::Absatz { id: Some(crate::kennung::AbsatzId::parse(&format!("id000{i}")).unwrap()), text: t.to_string() }).collect();
    let ids = ordne_ids(&alt, &["A".into(), "Neu".into(), "B2".into(), "C".into()]);
    let namen: Vec<_> = ids.iter().map(|i| i.as_ref().map(|x| x.als_str().to_string())).collect();
    assert_eq!(namen, [Some("id0000".into()), Some("id0001".into()), None, Some("id0002".into())]);

    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    e.quelltext = Some("## Leben\n\nGeheim: Kurt ist ihr Mann, wirklich.\n\n## Leben\n\nSie lebt in Eishafen.".into());
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    let e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    let ids: Vec<_> = e.absaetze.iter().map(|a| a.id.clone().unwrap()).collect();
    assert_eq!(ids, ["ab0001", "ab0002", "ab0003", "ab0004"]);
    assert!(e.absaetze[1].nur_spielleitung, "das Geheimnis hängt an der ID");
}

#[test]
fn quelltext_laesst_geheimes_geheim() {
    const G: &str = "Unter dem Turm liegt seit alter Zeit ein versiegelter Gang zum Fluss.";
    const A: &str = "Die Burg steht auf einem Felsen über dem Tal.";
    const B: &str = "Im Sommer kommen viele Händler aus dem Süden.";
    let kopf = "absaetze:\n  ab0002:\n    sicht: spielleiter\n";
    let text = format!("<!--^ab0001-->\n{A}\n\n<!--^ab0002-->\n{G}\n\n<!--^ab0003-->\n{B}");
    // Je Fall: die Fassungen, die nacheinander gespeichert werden. Am Ende
    // zählt, welche Absätze offen sind.
    let anders = "Vom Keller führt ein geheimer Weg bis ans Wasser hinunter.";
    let faelle: Vec<(&str, Vec<String>, Vec<&str>)> = vec![
        ("ans Ende", vec![format!("{A}\n\n{B}\n\n{G}")], vec![A, B]),
        ("an den Anfang", vec![format!("{G}\n\n{A}\n\n{B}")], vec![A, B]),
        ("ausgeschnitten, gespeichert, eingefügt", vec![format!("{A}\n\n{B}"), format!("{A}\n\n{B}\n\n{G}")], vec![A, B]),
        ("Absatz davor gelöscht und geändert", vec![format!("{G} Niemand kennt ihn.\n\n{B}")], vec![B]),
        ("Absatz davor gelöscht und neu geschrieben", vec![format!("{anders}\n\n{B}")], vec![B]),
        ("verschoben und geändert", vec![format!("{A}\n\n{B}\n\n{G} Niemand kennt ihn.")], vec![A, B]),
        ("nur ein Stück verschoben", vec![format!("{A}\n\n{B}\n\nein versiegelter Gang zum Fluss.")], vec![A, B]),
        ("an einen offenen Absatz gehängt", vec![format!("{A}\n\n{B} {G}")], vec![A]),
        ("gelöscht", vec![format!("{A}\n\n{B}")], vec![A, B]),
        ("offener Absatz geändert", vec![format!("{A} Sie ist alt.\n\n{G}\n\n{B}")], vec!["Die Burg steht auf einem Felsen über dem Tal. Sie ist alt.", B]),
    ];
    for (name, fassungen, offen) in faelle {
        let (ort, mut v, aufbau) = welt();
        let medien = ort.path().join("medien");
        schreibe(ort.path(), "Welt/Orte/Burg.md", &artikel("burg00001", "Burg", "welt", "Orte", kopf, &text));
        v.aktualisiere().unwrap();
        // Was der Editor sich seit dem Öffnen merkt.
        let mut gemerkt = vec![G.to_string()];
        for f in fassungen {
            let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("burg00001").unwrap();
            e.quelltext = Some(f);
            e.geheime_texte = gemerkt.clone();
            let g = Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
            gemerkt.extend(g.geheime_texte);
            v.aktualisiere().unwrap();
        }
        let e = Wiki::neu(&v, &aufbau, &medien).entwurf("burg00001").unwrap();
        let ist: Vec<_> = e.absaetze.iter().filter(|a| !a.nur_spielleitung).map(|a| a.text.trim()).collect();
        assert_eq!(ist, offen, "{name}");
    }
}

#[test]
fn geoeffnetes_schloss_bleibt_im_quelltext_offen() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    let frueher = e.absaetze[1].text.clone();
    e.absaetze[1].nur_spielleitung = false;
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    e.quelltext = Some(format!("Neu am Anfang.\n\n{frueher} Ergänzt."));
    e.geheime_texte = vec![frueher];
    let g = Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    assert!(g.geheime_texte.is_empty(), "{:?}", g.geheime_texte);
}

#[test]
fn anlegen_zufallsdatum_und_karten() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let k = schreiben::lege_an(&v, &aufbau, "  Neue   Heldin ", "lebewesen", Some("Held"), Some("berta0001")).unwrap();
    let a = Artikel::lies_datei(&ort.path().join("Lebewesen/Held/Neue Heldin.md")).unwrap();
    assert_eq!((a.kopf.id.clone(), a.kopf.sicht.clone(), a.kopf.stand.as_deref()), (k, Sicht::Spielleiter, Some("Neu")));
    assert!(matches!(schreiben::lege_an(&v, &aufbau, " ", "lebewesen", None, None), Err(Fehler::NameLeer)));

    schreibe(
        ort.path(),
        "Welt-Zeit/Kalender/Kurz.md",
        &artikel("kurzkal01", "Kurzkalender", "welt-zeit", "Kalender", "herkunft:\n  daten:\n    months:\n    - name: Eins\n      length: 2\n    - name: Zwei\n      length: 3\n", ""),
    );
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    for _ in 0..30 {
        let d = wiki.zufallsdatum("kurzkal01", Weltdatum::jahr(1200), Some(Weltdatum::tag(1200, 2, 2)), None).unwrap();
        assert!(d.jahr == 1200 && d.monat == Some(2) && (2..=3).contains(&d.tag.unwrap()), "{d}");
        let d = wiki.zufallsdatum("kurzkal01", Weltdatum::jahr(1201), Some(Weltdatum::tag(1200, 2, 2)), None).unwrap();
        assert!(d.monat.unwrap() <= 2 && d.tag.unwrap() <= 3);
    }
    assert!(wiki.zufallsdatum("berta0001", Weltdatum::jahr(1200), None, None).is_err(), "nur Kalender haben Monate");

    // Die Karte aus Kanka steht unter dem Nordreich; in der App wird sie zu Eishafen umgehängt.
    let mut nord = wiki.entwurf("nordreich1").unwrap();
    assert_eq!(nord.karten, ["karte0001"]);
    nord.karten.clear();
    wiki.speichere(&nord, false).unwrap();
    let mut hafen = wiki.entwurf("eishafen1").unwrap();
    hafen.karten.push("karte0001".into());
    wiki.speichere(&hafen, false).unwrap();
    drop(wiki);
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let einst = Wikieinstellungen::default();
    assert!(wiki.ansicht("nordreich1", &einst).unwrap().karten.is_empty());
    assert_eq!(wiki.ansicht("eishafen1", &einst).unwrap().karten[0].titel, "Karte des Nordens");
}

#[test]
fn bilder_landen_im_medienordner() {
    let ort = tempfile::tempdir().unwrap();
    let medien = ort.path().join("medien");
    assert_eq!(schreiben::lege_bild_ab(&medien, "Karte: Norden.PNG", b"bild").unwrap(), "bilder/Karte,-Norden.png");
    assert_eq!(schreiben::lege_bild_ab(&medien, "Karte: Norden.png", b"bild").unwrap(), "bilder/Karte,-Norden-2.png");
    assert_eq!(fs::read(medien.join("bilder/Karte,-Norden.png")).unwrap(), b"bild");
    assert!(schreiben::lege_bild_ab(&medien, "virus.exe", b"x").is_err());
    assert!(schreiben::lege_bild_ab(&medien, "leer.png", b"").is_err());
}

#[test]
fn vorschau_mit_verweisen_und_bildern() {
    let (ort, v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let html = wiki.vorschau(&["Zu [hier](artikel:eishafen1) ![Karte & Co](bilder/a&b.png) ![x](../geheim.png)".into(), "## Kopf".into()]);
    assert!(html[0].contains("Eishafen") || html[0].contains("eishafen1"), "{}", html[0]);
    let pfad = darstellung::esc(&medien.join("bilder/a&b.png").to_string_lossy());
    assert!(html[0].contains(&format!("data-medien=\"bilder/a&amp;b.png\" data-pfad=\"{pfad}\"")), "{}", html[0]);
    assert_eq!(html[0].matches("data-pfad").count(), 1, "nichts außerhalb des Medienordners");
    assert_eq!(wiki.bildpfad(&Some("../geheim.png".into())), None);
    assert!(html[1].starts_with("<h2"));
}

// ---------- Aufbau in der App ----------

/// Ein Arbeitsbereich mit der Testwelt als Artikeln.
pub(crate) fn bereich_mit_welt() -> (tempfile::TempDir, crate::datenordner::Arbeitsbereich, Verzeichnis) {
    use crate::datenordner::{Art, Datenordner};
    fn kopiere(von: &Path, nach: &Path) {
        fs::create_dir_all(nach).unwrap();
        for e in fs::read_dir(von).unwrap() {
            let e = e.unwrap();
            if e.path().is_dir() {
                kopiere(&e.path(), &nach.join(e.file_name()));
            } else {
                fs::copy(e.path(), nach.join(e.file_name())).unwrap();
            }
        }
    }
    let (welt_ort, _, aufbau) = welt();
    let ort = tempfile::tempdir().unwrap();
    let b = Datenordner::neu(ort.path().join("Daten")).lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
    b.speichere_aufbau(&aufbau).unwrap();
    kopiere(welt_ort.path(), &b.artikel_ordner());
    let mut v = Verzeichnis::neu(&b.artikel_ordner());
    v.aktualisiere().unwrap();
    (ort, b, v)
}

#[test]
fn kategorien_anlegen_umbenennen_und_nur_leer_loeschen() {
    use super::aufbauen::{aufbaustand, uebernimm_aufbau};
    let (_ort, b, mut v) = bereich_mit_welt();
    let stand = aufbaustand(&b, &v).unwrap();
    assert_eq!(stand.anzahl.get("lebewesen"), Some(&4));
    assert_eq!(stand.anzahl_unter.get("lebewesen/NPC"), Some(&2));

    // Neue Kategorie samt Feld bekommt Kennungen aus dem Namen; Lebewesen heißt jetzt Wesen.
    let mut neu = stand.aufbau.clone();
    neu.kategorien.push(crate::aufbau::Kategorie {
        name: "Götter & Geister".into(),
        felder: vec![crate::aufbau::Felddef { name: "Größte Tat".into(), art: crate::aufbau::Feldart::Datum, ..Default::default() }],
        ..Default::default()
    });
    neu.kategorien[0].name = "Wesen".into();
    neu.kategorien[0].symbol = Some("lebewesen--drache".into());
    let gespeichert = uebernimm_aufbau(&b, &v, None, neu).unwrap();
    let goetter = gespeichert.kategorien.last().unwrap();
    assert_eq!((goetter.kennung.as_str(), goetter.felder[0].kennung.as_str()), ("goetter-geister", "groesste-tat"));
    let wesen = &gespeichert.kategorien[0];
    assert_eq!(wesen.frueher, ["Lebewesen"]);
    assert!(b.artikel_ordner().join("Wesen/NPC/Berta.md").exists(), "der Ordner zieht mit um");
    assert_eq!(gespeichert.kategorie_namens("lebewesen").map(|k| k.name.as_str()), Some("Wesen"));
    assert_eq!(gespeichert.kategorie_namens("Lebewesen").map(|k| k.name.as_str()), Some("Wesen"), "Importe finden den alten Namen");

    // Neue Artikel beginnen leer und nur für die Spielleitung.
    v.aktualisiere().unwrap();
    let k = schreiben::lege_an(&v, &gespeichert, "Ira", "goetter-geister", None, None).unwrap();
    v.aktualisiere().unwrap();
    let a = v.lies(&k).unwrap();
    assert!(a.absaetze.is_empty());
    assert_eq!(a.kopf.sicht, Sicht::Spielleiter);

    // Volle Kategorien und Unter-Kategorien lassen sich nicht löschen, leere schon.
    let mut ohne = gespeichert.clone();
    ohne.kategorien.retain(|k| k.kennung != "voelker");
    assert!(matches!(uebernimm_aufbau(&b, &v, None, ohne), Err(Fehler::KategorieNichtLeer { anzahl: 1, .. })));
    let mut ohne = gespeichert.clone();
    ohne.kategorien[0].unter.retain(|u| u != "NPC");
    assert!(matches!(uebernimm_aufbau(&b, &v, None, ohne), Err(Fehler::KategorieNichtLeer { anzahl: 2, .. })));
    let mut ohne = gespeichert.clone();
    ohne.kategorien[0].unter.push("Leer".into());
    let mit_leer = uebernimm_aufbau(&b, &v, None, ohne).unwrap();
    let mut ohne = mit_leer.clone();
    ohne.kategorien[0].unter.retain(|u| u != "Leer");
    ohne.kategorien[0].felder.retain(|f| f.kennung != "status");
    let ohne_status = uebernimm_aufbau(&b, &v, None, ohne).unwrap();
    assert!(!ohne_status.kategorien[0].unter.contains(&"Leer".to_string()));
    // Das gelöschte Feld lässt seine Werte im Artikel stehen.
    v.aktualisiere().unwrap();
    let berta = v.lies(&Kennung::parse("berta0001").unwrap()).unwrap();
    assert!(berta.kopf.felder.contains_key("status"));

    // 0.5.1: Zwei Fenster gehen vom selben Stand aus. Das zweite überschreibt
    // die neue Kategorie des ersten nicht. Der Stand reist als JSON.
    let gesehen: crate::aufbau::Aufbau = serde_json::from_str(&serde_json::to_string(&b.aufbau().unwrap()).unwrap()).unwrap();
    let mut erstes = gesehen.clone();
    erstes.kategorien.push(crate::aufbau::Kategorie { name: "Schiffe".into(), ..Default::default() });
    let nach_dem_ersten = uebernimm_aufbau(&b, &v, Some(&gesehen), erstes).unwrap();
    let mut zweites = gesehen.clone();
    zweites.kategorien[0].unter.push("Zweites Fenster".into());
    assert!(matches!(uebernimm_aufbau(&b, &v, Some(&gesehen), zweites), Err(Fehler::AufbauInzwischenAnders)));
    assert_eq!(b.aufbau().unwrap(), nach_dem_ersten);
}

#[test]
fn unter_kategorien_umbenennen_und_artikel_umhaengen() {
    use super::aufbauen::{benenne_unter_um, verschiebe_artikel};
    let (_ort, b, mut v) = bereich_mit_welt();
    assert_eq!(benenne_unter_um(&b, &v, "lebewesen", "NPC", "Nichtspieler").unwrap(), 2);
    let aufbau = b.aufbau().unwrap();
    let leb = aufbau.kategorie("lebewesen").unwrap();
    assert_eq!(leb.unter[0], "Nichtspieler");
    assert_eq!(leb.unter_heute("NPC"), "Nichtspieler", "Importe kennen den alten Namen");
    assert!(b.artikel_ordner().join("Lebewesen/Nichtspieler/Kurt.md").exists());
    v.aktualisiere().unwrap();
    assert_eq!(v.lies(&Kennung::parse("kurt00001").unwrap()).unwrap().kopf.unter.as_deref(), Some("Nichtspieler"));
    assert!(benenne_unter_um(&b, &v, "lebewesen", "Held", "Nichtspieler").is_err(), "den Namen gibt es schon");

    // Zwei Artikel in Mengen nach Völker umhängen.
    let n = verschiebe_artikel(&b, &v, &["kurt00001".into(), "zora00001".into()], "voelker", Some("Sterbliche")).unwrap();
    assert_eq!(n, 2);
    v.aktualisiere().unwrap();
    let zora = v.lies(&Kennung::parse("zora00001").unwrap()).unwrap();
    assert_eq!((zora.kopf.typ.as_str(), zora.kopf.unter.as_deref()), ("voelker", Some("Sterbliche")));
    assert!(b.artikel_ordner().join("Völker/Sterbliche/Zora.md").exists());
    assert!(verschiebe_artikel(&b, &v, &["zora00001".into()], "gibtsnicht", None).is_err());
}

#[test]
fn freigabe_fuer_viele_artikel_setzen_und_zuruecknehmen() {
    use super::aufbauen::setze_sichten;
    use crate::sicht::Sicht;
    let (_ort, b, mut v) = bereich_mit_welt();
    let kurt = Kennung::parse("kurt00001").unwrap();
    let zora = Kennung::parse("zora00001").unwrap();
    let vorher = |v: &Verzeichnis, k: &Kennung| {
        let a = v.lies(k).unwrap();
        (a.kopf.titel.clone(), a.absaetze.iter().map(|x| x.text.clone()).collect::<Vec<_>>(), a.kopf.absaetze.clone(), a.kopf.felder.clone())
    };
    let (kurt_alt, zora_alt) = (vorher(&v, &kurt), vorher(&v, &zora));
    let frei = Sicht::Auswahl { spieler: vec![Kennung::parse("konto00001").unwrap()], gruppen: vec![] };
    let alt = setze_sichten(&b, &v, &[("kurt00001".into(), frei.clone()), ("zora00001".into(), frei.clone())]).unwrap();
    assert_eq!(alt.len(), 2);
    v.aktualisiere().unwrap();
    assert_eq!(v.lies(&kurt).unwrap().kopf.sicht, frei);
    assert_eq!(v.lies(&zora).unwrap().kopf.sicht, frei);
    assert_eq!(vorher(&v, &kurt), kurt_alt, "eine Freigabe ändert keinen Text");
    assert_eq!(vorher(&v, &zora), zora_alt);

    // Strg+Z: die alten Werte zurück.
    setze_sichten(&b, &v, &alt).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.lies(&kurt).unwrap().kopf.sicht, alt[0].1);
    assert_eq!(v.lies(&zora).unwrap().kopf.sicht, alt[1].1);
    assert!(setze_sichten(&b, &v, &[("gibtsnicht1".into(), Sicht::Alle)]).is_err());
}

#[test]
fn aufbau_geht_als_json_hin_und_zurueck() {
    let mut aufbau = Aufbau::aus_toml(AUFBAU).unwrap();
    aufbau.kategorien[0].weitere.insert("eigenes".into(), toml::Value::String("bleibt".into()));
    aufbau.kategorien[0].symbole.insert("NPC".into(), "lebewesen--npc".into());
    let json = serde_json::to_string(&aufbau).unwrap();
    let zurueck: Aufbau = serde_json::from_str(&json).unwrap();
    assert_eq!(zurueck, aufbau);
    // Was die Oberfläche als null schickt, ist dasselbe wie fehlend.
    let mut wert = serde_json::to_value(&aufbau).unwrap();
    wert["kategorie"][1]["symbol"] = serde_json::Value::Null;
    assert_eq!(serde_json::from_value::<Aufbau>(wert).unwrap(), aufbau);
}

// ---------- Auto-Verlinkung und Schlagworte ----------

/// Die Testwelt mit einigen Namen mehr: ein Reich mit Beinamen, zweimal
/// „Zentrum“, ein Artikel „X“ und einer mit zwei Buchstaben.
fn welt_mit_namen() -> (tempfile::TempDir, Verzeichnis, Aufbau) {
    let (ort, mut v, aufbau) = welt();
    let a = ort.path();
    schreibe(a, "Welt/Länder/Kaiserreich.md", &artikel("kaiser001", "Kaiserreich", "welt", "Länder", "namen:\n- Reich des Kaisers\n", "Ein Reich."));
    schreibe(a, "Welt/Orte/Zentrum.md", &artikel("zentrum01", "Zentrum", "welt", "Orte", "", "Ein Ort."));
    schreibe(a, "Lebewesen/Sonstiges/Zentrum.md", &artikel("zentrum02", "Zentrum", "lebewesen", "Sonstiges", "", "Eine Familie."));
    schreibe(a, "Lebewesen/Sonstiges/X.md", &artikel("xxxxxxxx1", "X", "lebewesen", "Sonstiges", "", "Ein Rätsel."));
    schreibe(a, "Lebewesen/Sonstiges/Al.md", &artikel("al0000001", "Al", "lebewesen", "Sonstiges", "", "Kurz."));
    v.aktualisiere().unwrap();
    (ort, v, aufbau)
}

#[test]
fn erkennt_namen_gebeugt_einmal_je_ziel_und_nicht_in_verweisen() {
    use super::verlinkung::{Umleitung, Verlinkung};
    let (ort, v, aufbau) = welt_mit_namen();
    let medien = ort.path().join("medien");
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let texte = vec![
        "## Kurt im Kaiserreich".to_string(),
        "Das Wesen des Kaiserreiches liegt fern. Im Eishafen wohnt Kurt, Kurts Frau ist [Berta](artikel:berta0001).".to_string(),
        "Al und X treffen x. Zentrum! Eishafen wieder, `Zora` und <!-- Zora -->, https://zora.de, Großen Reich, Kurt Kurt.".to_string(),
    ];
    let funde = |v: &Verlinkung| wiki.vorschlaege(v, Some("kurt00001"), &texte).vorschlaege;
    let leer = Verlinkung::default();
    let f = funde(&leer);
    let gefunden: Vec<(usize, &str, Vec<&str>)> = f.iter().map(|x| (x.absatz, x.text.as_str(), x.ziele.iter().map(|z| z.kennung.as_str()).collect())).collect();
    assert_eq!(
        gefunden,
        [
            (1, "Kaiserreiches", vec!["kaiser001"]),
            (1, "Eishafen", vec!["eishafen1"]),
            (2, "X", vec!["xxxxxxxx1"]),
            (2, "Zentrum", vec!["zentrum01", "zentrum02"]),
        ],
        "Überschriften, schon Verlinktes, der Artikel selbst, Kurzes, Code, HTML und Adressen zählen nicht; je Ziel nur die erste Nennung"
    );
    // Die Stelle ist in Bytes angegeben und passt zum Text.
    assert_eq!(&texte[1][f[0].start..f[0].ende], "Kaiserreiches");

    // Der Beiname wird erkannt, wenn der Titel nicht vorkommt; Ausnahmen nie.
    let ohne_titel = vec!["Im Reich des Kaisers ist Eishafen.".to_string()];
    let mit = Verlinkung { ausnahmen: vec!["eishafen".into()], ..Default::default() };
    let f = wiki.vorschlaege(&mit, None, &ohne_titel).vorschlaege;
    assert_eq!(f.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["Reich des Kaisers"]);

    // Die Umschreibliste lenkt einen Namen auf ein anderes Ziel.
    let um = Verlinkung { umleitungen: vec![Umleitung { name: "Zentrum".into(), ziel: "zentrum02".into() }], ..Default::default() };
    let f = wiki.vorschlaege(&um, None, &["Zentrum!".to_string()]);
    assert_eq!(f.vorschlaege[0].ziele.iter().map(|z| z.kennung.as_str()).collect::<Vec<_>>(), ["zentrum02"]);
    assert_eq!(f.html[&0], r#"<p><span class="vorschlag" data-vorschlag="0">Zentrum</span>!</p>"#);
}

#[test]
fn prueflauf_setzt_verweise_und_nimmt_sie_zurueck() {
    use super::verlinkung::{Setzung, Verlinkung, entlinke, verlinke};
    let (ort, mut v, aufbau) = welt_mit_namen();
    let medien = ort.path().join("medien");
    schreibe(ort.path(), "Lebewesen/Sonstiges/Ida.md", &artikel("ida000001", "Ida", "lebewesen", "Sonstiges", "", "Ida kennt Kurt aus Eishafen. Kurt auch."));
    v.aktualisiere().unwrap();
    let gruppen = Wiki::neu(&v, &aufbau, &medien).unverlinkte(&Verlinkung::default());
    let kurt = gruppen.iter().find(|g| g.name == "Kurt").unwrap();
    assert_eq!(kurt.stellen.len(), 1, "je Artikel nur die erste Nennung");
    let s = &kurt.stellen[0];
    assert_eq!((s.artikel.titel.as_str(), s.ausschnitt.as_str()), ("Ida", "Ida kennt <mark>Kurt</mark> aus Eishafen. Kurt auch."));
    // Berta nennt Kurt schon als Verweis: Dort gibt es nichts vorzuschlagen.
    assert!(!kurt.stellen.iter().any(|s| s.artikel.titel == "Berta"));

    let setzung = Setzung { artikel: "ida000001".into(), absatz: s.absatz, start: s.start, ende: s.ende, text: "Kurt".into(), ziel: "kurt00001".into() };
    assert_eq!(verlinke(&v, std::slice::from_ref(&setzung)).unwrap(), 1);
    let datei = ort.path().join("Lebewesen/Sonstiges/Ida.md");
    assert!(fs::read_to_string(&datei).unwrap().contains("Ida kennt [Kurt](artikel:kurt00001) aus Eishafen. Kurt auch."));
    assert_eq!(verlinke(&v, std::slice::from_ref(&setzung)).unwrap(), 0, "die Stelle passt nicht mehr: nichts doppelt");
    assert_eq!(entlinke(&v, &[setzung]).unwrap(), 1);
    assert!(fs::read_to_string(&datei).unwrap().contains("Ida kennt Kurt aus Eishafen. Kurt auch."));
}

#[test]
fn schlagworte_aus_text_feldern_kategorie_und_verweisen() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    schreibe(
        ort.path(),
        "Lebewesen/NPC/Hilde.md",
        &artikel(
            "hilde0001",
            "Hilde Sturm",
            "lebewesen",
            "NPC",
            "felder:\n  volk:\n  - eisvolk01\nabsaetze:\n  ab0002:\n    sicht: spielleiter\n",
            "<!--^ab0001-->\nHilde ist Schmiedin in [Eishafen](artikel:eishafen1). Die Schmiede steht am Hafen, und jede Schmiede braucht Kohle. Diese Kohle kommt aus dem Norden.\n\n<!--^ab0002-->\nIhr Geheimnis: Verrat am Verrat.",
        ),
    );
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let artikel = v.lies(&Kennung::parse("hilde0001").unwrap()).unwrap();
    let worte = wiki.schlagworte(&artikel);
    assert_eq!(worte.len(), 5, "höchstens fünf: {worte:?}");
    for w in ["Eisvolk", "Eishafen", "Schmiede", "Kohle"] {
        assert!(worte.contains(&w.to_string()), "{w} fehlt in {worte:?}");
    }
    assert!(!worte.iter().any(|w| w == "Verrat" || w == "Hilde" || w == "Diese" || w == "Sturm"), "Geheimes, der eigene Name und Füllwörter nicht: {worte:?}");

    // Beim Speichern entstehen sie von selbst, festgeschriebene bleiben.
    let mut e = wiki.entwurf("hilde0001").unwrap();
    let g = wiki.speichere(&e, false).unwrap();
    assert_eq!(g.schlagworte, worte);
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    e = wiki.entwurf("hilde0001").unwrap();
    assert_eq!(e.schlagworte, worte);
    e.schlagworte = vec![" Schmiedekunst ".into(), "schmiedekunst".into(), "".into()];
    e.schlagworte_fest = true;
    e.weitere_namen = vec!["Die Eiserne".into()];
    let g = wiki.speichere(&e, false).unwrap();
    assert_eq!(g.schlagworte, ["Schmiedekunst"]);

    // Die Suche findet weitere Namen wie Titel und Schlagworte wie Tags.
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let titel = |a: suche::Suchanfrage| wiki.suche(&a).treffer.into_iter().map(|t| t.artikel.titel).collect::<Vec<_>>();
    assert_eq!(titel(suche::Suchanfrage { text: "Eiserne".into(), umfang: suche::Umfang::NurTitel, ..Default::default() }), ["Hilde Sturm"]);
    assert_eq!(titel(suche::Suchanfrage { tags: vec!["schmiedekunst".into()], ..Default::default() }), ["Hilde Sturm"]);
    // Satzzeichen im Suchtext stören den genauen Treffer nicht.
    assert_eq!(titel(suche::Suchanfrage { text: "Hilde Sturm.".into(), umfang: suche::Umfang::NurTitel, ..Default::default() }).first().map(String::as_str), Some("Hilde Sturm"));
    assert_eq!(wiki.erzeuge_schlagworte().unwrap() > 0, true, "die übrigen Artikel bekommen welche");
    let berta = v.lies(&Kennung::parse("berta0001").unwrap()).unwrap();
    let vorher = berta.kopf.geaendert;
    v.aktualisiere().unwrap();
    let berta = v.lies(&Kennung::parse("berta0001").unwrap()).unwrap();
    assert_eq!(berta.kopf.geaendert, vorher, "der Änderungszeitpunkt bleibt");
    assert!(berta.kopf.schlagworte.contains(&"Eishafen".to_string()), "{:?}", berta.kopf.schlagworte);
    let hilde = v.lies(&Kennung::parse("hilde0001").unwrap()).unwrap();
    assert_eq!(hilde.kopf.schlagworte, ["Schmiedekunst"], "festgeschriebene bleiben");
}

#[test]
fn verlinkung_liegt_im_arbeitsbereich() {
    use super::verlinkung::{Umleitung, Verlinkung};
    let (_ort, b, v) = bereich_mit_welt();
    assert_eq!(b.verlinkung(&v).unwrap(), Verlinkung::default());
    let neu = Verlinkung {
        ausnahmen: vec![" Hafen ".into(), "hafen".into()],
        umleitungen: vec![Umleitung { name: "Der  Alte".into(), ziel: "kurt00001".into() }, Umleitung { name: "Kaputt".into(), ziel: "kein ziel".into() }],
    };
    b.speichere_verlinkung(&neu).unwrap();
    let gelesen = b.verlinkung(&v).unwrap();
    assert_eq!(gelesen.ausnahmen, ["Hafen"]);
    assert_eq!(gelesen.umleitungen, [Umleitung { name: "Der Alte".into(), ziel: "kurt00001".into() }]);
}

#[test]
fn schlagworte_aus_datei_mit_vorschau_und_zuruecknehmen() {
    use super::verlinkung::uebernimm_schlagworte;
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    schreibe(ort.path(), "Lebewesen/NPC/Ugo.md", &artikel("kanka4711", "Ugo der Graue", "lebewesen", "NPC", "schlagworte: [Alt]\n", "Ein Mann."));
    schreibe(ort.path(), "Lebewesen/NPC/Vera.md", &artikel("kanka4712", "Vera", "lebewesen", "NPC", "", "Eine Frau."));
    v.aktualisiere().unwrap();
    let datei = ort.path().join("Lebewesen/NPC/Ugo.md");
    let vorher = fs::read_to_string(&datei).unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let teil1 = "{\"entity_id\": 4711, \"name\": \"ugo  der graue\", \"schlagworte\": [\"Verrat\", \" verrat \", \"Söldner\", \"A\", \"B\", \"C\", \"D\"]}\n\nkaputt\n";
    let teil2 = "{\"entity_id\": 4712, \"name\": \"Vera Falsch\", \"schlagworte\": [\"Glaube\"]}\n{\"entity_id\": 9999, \"name\": \"Niemand\", \"schlagworte\": []}\n{\"entity_id\": 4712, \"name\": \"Vera\", \"schlagworte\": [\"Seuche\"]}\n";
    let plan = wiki.pruefe_schlagworte(&[("teil1.jsonl".into(), teil1.into()), ("teil2.jsonl".into(), teil2.into())]);
    assert_eq!(plan.fehlerhaft.len(), 1);
    assert!(plan.fehlerhaft[0].starts_with("teil1.jsonl, Zeile 3:"));
    assert_eq!(plan.ohne_artikel, [(9999, "Niemand".to_string())]);
    assert_eq!(plan.doppelt, [4712]);
    let ugo = &plan.uebernahmen[0];
    assert_eq!((ugo.titel.as_str(), ugo.name_passt, ugo.alt.as_slice()), ("Ugo der Graue", true, ["Alt".to_string()].as_slice()));
    assert_eq!(ugo.schlagworte, ["Verrat", "Söldner", "A", "B", "C"], "ohne Doppelte, höchstens fünf");
    assert_eq!((plan.uebernahmen[1].schlagworte.as_slice(), plan.uebernahmen[1].name_passt), (["Seuche".to_string()].as_slice(), true), "die letzte Zeile gilt");

    assert_eq!(uebernimm_schlagworte(&v, &plan.uebernahmen, false).unwrap(), 2);
    v.aktualisiere().unwrap();
    let a = v.lies(&Kennung::parse("kanka4711").unwrap()).unwrap();
    assert_eq!((a.kopf.schlagworte.len(), a.kopf.schlagworte_fest), (5, true));
    assert!(fs::read_to_string(&datei).unwrap().contains("2026-01-0"), "der Änderungszeitpunkt bleibt");
    assert_eq!(uebernimm_schlagworte(&v, &plan.uebernahmen, true).unwrap(), 2);
    let a = Artikel::lies_datei(&datei).unwrap();
    let alt = Artikel::lies(&vorher).unwrap();
    assert_eq!((a.kopf.schlagworte, a.kopf.schlagworte_fest, a.kopf.geaendert), (alt.kopf.schlagworte, false, alt.kopf.geaendert));
}

#[test]
fn weltdaten_mit_vorschau_und_zuruecknehmen() {
    use super::weltdaten::uebernimm_weltdaten;
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    schreibe(ort.path(), "Lebewesen/NPC/Ugo.md", &artikel("kanka4711", "Ugo der Graue", "lebewesen", "NPC", "schlagworte: [Söldner]\n", "Ein Mann."));
    schreibe(ort.path(), "Lebewesen/NPC/Vera.md", &artikel("kanka4712", "Vera", "lebewesen", "NPC", "", "Eine Frau."));
    v.aktualisiere().unwrap();
    let datei = ort.path().join("Lebewesen/NPC/Ugo.md");
    let vorher = Artikel::lies_datei(&datei).unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let text = "| Artikel | Kanka-ID | Weltdatum | Grundlage | Begründung |\n| --- | ---: | --- | --- | --- |\n\
        | Ugo der Graue | [4711](https://app.kanka.io/w/1/entities/4711) | 1227 | Direkt | Tod 1227 · **abgeschlossen** |\n\
        | Vera | [4712](https://app.kanka.io/w/1/entities/4712) | Neu | Prüfen | unsicher |\n\
        | Niemand | [9999](https://app.kanka.io/w/1/entities/9999) | Neu | Direkt | x |\n";
    let plan = wiki.pruefe_weltdaten(text);
    assert_eq!(plan.ohne_artikel, [(9999, "Niemand".to_string())]);
    assert_eq!(plan.neue_staende, ["1227"], "Neu gibt es schon, 1227 noch nicht");
    let ugo = &plan.uebernahmen[0];
    assert_eq!((ugo.stand.as_str(), ugo.alt_stand.as_deref(), ugo.abgeschlossen, ugo.pruefen), ("1227", Some("Altstand"), true, false));
    assert!(plan.uebernahmen[1].pruefen);

    assert_eq!(uebernimm_weltdaten(&v, &plan.uebernahmen, false).unwrap(), 2);
    let a = Artikel::lies_datei(&datei).unwrap();
    assert_eq!((a.kopf.stand.as_deref(), a.kopf.schlagworte.as_slice(), a.kopf.schlagworte_fest), (Some("1227"), ["Söldner".to_string(), "abgeschlossen".to_string()].as_slice(), true));
    assert_eq!(a.kopf.geaendert, vorher.kopf.geaendert, "der Änderungszeitpunkt bleibt");
    assert_eq!(uebernimm_weltdaten(&v, &plan.uebernahmen, false).unwrap(), 0, "ein zweites Mal ändert nichts");
    assert_eq!(uebernimm_weltdaten(&v, &plan.uebernahmen, true).unwrap(), 2);
    let a = Artikel::lies_datei(&datei).unwrap();
    assert_eq!((a.kopf.stand, a.kopf.schlagworte, a.kopf.schlagworte_fest), (vorher.kopf.stand, vorher.kopf.schlagworte, vorher.kopf.schlagworte_fest));
}

#[test]
fn lebende_liste_im_text_mit_spalten_und_bedingungen() {
    use super::listen::{Abfrage, Bedingung, Form};
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let abfrage = Abfrage {
        ueberschrift: Some("Das Eisvolk".into()),
        kategorie: Some("lebewesen".into()),
        unter: Some(String::new()),
        spalten: vec!["mitgliedschaft".into(), "status".into(), "status".into()],
        form: Form::Tabelle,
        bedingungen: vec![Bedingung { feld: "volk".into(), wert: "eisvolk01".into() }, Bedingung { feld: "".into(), wert: "x".into() }],
    };
    let block = abfrage.als_block().unwrap();
    assert!(block.starts_with("```liste\n") && block.ends_with("\n```"), "{block}");
    let gelesen = Abfrage::lies(&block).unwrap();
    assert_eq!((gelesen.unter.as_ref(), gelesen.spalten.len(), gelesen.bedingungen.len()), (None, 2, 1), "leere Angaben fallen weg");
    schreibe(ort.path(), "Lebewesen/NPC/Liste.md", &artikel("liste0001", "Listenartikel", "lebewesen", "NPC", "", &format!("Vorher.\n\n{block}\n\nNachher.")));
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);

    let a = w.ansicht("liste0001", &Wikieinstellungen::default()).unwrap();
    assert_eq!(a.absaetze.len(), 3);
    let liste = a.absaetze[1].liste.as_ref().expect("der Absatz ist eine Liste");
    assert_eq!(liste.beschreibung, "Lebewesen · Volk: Eisvolk");
    assert_eq!(liste.spalten.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Mitgliedschaft", "Status"]);
    assert_eq!(liste.zeilen.len(), 1);
    let berta = &liste.zeilen[0];
    assert_eq!(berta.artikel.titel, "Berta");
    let m = &berta.zellen[0];
    assert_eq!((m[0].text.as_str(), m[0].rolle.as_deref(), m[0].nur_spielleitung), ("Eisvolk", Some("Älteste"), false));
    assert!(m[1].fehlt && m[1].nur_spielleitung, "fehlendes Ziel in geheimer Angabe");
    assert_eq!(berta.zellen[1][0].text, "lebendig");

    // Die Liste zählt nicht als Text für Suche und Schlagworte; die Vorschau beschreibt sie.
    assert!(!w.verzeichnis.finde_str("liste0001").unwrap().such.woerter.contains(&"bedingung".to_string()));
    assert!(w.vorschau(&[block.clone()])[0].contains("Lebende Liste</strong> · Das Eisvolk · Lebewesen · Volk: Eisvolk · 1 Eintrag · Tabelle"));
    assert!(w.vorschau(&["```liste\nkategorie = \n```".into()])[0].contains("nicht lesbar"));

    // Ohne Bedingungen und Kategorie: alle Artikel.
    assert_eq!(w.lebende_liste(&Abfrage::default()).zeilen.len(), v.anzahl());
}

#[test]
fn familien_zeigen_ihre_mitglieder() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    schreibe(ort.path(), "Familien/Haus Frost.md", &artikel("frost0001", "Haus Frost", "familien", "", "", "Eine Familie."));
    schreibe(
        ort.path(),
        "Lebewesen/NPC/Kurt.md",
        &artikel("kurt00001", "Kurt", "lebewesen", "NPC", "felder:\n  mitgliedschaft:\n  - wert: frost0001\n    rolle: Erbe\n    zeit: { von: 1200 }\n", "Kurt."),
    );
    schreibe(ort.path(), "Familien/Haus Eis.md", &artikel("eis000001", "Haus Eis", "familien", "", "mitglieder_verbergen: true\n", "Versteckt."));
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let a = w.ansicht("frost0001", &Wikieinstellungen::default()).unwrap();
    let m = a.mitglieder.expect("Familien zeigen Mitglieder");
    assert_eq!(m.len(), 1);
    assert_eq!((m[0].artikel.titel.as_str(), m[0].feld.as_str(), m[0].rolle.as_deref(), m[0].zeit.as_deref()), ("Kurt", "Mitgliedschaft", Some("Erbe"), Some("seit 1200 n.d.g.K")));
    assert!(w.ansicht("eis000001", &Wikieinstellungen::default()).unwrap().mitglieder.is_none(), "ausgeblendet");
    assert!(w.ansicht("eisvolk01", &Wikieinstellungen::default()).unwrap().mitglieder.is_none(), "Völker zeigen keine Mitglieder");
    assert_eq!(w.mitglieder(&Kennung::parse("eisvolk01").unwrap()).len(), 2, "über Volk und Mitgliedschaft");
}

#[test]
fn gespeicherte_listen_im_arbeitsbereich() {
    use super::listen::{Abfrage, Gespeicherte};
    let (_ort, b, _v) = bereich_mit_welt();
    assert!(b.listen().unwrap().is_empty());
    let liste = |name: &str| Gespeicherte { name: name.into(), abfrage: Abfrage { kategorie: Some("lebewesen".into()), spalten: vec!["volk".into()], bedingungen: vec![super::listen::Bedingung { feld: "volk".into(), wert: "eisvolk01".into() }], ..Abfrage::default() } };
    let gespeichert = b.speichere_listen(&[liste(" Zwerge "), liste("Alle"), liste(""), liste("zwerge")]).unwrap();
    assert_eq!(gespeichert.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["Alle", "Zwerge"]);
    assert_eq!(b.listen().unwrap(), gespeichert);
}

#[test]
fn lese_ecke_liegt_getrennt_und_spitznamen_finden_artikel() {
    use crate::leseecke::{ADMIN, LeseEcke, Leseordner, Notiz};
    use std::collections::BTreeMap;
    let (_ort, b, v) = bereich_mit_welt();
    assert_eq!(b.lese_ecke(ADMIN).unwrap(), LeseEcke::default());
    let alt: jiff::Timestamp = "2026-01-01T00:00:00Z".parse().unwrap();
    let ecke = LeseEcke {
        favoriten: vec!["berta0001".into(), "berta0001".into(), "kein ziel".into(), "weg000001".into()],
        spitznamen: BTreeMap::from([("kurt00001".into(), vec![" Der Bär ".into(), "der bär".into()]), ("zora00001".into(), vec![" ".into()])]),
        ordner: vec![
            Leseordner { name: " Spielabend ".into(), voruebergehend: true, darin: None, artikel: vec!["kurt00001".into(), "kurt00001".into()], ..Leseordner::default() },
            Leseordner { name: "spielabend".into(), voruebergehend: false, darin: None, artikel: vec![], ..Leseordner::default() },
            Leseordner { name: "".into(), voruebergehend: false, darin: None, artikel: vec![], ..Leseordner::default() },
        ],
        notizen: vec![
            Notiz { id: "".into(), artikel: "berta0001".into(), text: " Wirkt verdächtig. ".into(), praesentation: String::new(), folie: None, fuer_admin: true, geaendert: alt, ..Notiz::default() },
            Notiz { id: "".into(), artikel: "berta0001".into(), text: "Und hat einen Hund.".into(), praesentation: String::new(), folie: None, fuer_admin: false, geaendert: alt, ..Notiz::default() },
            Notiz { id: "".into(), artikel: "kurt00001".into(), text: "  ".into(), praesentation: String::new(), folie: None, fuer_admin: false, geaendert: alt, ..Notiz::default() },
            Notiz { id: "".into(), artikel: "".into(), text: "Frei, ohne Artikel.".into(), praesentation: String::new(), folie: None, fuer_admin: false, geaendert: alt, ..Notiz::default() },
            Notiz { id: "".into(), artikel: "kein ziel".into(), text: "Kaputt.".into(), praesentation: String::new(), folie: None, fuer_admin: false, geaendert: alt, ..Notiz::default() },
            // Schritt 11: eine Notiz zu einer Folie, und eine mit unsinniger Präsentation.
            Notiz { id: "".into(), artikel: "".into(), text: "Zu Folie 3.".into(), praesentation: " abend0001 ".into(), folie: Some(2), fuer_admin: false, geaendert: alt, ..Notiz::default() },
            Notiz { id: "".into(), artikel: "".into(), text: "Wohin?".into(), praesentation: "../x".into(), folie: Some(1), fuer_admin: false, geaendert: alt, ..Notiz::default() },
        ],
        ..LeseEcke::default()
    };
    let gespeichert = b.speichere_lese_ecke(ADMIN, ecke).unwrap();
    assert_eq!(gespeichert.favoriten, ["berta0001", "weg000001"]);
    assert_eq!(gespeichert.spitznamen, BTreeMap::from([("kurt00001".to_string(), vec!["Der Bär".to_string()])]));
    assert_eq!((gespeichert.ordner.len(), gespeichert.ordner[0].name.as_str(), gespeichert.ordner[0].artikel.len()), (1, "Spielabend", 1));
    assert_eq!(gespeichert.notizen.len(), 5, "mehrere Notizen je Artikel, eine freie und zwei zu Folien");
    assert_eq!((gespeichert.notizen[3].praesentation.as_str(), gespeichert.notizen[3].folie), ("abend0001", Some(2)));
    assert_eq!((gespeichert.notizen[4].praesentation.as_str(), gespeichert.notizen[4].folie), ("", None), "Unsinn wird zur freien Notiz");
    assert_eq!(gespeichert.notizen[2].artikel, "", "freie Notiz ohne Artikel");
    assert!(!gespeichert.notizen[0].id.is_empty() && gespeichert.notizen[0].id != gespeichert.notizen[1].id);
    assert_ne!(gespeichert.notizen[0].geaendert, alt, "neuer Text, neuer Zeitpunkt");
    assert!(b.ordner.join("lese-ecke/admin.toml").is_file());
    assert!(!b.artikel_ordner().join("lese-ecke").exists(), "nicht bei den Artikeln");
    // Gleicher Text: der Zeitpunkt bleibt.
    let zeit = gespeichert.notizen[0].geaendert;
    assert_eq!(b.speichere_lese_ecke(ADMIN, gespeichert.clone()).unwrap().notizen[0].geaendert, zeit);
    assert_eq!(b.lese_ecke(ADMIN).unwrap(), gespeichert);

    let aufbau = b.aufbau().unwrap();
    let medien = b.medien_ordner();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let ansicht = w.leseansicht(gespeichert.clone());
    assert!(ansicht.artikel.contains_key("berta0001") && !ansicht.artikel.contains_key("weg000001"), "Gelöschtes fehlt nur in der Anzeige");
    let anfrage = suche::Suchanfrage { text: "Bär".into(), ..Default::default() };
    assert!(w.suche(&anfrage).treffer.is_empty());
    let treffer = w.suche_mit(&anfrage, &gespeichert.spitznamen, &BTreeMap::new()).treffer;
    assert_eq!(treffer.iter().map(|t| t.artikel.titel.as_str()).collect::<Vec<_>>(), ["Kurt"]);
    assert!(treffer[0].im_titel);
}

/// 0.4.7: „Titel, Text und Notizen“ findet auch, was nur in einer eigenen
/// Notiz steht; die anderen Umfänge finden es nicht.
#[test]
fn die_suche_findet_eigene_notizen_nur_auf_wunsch() {
    use crate::leseecke::{ADMIN, LeseEcke, Notiz};
    use std::collections::BTreeMap;
    let (_ort, b, v) = bereich_mit_welt();
    let notiz = |artikel: &str, text: &str| Notiz { id: String::new(), artikel: artikel.into(), praesentation: String::new(), folie: None, text: text.into(), fuer_admin: false, geaendert: "2026-01-01T00:00:00Z".parse().unwrap(), ..Notiz::default() };
    let ecke = b.speichere_lese_ecke(ADMIN, LeseEcke { notizen: vec![notiz("kurt00001", "Schuldet uns <b>Xylofone</b>"), notiz("", "Xylofon ohne Artikel")], ..LeseEcke::default() }).unwrap();
    let notizen = ecke.notizen_je_artikel();
    let (aufbau, medien) = (b.aufbau().unwrap(), b.medien_ordner());
    let w = Wiki::neu(&v, &aufbau, &medien);
    let suche = |text: &str, umfang| w.suche_mit(&suche::Suchanfrage { text: text.into(), umfang, ..Default::default() }, &BTreeMap::new(), &notizen).treffer;
    assert!(suche("xylofon", suche::Umfang::TitelUndText).is_empty());
    assert!(suche("xylofon", suche::Umfang::NurTitel).is_empty());
    let treffer = suche("Kurt xylofon", suche::Umfang::MitNotizen);
    assert_eq!(treffer.iter().map(|t| t.artikel.titel.as_str()).collect::<Vec<_>>(), ["Kurt"]);
    assert!(!treffer[0].im_titel);
    assert_eq!(suche("xylofon", suche::Umfang::MitNotizen)[0].ausschnitt.as_deref(), Some("Deine Notiz: Schuldet uns &lt;b&gt;<mark>Xylofon</mark>e&lt;/b&gt;"));
}

#[test]
fn stammbaum_mit_linien_platzhaltern_und_rahmen() {
    use crate::artikel::kopf::Baumperson;
    use crate::wiki::stammbaum::ist_platzhalter;
    let (_ort, b, mut v) = bereich_mit_welt();
    let mut aufbau = b.aufbau().unwrap();
    aufbau.kategorien.iter_mut().find(|k| k.kennung == "welt-zeit").unwrap().unter.push("Stammbäume".into());
    aufbau.kategorien[0].felder.iter_mut().find(|f| f.kennung == "volk").unwrap().im_stammbaum = true;
    for (k, n, g) in [("eltern", "Elternteil", "kind"), ("kind", "Kind", "eltern")] {
        aufbau.beziehungsarten.push(crate::aufbau::Beziehungsart { kennung: k.into(), name: n.into(), gegenstueck: Some(g.into()), ..Default::default() });
    }
    b.speichere_aufbau(&aufbau).unwrap();
    let medien = b.medien_ordner();
    macro_rules! wiki {
        () => {{
            v.aktualisiere().unwrap();
            Wiki::neu(&v, &aufbau, &medien)
        }};
    }

    // Aus der Familie (hier dem Volk) entsteht ein Baum mit den Mitgliedern.
    let baum = wiki!().lege_stammbaum_an("Stammbaum Eisvolk", "hoher-adel-gold", Some("eisvolk01")).unwrap();
    let baum = baum.als_str().to_string();
    let w = wiki!();
    let a = w.stammbaum(&baum).unwrap();
    assert_eq!(a.personen.iter().map(|p| p.titel.as_str()).collect::<Vec<_>>(), ["Berta"]);
    assert_eq!(a.familie.as_ref().unwrap().titel, "Eisvolk");
    assert_eq!(a.personen[0].rahmen, "hoher-adel-gold");
    assert_eq!(a.personen[0].symbole.iter().map(|s| s.titel.as_str()).collect::<Vec<_>>(), ["Eisvolk"], "Volk als Zeichen");
    assert!(w.ansicht(&baum, &Default::default()).unwrap().ist_stammbaum);
    assert_eq!(w.stammbaeume_zu("eisvolk01").len(), 1);

    // Kurt, Zora und ein Platzhalter kommen dazu; die Ehe Berta–Kurt steht schon bei Berta.
    let mut roh = a.roh.clone();
    roh.personen.push(Baumperson { id: "kurt00001".into(), name: None, sicht: None, rahmen: None, x: 200.0, y: 0.0 });
    roh.personen.push(Baumperson { id: "zora00001".into(), name: None, sicht: None, rahmen: None, x: 100.0, y: 320.0 });
    roh.personen.push(Baumperson { id: "platz-1".into(), name: Some(" Unbekannte Mutter ".into()), sicht: None, rahmen: None, x: 0.0, y: -320.0 });
    roh.oberhaupt = Some("kurt00001".into());
    w.speichere_stammbaum(&baum, roh).unwrap();
    let w = wiki!();
    assert_eq!(w.stammbaum(&baum).unwrap().roh.oberhaupt.as_deref(), Some("kurt00001"), "das Familienoberhaupt bleibt gespeichert");
    // Zora ist Kind von Berta, von Kurts Seite gespeichert als Kind; Berta ist Kind des Platzhalters.
    w.knuepfe(&baum, "kurt00001", "kind", "zora00001", None, false).unwrap();
    w.knuepfe(&baum, "zora00001", "eltern", "berta0001", None, true).unwrap();
    w.knuepfe(&baum, "berta0001", "eltern", "platz-1", None, false).unwrap();
    let w = wiki!();
    let a = w.stammbaum(&baum).unwrap();
    let mut linien: Vec<_> = a.linien.iter().map(|l| (l.von.as_str(), l.art.as_str(), l.nach.as_str(), l.nur_spielleitung, l.im_baum)).collect();
    linien.sort();
    assert_eq!(
        linien,
        [
            ("berta0001", "ehe", "kurt00001", false, false),
            ("berta0001", "eltern", "platz-1", false, true),
            ("zora00001", "eltern", "berta0001", true, false),
            ("zora00001", "eltern", "kurt00001", false, false),
        ],
        "in fester Richtung: das Kind trägt den Elternteil"
    );
    assert_eq!(a.personen.iter().find(|p| p.id == "platz-1").unwrap().titel, "Unbekannte Mutter");
    // Die Gegenseite zeigt die Beziehung im Artikel mit dem Gegenstück.
    let zora = w.ansicht("zora00001", &Default::default()).unwrap();
    assert!(zora.beziehungen.iter().any(|b| b.art == "Elternteil" && b.ziel.titel == "Kurt"));
    assert!(zora.stammbaeume.iter().any(|s| s.titel == "Stammbaum Eisvolk"));

    // Erneut knüpfen ersetzt (hier: nicht mehr geheim), lösen geht von beiden Seiten.
    w.knuepfe(&baum, "berta0001", "kind", "zora00001", None, false).unwrap();
    let w = wiki!();
    let a = w.stammbaum(&baum).unwrap();
    assert_eq!(a.linien.iter().filter(|l| l.nach == "berta0001" && l.von == "zora00001").map(|l| l.nur_spielleitung).collect::<Vec<_>>(), [false]);
    assert_eq!(w.loese(&baum, "kurt00001", "ehe", "berta0001", None).unwrap(), Some(false));
    assert_eq!(w.loese(&baum, "kurt00001", "ehe", "berta0001", None).unwrap(), None);

    // Eine Linie, die es schon gibt, bleibt, wie sie ist; gleich von welcher Seite.
    let w = wiki!();
    use crate::zeit::{Weltdatum, Zeitraum};
    let zeit = Zeitraum::von_bis(Some(Weltdatum::jahr(1210)), Some(Weltdatum::jahr(1230)));
    w.knuepfe_neu(&baum, "berta0001", "ehe", "kurt00001", None, true, None, Some(zeit.clone())).unwrap();
    macro_rules! ehen {
        () => {{
            v.aktualisiere().unwrap();
            let linien = Wiki::neu(&v, &aufbau, &medien).stammbaum(&baum).unwrap().linien;
            linien.into_iter().filter(|l| l.art == "ehe").map(|l| (l.von, l.nur_spielleitung, l.zeit)).collect::<Vec<_>>()
        }};
    }
    let davor = ehen!();
    assert_eq!(davor, [("berta0001".to_string(), true, Some(zeit.clone()))]);
    let w = wiki!();
    for (von, art, nach) in [("berta0001", "ehe", "kurt00001"), ("kurt00001", "ehe", "berta0001"), ("berta0001", "kind", "zora00001"), ("berta0001", "eltern", "platz-1")] {
        assert!(w.knuepfe_neu(&baum, von, art, nach, None, false, None, None).is_err(), "{von} {art} {nach}");
    }
    assert_eq!(ehen!(), davor, "nichts ist ersetzt");
    // Umstellen und lösen mit Zurückholen behalten den Zeitraum.
    let w = wiki!();
    w.knuepfe(&baum, "kurt00001", "ehe", "berta0001", None, false).unwrap();
    assert_eq!(ehen!(), [("kurt00001".to_string(), false, Some(zeit.clone()))]);
    let w = wiki!();
    w.loese(&baum, "kurt00001", "ehe", "berta0001", None).unwrap();
    assert!(ehen!().is_empty());
    let w = wiki!();
    w.knuepfe_neu(&baum, "kurt00001", "ehe", "berta0001", None, false, None, Some(zeit.clone())).unwrap();
    assert_eq!(ehen!(), [("kurt00001".to_string(), false, Some(zeit.clone()))]);
    // Zwei Ehen derselben Personen behalten beim Umstellen beide Zeiträume.
    let zweite = Zeitraum::von_bis(Some(Weltdatum::jahr(1240)), None);
    let w = wiki!();
    w.aendere_artikel("berta0001", |a| {
        let ziel = Kennung::parse("kurt00001").unwrap();
        a.kopf.beziehungen.push(crate::artikel::kopf::Beziehung { art: "ehe".into(), ziel, name: None, zeit: Some(zweite.clone()), sicht: None });
        true
    })
    .unwrap();
    v.aktualisiere().unwrap();
    let w = wiki!();
    w.knuepfe(&baum, "kurt00001", "ehe", "berta0001", None, true).unwrap();
    v.aktualisiere().unwrap();
    let ehen: Vec<_> = v.finde_str("kurt00001").unwrap().such.beziehungen.iter().filter(|b| b.art == "ehe").map(|b| (b.zeit.clone(), b.sicht.is_some())).collect();
    assert_eq!(ehen, [(Some(zeit), true), (Some(zweite), true)]);
    let w = wiki!();
    w.loese(&baum, "kurt00001", "ehe", "berta0001", None).unwrap();
    let w = wiki!();

    // Eigener Rahmen.
    w.setze_rahmen("kurt00001", Some("kleiner-adel-rot")).unwrap();
    let w = wiki!();
    let a = w.stammbaum(&baum).unwrap();
    let kurt = a.personen.iter().find(|p| p.id == "kurt00001").unwrap();
    assert_eq!((kurt.rahmen.as_str(), kurt.eigener_rahmen.as_deref()), ("kleiner-adel-rot", Some("kleiner-adel-rot")));
    assert!(!a.linien.iter().any(|l| l.art == "ehe"));

    // Der Platzhalter wird ein Artikel; seine Linie wandert zu Berta.
    let neu = w.wandle_platzhalter(&baum, "platz-1", "lebewesen", Some("NPC")).unwrap();
    let w = wiki!();
    let a = w.stammbaum(&baum).unwrap();
    assert!(a.personen.iter().all(|p| !ist_platzhalter(&p.id)));
    let mutter = a.personen.iter().find(|p| p.id == neu.als_str()).unwrap();
    assert_eq!(mutter.titel, "Unbekannte Mutter");
    assert!(a.linien.iter().any(|l| l.von == "berta0001" && l.art == "eltern" && l.nach == neu.als_str() && !l.im_baum));
    assert!(a.roh.linien.is_empty());
    // Ohne Unter-Kategorie „Stammbäume“ geht es nicht.
    let mut ohne = aufbau.clone();
    ohne.kategorien.iter_mut().for_each(|k| k.unter.retain(|u| u != "Stammbäume"));
    let w2 = Wiki::neu(&v, &ohne, &medien);
    assert!(w2.lege_stammbaum_an("X", "gewoehnlich-gold", None).is_err());
}

#[test]
fn familien_einlesen_mit_baeumen_wappen_und_zuruecknehmen() {
    use super::familien::{nimm_familien_zurueck, uebernimm_familien};
    let ort = tempfile::tempdir().unwrap();
    let a = ort.path();
    let aufbau_text = format!(
        "{AUFBAU}\n[[kategorie]]\nkennung = \"familien\"\nname = \"Familien\"\nunter = [\"Hochadel\"]\n\n[[beziehung]]\nkennung = \"eltern\"\nname = \"Elternteil\"\ngegenstueck = \"kind\"\n\n[[beziehung]]\nkennung = \"kind\"\nname = \"Kind\"\ngegenstueck = \"eltern\"\n\n[[beziehung]]\nkennung = \"adoptiveltern\"\nname = \"Adoptivelternteil\"\ngegenstueck = \"adoptivkind\"\n\n[[beziehung]]\nkennung = \"adoptivkind\"\nname = \"Adoptivkind\"\ngegenstueck = \"adoptiveltern\"\n"
    )
    .replace(
        "[[kategorie.feld]]\n    kennung = \"alter\"",
        "[[kategorie.feld]]\n    kennung = \"familie\"\n    name = \"Familie\"\n    art = \"verweis\"\n    ziel = [\"familien\"]\n    mehrfach = true\n    [[kategorie.feld]]\n    kennung = \"alter\"",
    );
    let aufbau = Aufbau::aus_toml(&aufbau_text).unwrap();
    schreibe(a, "Familien/Hochadel/Sturm.md", &artikel("kanka1000100", "Haus Sturm", "familien", "Hochadel", "bild: wappen/sturm.png\n", ""));
    schreibe(a, "Familien/Hochadel/Fels.md", &artikel("kanka1000200", "Haus Fels", "familien", "Hochadel", "bild: wappen/fels.png\n", ""));
    let figur = |id: &str, titel: &str, haeuser: &str| artikel(id, titel, "lebewesen", "NPC", &format!("felder:\n  familie: [{haeuser}]\n"), "Text.");
    schreibe(a, "Lebewesen/NPC/Alrik.md", &figur("kanka1000001", "Alrik Sturm", "kanka1000100"));
    schreibe(a, "Lebewesen/NPC/Berta.md", &figur("kanka1000002", "Berta Fels", "kanka1000200, kanka1000100"));
    schreibe(a, "Lebewesen/NPC/Cora.md", &figur("kanka1000003", "Cora Sturm", "kanka1000100"));
    schreibe(a, "Lebewesen/NPC/Dirk.md", &figur("kanka1000004", "Dirk Fels", "kanka1000200"));
    let mut v = Verzeichnis::neu(a);
    v.aktualisiere().unwrap();
    let medien = a.join("medien");
    let vorher = fs::read_to_string(a.join("Lebewesen/NPC/Cora.md")).unwrap();
    let text = r#"{"entity_id": 1000001, "name": "Alrik Sturm", "familie": "Sturm", "eltern": [{"name": "Unbekannter Vater"}], "ehepartner": [1000002], "sicher": true, "begruendung": "x"}
{"entity_id": 1000002, "name": "Berta Fels", "familie": "Sturm", "eltern": [1000004], "ehepartner": [1000001], "sicher": true, "begruendung": "x"}

{"entity_id": 1000003, "name": "Cora", "familie": "Sturm", "eltern": [1000001, 1000002], "ehepartner": [], "adoptiv_eltern": [{"name": "Amme Grete"}], "sicher": false, "begruendung": "erschlossen"}
{"entity_id": 1000009, "name": "Niemand", "familie": "Sturm", "eltern": [], "ehepartner": [], "sicher": true, "begruendung": ""}
kaputt
"#;
    let plan = Wiki::neu(&v, &aufbau, &medien).pruefe_familien(text);
    assert_eq!(plan.personen.len(), 3);
    assert_eq!(plan.ohne_artikel, [(1000009, "Niemand".to_string())]);
    assert_eq!(plan.fehlerhaft.len(), 1);
    assert_eq!(plan.neue_linien, 4, "Ehe einmal, Berta–Dirk, Cora zu beiden Eltern");
    assert!(!plan.personen[2].sicher && !plan.personen[2].name_passt, "„Cora“ ist nicht „Cora Sturm“");
    // Der Baum kennt das Haus Sturm nur über den Namen „Sturm“ nicht; der Titel heißt „Haus Sturm“.
    assert_eq!(plan.baeume.len(), 1);
    assert_eq!((plan.baeume[0].personen, plan.baeume[0].platzhalter, plan.baeume[0].artikel.as_deref()), (4, 2, None));

    // Mit passendem Namen findet es den Familienartikel.
    let text = text.replace("\"familie\": \"Sturm\"", "\"familie\": \"Haus Sturm\"");
    let plan = Wiki::neu(&v, &aufbau, &medien).pruefe_familien(&text);
    assert_eq!(plan.baeume[0].artikel.as_deref(), Some("kanka1000100"));
    let protokoll = uebernimm_familien(&Wiki::neu(&v, &aufbau, &medien), &plan.personen).unwrap();
    assert_eq!((protokoll.linien.len(), protokoll.neue_baeume.len()), (4, 1));
    let cora = Artikel::lies_datei(&a.join("Lebewesen/NPC/Cora.md")).unwrap();
    assert_eq!(cora.kopf.beziehungen.iter().map(|b| (b.art.as_str(), b.ziel.als_str())).collect::<Vec<_>>(), [("eltern", "kanka1000001"), ("eltern", "kanka1000002")]);
    assert_eq!(cora.kopf.geaendert, Artikel::lies(&vorher).unwrap().kopf.geaendert, "der Änderungszeitpunkt bleibt");
    v.aktualisiere().unwrap();

    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let baum = wiki.stammbaum(&protokoll.neue_baeume[0]).unwrap();
    assert_eq!(baum.titel, "Stammbaum Haus Sturm");
    assert!(baum.wappen.as_deref().is_some_and(|w| w.ends_with("sturm.png")));
    assert_eq!(baum.personen.len(), 6, "vier Charaktere, zwei Platzhalter");
    let haus = |id: &str| baum.personen.iter().find(|p| p.id == id).and_then(|p| p.haus.as_ref()).map(|h| h.titel.clone());
    assert_eq!(haus("kanka1000002").as_deref(), Some("Haus Fels"), "Berta trägt das Wappen ihres Geburtshauses");
    assert_eq!(haus("kanka1000003").as_deref(), Some("Haus Sturm"));
    assert!(baum.linien.iter().any(|l| l.von == "kanka1000003" && l.art == "adoptiveltern" && l.im_baum));
    assert_eq!(baum.linien.iter().filter(|l| !l.im_baum).count(), 4);
    let baumartikel = Artikel::lies_datei(&v.datei(&Kennung::parse(&protokoll.neue_baeume[0]).unwrap()).unwrap()).unwrap();
    assert_eq!((baumartikel.kopf.typ.as_str(), baumartikel.kopf.unter.as_deref(), baumartikel.kopf.bild.as_deref()), ("familien", Some("Stammbäume"), Some("wappen/sturm.png")));

    // Ein zweites Einlesen ergänzt den Baum und ändert nichts doppelt.
    let zweites = uebernimm_familien(&wiki, &plan.personen).unwrap();
    assert_eq!((zweites.linien.len(), zweites.neue_baeume.len(), zweites.ergaenzt.len()), (0, 0, 0));

    assert_eq!(nimm_familien_zurueck(&wiki, &protokoll).unwrap(), 4);
    assert!(Artikel::lies_datei(&a.join("Lebewesen/NPC/Cora.md")).unwrap().kopf.beziehungen.is_empty());
}

#[test]
fn stammbaeume_ziehen_zu_den_familien() {
    use crate::wiki::aufbauen::stammbaeume_zu_familien;
    let (_ort, b, mut v) = bereich_mit_welt();
    let mut aufbau = b.aufbau().unwrap();
    aufbau.kategorien.iter_mut().find(|k| k.kennung == "welt-zeit").unwrap().unter.push("Stammbäume".into());
    b.speichere_aufbau(&aufbau).unwrap();
    v.aktualisiere().unwrap();
    let medien = b.medien_ordner();
    let baum = Wiki::neu(&v, &aufbau, &medien).lege_stammbaum_an("Alter Baum", "gewoehnlich-gold", None).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.finde(&baum).unwrap().typ, "welt-zeit");

    // Ohne Kategorie Familien bleibt alles, wie es ist.
    assert_eq!(stammbaeume_zu_familien(&b, &v).unwrap(), 0);
    assert!(b.aufbau().unwrap().kategorie("welt-zeit").unwrap().unter.iter().any(|u| u == "Stammbäume"));

    let mut aufbau = b.aufbau().unwrap();
    aufbau.kategorien.push(crate::aufbau::Kategorie { kennung: "fam".into(), name: "Familien".into(), unter: vec!["Hochadel".into()], ..Default::default() });
    b.speichere_aufbau(&aufbau).unwrap();
    assert_eq!(stammbaeume_zu_familien(&b, &v).unwrap(), 1);
    let aufbau = b.aufbau().unwrap();
    assert_eq!(aufbau.kategorie("fam").unwrap().unter, ["Hochadel", "Stammbäume"]);
    assert!(!aufbau.kategorie("welt-zeit").unwrap().unter.iter().any(|u| u == "Stammbäume"));
    v.aktualisiere().unwrap();
    let e = v.finde(&baum).unwrap();
    assert_eq!((e.typ.as_str(), e.unter.as_deref()), ("fam", Some("Stammbäume")));
    assert_eq!(stammbaeume_zu_familien(&b, &v).unwrap(), 0, "ein zweites Mal ändert nichts");
}

// ---------- Datenprüfung ----------

/// Dieselben Fälle wie im Editor (src/lib/leereUeberschriften.test.ts).
#[test]
fn leere_ueberschriften_sind_genau_die_beschriebenen() {
    use crate::artikel::text::Absatz;
    use crate::kennung::Kennung;
    use crate::sicht::Sicht;
    let faelle: serde_json::Value = serde_json::from_str(include_str!("../../../src/lib/ueberschriftfaelle.json")).unwrap();
    let sicht = |s: &str| match s.split_once(':') {
        Some(("s", k)) => Sicht::Auswahl { spieler: vec![Kennung::parse(k).unwrap()], gruppen: vec![] },
        Some((_, k)) => Sicht::Auswahl { spieler: vec![], gruppen: vec![Kennung::parse(k).unwrap()] },
        None if s == "sl" => Sicht::Spielleiter,
        None => Sicht::Alle,
    };
    for f in faelle.as_array().unwrap() {
        let mut a = crate::artikel::Artikel::neu("Fall", "welt");
        a.kopf.sicht = sicht(f["artikel"].as_str().unwrap_or("alle"));
        for t in f["absaetze"].as_array().unwrap() {
            let absatz = Absatz::neu(t[0].as_str().unwrap());
            let s = sicht(t[1].as_str().unwrap());
            let angaben = a.kopf.absaetze.entry(absatz.id.clone().unwrap()).or_default();
            angaben.sicht = (s != Sicht::Alle).then_some(s);
            angaben.beitrag = !t[2].is_null();
            a.absaetze.push(absatz);
        }
        let leer: Vec<u64> = super::pruefung::leere_ueberschriften(&a).into_iter().map(|i| i as u64).collect();
        let soll: Vec<u64> = f["leer"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
        assert_eq!(leer, soll, "{}", f["name"]);
    }
}

/// Alle Dateien eines Ordners mit Inhalt und Zeitstempel, um zu sehen, ob
/// sich etwas geändert hat.
fn schnappschuss(ordner: &Path) -> Vec<(std::path::PathBuf, Vec<u8>, Option<std::time::SystemTime>)> {
    let mut aus = Vec::new();
    let mut offen = vec![ordner.to_path_buf()];
    while let Some(o) = offen.pop() {
        for e in fs::read_dir(&o).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                offen.push(p);
            } else {
                aus.push((p.clone(), fs::read(&p).unwrap(), fs::metadata(&p).unwrap().modified().ok()));
            }
        }
    }
    aus.sort_by(|a, b| a.0.cmp(&b.0));
    aus
}

/// Abnahme: Die Datenprüfung findet in einer Testkopie mit eingebauten
/// Fehlern jeden davon und ändert keine Datei.
#[test]
fn datenpruefung_findet_jeden_fehler_und_aendert_nichts() {
    use super::pruefung::Fundart;
    let (ort, _, mut aufbau) = welt();
    let a = ort.path();
    // Eingebaute Fehler zu denen aus der Welt (Verweis auf „niemand01“,
    // Mitgliedschaft „fehlt0001“, zwei fehlende Bilder):
    schreibe(a, "Doppelt/Kurt.md", &artikel("kurt00001", "Kurt Zwei", "lebewesen", "NPC", "", "Noch ein Kurt."));
    schreibe(a, "Lose/Ohne.md", &artikel("ohnekat01", "Ohne Kategorie", "\"\"", "", "", "Nichts."));
    schreibe(a, "Lose/Fremd.md", &artikel("fremdkat1", "Fremde Kategorie", "gibtsnicht", "", "", "Nichts."));
    schreibe(a, "Lose/Falsch.md", &artikel("falsch001", "Falsche Unterkategorie", "welt", "Meere", "", "Nichts."));
    schreibe(a, "Lebewesen/NPC/Garv.md", &artikel("garv00001", "Garv", "lebewesen", "NPC", "felder:\n  volk:\n  - eisvolk01\n  mitgliedschaft:\n  - eisvolk01\n", "Kaiser."));
    schreibe(
        a,
        "Lebewesen/Stammbaum/Baum.md",
        &artikel(
            "baum00001",
            "Baum der Garven",
            "lebewesen",
            "Sonstiges",
            "stammbaum:\n  rahmen: gold\n  familie: haus00001\n  personen:\n  - id: garv00001\n    x: 0\n    \"y\": 0\n  - id: weg000001\n    x: 100\n    \"y\": 0\n  - id: garv00001\n    x: 200\n    \"y\": 0\n  - id: platz-1\n    name: Mutter\n    x: 0\n    \"y\": -300\n  linien:\n  - von: garv00001\n    art: eltern\n    nach: platz-9\n",
            "",
        ),
    );
    schreibe(a, "Kaputt/Kaputt.md", "---\nid: [nicht lesbar\n---\n");
    // Garv trägt das Eisvolk als Volk und als Mitgliedschaft; beide Felder erscheinen im Stammbaum.
    for f in aufbau.kategorien.iter_mut().flat_map(|k| k.felder.iter_mut()) {
        if f.kennung == "volk" || f.kennung == "mitgliedschaft" {
            f.im_stammbaum = true;
        }
    }
    let mut v = Verzeichnis::neu(a);
    v.aktualisiere().unwrap();
    let medien = a.join("medien");
    let vorher = schnappschuss(a);
    let bericht = Wiki::neu(&v, &aufbau, &medien).pruefe();
    assert_eq!(schnappschuss(a), vorher, "die Prüfung ändert keine Datei");

    let hat = |art: Fundart, kennung: Option<&str>, teil: &str| {
        bericht.funde.iter().any(|f| f.art == art && f.kennung.as_deref() == kennung && f.text.contains(teil))
    };
    let texte: Vec<String> = bericht.funde.iter().map(|f| format!("{:?} {:?} {}", f.art, f.kennung, f.text)).collect();
    let alle = texte.join("\n");
    assert!(hat(Fundart::KaputterVerweis, Some("berta0001"), "niemand01"), "{alle}");
    assert!(hat(Fundart::KaputterVerweis, Some("berta0001"), "Mitgliedschaft"), "{alle}");
    assert!(hat(Fundart::DoppelteKennung, Some("kurt00001"), "2 Dateien"), "{alle}");
    assert!(hat(Fundart::OhneKategorie, Some("ohnekat01"), "keine Kategorie"), "{alle}");
    assert!(hat(Fundart::OhneKategorie, Some("fremdkat1"), "gibtsnicht"), "{alle}");
    assert!(hat(Fundart::OhneKategorie, Some("falsch001"), "Meere"), "{alle}");
    assert!(hat(Fundart::BildFehlt, Some("berta0001"), "figuren/berta.png"), "{alle}");
    assert!(hat(Fundart::BildFehlt, Some("karte0001"), "karten/nord.png"), "{alle}");
    assert!(hat(Fundart::Stammbaum, Some("garv00001"), "Eisvolk"), "doppeltes Zeichen wie im Fall Garvius\n{alle}");
    assert!(hat(Fundart::Stammbaum, Some("baum00001"), "weg000001"), "{alle}");
    assert!(hat(Fundart::Stammbaum, Some("baum00001"), "doppelt"), "{alle}");
    assert!(hat(Fundart::Stammbaum, Some("baum00001"), "platz-9"), "{alle}");
    assert!(hat(Fundart::Stammbaum, Some("baum00001"), "haus00001"), "{alle}");
    let platz: Vec<_> = bericht.funde.iter().filter(|f| f.art == Fundart::PlatzhalterSichtbar).collect();
    assert_eq!(platz.len(), 1, "je Baum ein Hinweis\n{alle}");
    assert!(platz[0].stammbaum && platz[0].kennung.as_deref() == Some("baum00001") && platz[0].text.contains("„Mutter“"), "mit Verweis auf den Baum");
    assert!(bericht.funde.iter().any(|f| f.art == Fundart::Unlesbar && f.datei.as_deref() == Some("Kaputt/Kaputt.md")), "{alle}");
    // Ein Klick öffnet den richtigen Artikel oder Baum.
    let baumfund = bericht.funde.iter().find(|f| f.kennung.as_deref() == Some("baum00001")).unwrap();
    assert!(baumfund.stammbaum, "ein Fund im Baum öffnet den Baum");
    let artikelfund = bericht.funde.iter().find(|f| f.kennung.as_deref() == Some("berta0001")).unwrap();
    assert!(!artikelfund.stammbaum && artikelfund.titel == "Berta");
    // Gesunde Artikel bleiben ohne Fund.
    assert!(!bericht.funde.iter().any(|f| f.kennung.as_deref() == Some("zora00001")), "{alle}");
}

/// Abnahme: „Suchindex neu aufbauen“ ändert keinen Artikel, und die Suche
/// findet danach dasselbe wie vorher.
#[test]
fn suchindex_neu_aufbauen_findet_dasselbe() {
    let (ort, v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let vorher_dateien = schnappschuss(ort.path());
    let woerter = ["nord", "arni", "Hafenstadt", "Eishafn", "volk", "Kurt"];
    let vorher: Vec<Vec<String>> = {
        let wiki = Wiki::neu(&v, &aufbau, &medien);
        woerter.iter().map(|w| such(&wiki, w)).collect()
    };
    let mut neu = Verzeichnis::neu(v.ordner());
    neu.aktualisiere().unwrap();
    let wiki = Wiki::neu(&neu, &aufbau, &medien);
    let nachher: Vec<Vec<String>> = woerter.iter().map(|w| such(&wiki, w)).collect();
    assert_eq!(nachher, vorher);
    assert!(vorher.iter().all(|t| !t.is_empty()), "jedes Suchwort findet etwas");
    assert_eq!(schnappschuss(ort.path()), vorher_dateien, "kein Artikel ändert sich");
}

/// Fehler aus dem Fehlerbericht vom 17.12.2026: Trägt eine Person dasselbe
/// Zeichen in zwei Feldern, die nicht nebeneinander stehen (Fall Garvius),
/// kam es im Baum zweimal vor und der Baum ließ sich nicht zeichnen.
#[test]
fn stammbaum_zeigt_gleiches_zeichen_nur_einmal() {
    let (ort, _, mut aufbau) = welt();
    let a = ort.path();
    schreibe(
        a,
        "Lebewesen/NPC/Garv.md",
        &artikel("garv00001", "Garv", "lebewesen", "NPC", "felder:\n  volk:\n  - eisvolk01\n  - nordreich1\n  mitgliedschaft:\n  - eisvolk01\n  - nordreich1\n", "Kaiser."),
    );
    schreibe(
        a,
        "Welt/Stammbäume/Garven.md",
        &artikel("baum00001", "Baum der Garven", "welt", "", "stammbaum:\n  personen:\n  - id: garv00001\n    x: 0\n    \"y\": 0\n", "Ein Baum."),
    );
    for f in aufbau.kategorien.iter_mut().flat_map(|k| k.felder.iter_mut()) {
        if f.kennung == "volk" || f.kennung == "mitgliedschaft" {
            f.im_stammbaum = true;
        }
    }
    let mut v = Verzeichnis::neu(a);
    v.aktualisiere().unwrap();
    let medien = a.join("medien");
    let baum = Wiki::neu(&v, &aufbau, &medien).stammbaum("baum00001").unwrap();
    let garv = baum.personen.iter().find(|p| p.id == "garv00001").unwrap();
    assert_eq!(garv.symbole.iter().map(|s| s.titel.as_str()).collect::<Vec<_>>(), ["Eisvolk", "Nordreich"], "jedes Zeichen einmal, in der ersten Reihenfolge");
}

// ---------- Papierkorb, Artikel leeren ----------

/// Alle Dateien unter einem Ordner mit ihrem Inhalt.
fn dateien(ordner: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut aus = std::collections::BTreeMap::new();
    let mut offen = vec![ordner.to_path_buf()];
    while let Some(o) = offen.pop() {
        for e in fs::read_dir(&o).unwrap().flatten() {
            if e.path().is_dir() {
                offen.push(e.path());
            } else {
                aus.insert(e.path().strip_prefix(ordner).unwrap().to_string_lossy().replace('\\', "/"), fs::read(e.path()).unwrap());
            }
        }
    }
    aus
}

#[test]
fn zwanzig_artikel_in_den_papierkorb_und_zurueck() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let a = b.artikel_ordner();
    let kennungen: Vec<String> = (1..=20).map(|i| format!("figur{i:04}")).collect();
    for (i, k) in kennungen.iter().enumerate() {
        let vor = if i == 0 { "berta0001".to_string() } else { kennungen[i - 1].clone() };
        schreibe(&a, &format!("Lebewesen/NPC/Figur {i}.md"), &artikel(k, &format!("Figur {i}"), "lebewesen", "NPC", "bild: figuren/f.png\n", &format!("Kennt [jemanden](artikel:{vor}).")));
    }
    schreibe(&a, "Lebewesen/NPC/Zeiger.md", &artikel("zeiger001", "Zeiger", "lebewesen", "NPC", "", "Siehe [Figur 3](artikel:figur0004)."));
    let vorher = dateien(&a);
    let aufbau = b.aufbau().unwrap();
    let medien = b.medien_ordner();
    v.aktualisiere().unwrap();

    let eintraege: Vec<String> = {
        let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
        kennungen.iter().map(|k| w.wirf_artikel_weg(k).unwrap()).collect()
    };
    assert_eq!(eintraege.len(), 20);
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    assert!(kennungen.iter().all(|k| v.finde_str(k).is_none()), "alle 20 sind weg");
    // Der Verweis bleibt, wie er ist, und zeigt nur einen Hinweis.
    let html: String = w.ansicht("zeiger001", &Default::default()).unwrap().absaetze.iter().map(|x| x.html.clone()).collect();
    assert!(html.contains("verweis fehlt im-papierkorb") && html.contains("„Figur 3“ liegt im Papierkorb"), "{html}");
    assert!(fs::read_to_string(a.join("Lebewesen/NPC/Zeiger.md")).unwrap().contains("(artikel:figur0004)"), "der Text ist unverändert");

    // Zurück, auch mit einem frisch gelesenen Papierkorb (wie nach einem Neustart).
    for id in &eintraege {
        b.papierkorb().stelle_wieder_her(id).unwrap();
    }
    assert_eq!(dateien(&a), vorher, "alles wieder an seinem Ort, Byte für Byte");
    assert!(b.papierkorb().eintraege().is_empty());
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    let html: String = w.ansicht("zeiger001", &Default::default()).unwrap().absaetze.iter().map(|x| x.html.clone()).collect();
    assert!(!html.contains("fehlt"), "{html}");
}

#[test]
fn artikel_leeren_nimmt_nur_den_haupttext() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let a = b.artikel_ordner();
    let text = "<!--^ht0001-->\nErster Absatz mit [Kurt](artikel:kurt00001).\n\n<!--^ht0002-->\n## Herkunft\n\n<!--^ht0003-->\nGeheimer Satz.\n\n<!--^bt0001-->\n## Ein Beitrag\n\n<!--^bt0002-->\nText im Beitrag.\n\n<!--^ht0004-->\n## Später\n\n<!--^ht0005-->\nNach dem Beitrag.";
    let weiteres = "bild: figuren/l.png\nschlagworte:\n- eis\nfelder:\n  status: lebendig\nbeziehungen:\n- art: ehe\n  ziel: kurt00001\nabsaetze:\n  ht0003:\n    sicht: spielleiter\n  bt0001:\n    beitrag: true\n";
    schreibe(&a, "Lebewesen/NPC/Lea.md", &artikel("lea000001", "Lea", "lebewesen", "NPC", weiteres, text));
    let datei = a.join("Lebewesen/NPC/Lea.md");
    let vorher = crate::artikel::Artikel::lies_datei(&datei).unwrap();
    let aufbau = b.aufbau().unwrap();
    let medien = b.medien_ordner();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());

    let id = w.leere_text("lea000001").unwrap().expect("es gab Haupttext");
    let nachher = crate::artikel::Artikel::lies_datei(&datei).unwrap();
    let ids = |x: &crate::artikel::Artikel| x.absaetze.iter().map(|a| a.id.as_ref().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(ids(&nachher), ["bt0001", "bt0002"], "nur der Beitrag bleibt");
    assert_eq!(nachher.absaetze, vorher.absaetze[3..5], "der Beitrag Zeichen für Zeichen");
    let mut kopf = nachher.kopf.clone();
    kopf.geaendert = vorher.kopf.geaendert;
    assert!(kopf.inhalt_geaendert.is_some(), "Leeren ist eine Änderung am Inhalt");
    kopf.inhalt_geaendert = vorher.kopf.inhalt_geaendert;
    let mut erwartet = vorher.kopf.clone();
    erwartet.absaetze.retain(|k, _| k.to_string() == "bt0001");
    assert_eq!(kopf, erwartet, "Titel, Kennung, Bild, Felder, Beziehungen bleiben");
    let eintrag = b.papierkorb().eintraege().into_iter().find(|e| e.id == id).unwrap();
    assert_eq!(eintrag.name, "Früherer Text von Lea");
    assert_eq!(eintrag.artikel.as_deref(), Some("lea000001"));
    // Noch einmal leeren ändert nichts mehr.
    let stand = fs::read(&datei).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb()).leere_text("lea000001").unwrap(), None);
    assert_eq!(fs::read(&datei).unwrap(), stand);

    // Zurückholen, mit frischem Papierkorb: alles wie vorher, samt Absatz-Kennungen.
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    assert_eq!(w.setze_text_zurueck(&id).unwrap(), "lea000001");
    let zurueck = crate::artikel::Artikel::lies_datei(&datei).unwrap();
    assert_eq!(zurueck.absaetze, vorher.absaetze);
    assert_eq!(zurueck.kopf.absaetze, vorher.kopf.absaetze);
    assert!(b.papierkorb().eintraege().is_empty(), "der Eintrag ist verbraucht, leerer Text wandert nicht in den Korb");
}

#[test]
fn text_zurueckholen_legt_neuen_text_in_den_papierkorb() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let aufbau = b.aufbau().unwrap();
    let medien = b.medien_ordner();
    let datei = b.artikel_ordner().join("Lebewesen/NPC/Kurt.md");
    let id = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb()).leere_text("kurt00001").unwrap().unwrap();
    let mut k = crate::artikel::Artikel::lies_datei(&datei).unwrap();
    k.absaetze.push(crate::artikel::Absatz::neu("Neu eingefügt."));
    k.speichere_datei(&datei).unwrap();
    v.aktualisiere().unwrap();
    Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb()).setze_text_zurueck(&id).unwrap();
    let k = crate::artikel::Artikel::lies_datei(&datei).unwrap();
    assert_eq!(k.absaetze.iter().map(|a| a.text.as_str()).collect::<Vec<_>>(), ["Kurt."]);
    let liste = b.papierkorb().eintraege();
    assert_eq!(liste.len(), 1);
    assert_eq!(liste[0].name, "Früherer Text von Kurt");
}

#[test]
fn geloeschte_person_im_stammbaum_blass_und_danach_platzhalter() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let a = b.artikel_ordner();
    schreibe(&a, "Lebewesen/NPC/Kurt.md", &artikel("kurt00001", "Kurt", "lebewesen", "NPC", "rahmen: ritter-silber\nbeziehungen:\n- art: ehe\n  ziel: zora00001\n", "Kurt."));
    let personen = ["berta0001", "kurt00001", "zora00001"].iter().enumerate().map(|(i, p)| format!("  - id: {p}\n    x: {}\n    \"y\": 0\n", i * 200)).collect::<String>();
    schreibe(&a, "Welt/Orte/Baum.md", &artikel("baum00001", "Baum", "welt", "Orte", &format!("stammbaum:\n  rahmen: schlicht\n  personen:\n{personen}"), ""));
    let aufbau = b.aufbau().unwrap();
    let medien = b.medien_ordner();
    v.aktualisiere().unwrap();
    let paare = |baum: &super::stammbaum::Baumansicht| {
        let mut p: Vec<(String, String)> = baum.linien.iter().map(|l| if l.von < l.nach { (l.von.clone(), l.nach.clone()) } else { (l.nach.clone(), l.von.clone()) }).collect();
        p.sort();
        p
    };
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    let vorher = w.stammbaum("baum00001").unwrap();
    let eintrag = w.wirf_artikel_weg("kurt00001").unwrap();

    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    let blass = w.stammbaum("baum00001").unwrap();
    let kurt = blass.personen.iter().find(|p| p.id == "kurt00001").expect("Kurt bleibt im Baum");
    assert!(kurt.im_papierkorb && !kurt.platzhalter && kurt.artikel.is_none());
    assert_eq!((kurt.titel.as_str(), kurt.rahmen.as_str()), ("Kurt", "ritter-silber"));
    assert_eq!(paare(&blass), paare(&vorher), "dieselben Linien");

    // Endgültig gelöscht: Platzhalter mit Namen, Rahmen und denselben Linien.
    let alt = crate::artikel::Artikel::lies_datei(&b.papierkorb().inhalt_von(&eintrag).unwrap()).unwrap();
    b.papierkorb().loesche_endgueltig(&eintrag).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    assert_eq!(w.mache_zu_platzhalter(&alt).unwrap(), 1);
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    let danach = w.stammbaum("baum00001").unwrap();
    let p = danach.personen.iter().find(|p| p.titel == "Kurt").expect("Kurt als Platzhalter");
    assert!(p.platzhalter && super::stammbaum::ist_platzhalter(&p.id));
    assert_eq!((p.rahmen.as_str(), p.x, p.y), ("ritter-silber", 200.0, 0.0), "Rahmen und Ort bleiben");
    let ersetzt = |x: Vec<(String, String)>| {
        let mut x: Vec<(String, String)> = x.into_iter().map(|(a, b)| (a.replace("kurt00001", &p.id), b.replace("kurt00001", &p.id))).map(|(a, b)| if a < b { (a, b) } else { (b, a) }).collect();
        x.sort();
        x
    };
    assert_eq!(paare(&danach), ersetzt(paare(&vorher)), "dieselben Linien, jetzt zum Platzhalter");
}

/// Wer eine Person nicht sehen durfte, sieht auch ihren Platzhalter nicht.
#[test]
fn platzhalter_behaelt_die_sichtbarkeit_des_artikels() {
    use crate::sicht::{Betrachter, Sicht};
    let konto = |k: &str| Kennung::parse(k).unwrap();
    let nur = |k: &str| Sicht::Auswahl { spieler: vec![konto(k)], gruppen: vec![] };
    // Sicht des Artikels, Sicht der Person im Baum, danach im Baum, sieht Anna sie?
    let faelle = [
        (Sicht::Alle, None, None, true),
        (Sicht::Alle, Some(nur("bertbert")), Some(nur("bertbert")), false),
        (Sicht::Spielleiter, None, Some(Sicht::Spielleiter), false),
        (nur("annaanna"), None, Some(nur("annaanna")), true),
        (nur("annaanna"), Some(Sicht::Alle), Some(nur("annaanna")), true),
        (nur("annaanna"), Some(nur("bertbert")), Some(Sicht::Spielleiter), false),
    ];
    for (artikelsicht, im_baum, erwartet, anna_sieht) in faelle {
        let (_ort, b, mut v) = bereich_mit_welt();
        let personen = "  - id: berta0001\n    x: 0\n    \"y\": 0\n  - id: kurt00001\n    x: 200\n    \"y\": 0\n";
        schreibe(&b.artikel_ordner(), "Welt/Orte/Baum.md", &artikel("baum00001", "Baum", "welt", "Orte", &format!("stammbaum:\n  rahmen: schlicht\n  personen:\n{personen}"), ""));
        let aufbau = b.aufbau().unwrap();
        let medien = b.medien_ordner();
        v.aktualisiere().unwrap();
        let mut kurt = v.lies(&konto("kurt00001")).unwrap();
        kurt.kopf.sicht = artikelsicht.clone();
        fs::remove_file(v.datei(&kurt.kopf.id).unwrap()).unwrap();
        let w = Wiki::neu(&v, &aufbau, &medien);
        w.aendere_artikel("baum00001", |a| {
            a.kopf.stammbaum.as_mut().unwrap().personen[1].sicht = im_baum.clone();
            true
        })
        .unwrap();
        v.aktualisiere().unwrap();
        assert_eq!(Wiki::neu(&v, &aufbau, &medien).mache_zu_platzhalter(&kurt).unwrap(), 1);
        v.aktualisiere().unwrap();

        let baum = v.lies(&konto("baum00001")).unwrap().kopf.stammbaum.unwrap();
        assert_eq!(baum.personen[1].sicht, erwartet, "{artikelsicht:?} und {im_baum:?}");
        let sicht = v.fuer(&Betrachter::Spieler { konto: konto("annaanna"), gruppen: vec![] });
        let bei_anna = Wiki::neu(&sicht, &aufbau, &medien).stammbaum("baum00001").unwrap();
        assert_eq!(bei_anna.personen.iter().any(|p| p.titel == "Kurt"), anna_sieht, "{artikelsicht:?} und {im_baum:?}");
        assert_eq!(!bei_anna.linien.is_empty(), anna_sieht, "die Linie geht mit der Person");
    }
}

/// Lässt sich die alte Datei nicht entfernen, bleibt es bei einem Artikel.
#[cfg(windows)]
#[test]
fn umbenennen_mit_gesperrter_datei_hinterlaesst_kein_doppel() {
    use std::os::windows::fs::OpenOptionsExt;
    let (ort, v, aufbau) = welt();
    let datei = v.datei(&Kennung::parse("kurt00001").unwrap()).unwrap().to_path_buf();
    let vorher = fs::read(&datei).unwrap();
    let ordner = datei.parent().unwrap().to_path_buf();
    let zahl = || fs::read_dir(&ordner).unwrap().count();
    let anzahl = zahl();
    let mut kurt = crate::artikel::Artikel::lies_datei(&datei).unwrap();
    kurt.kopf.titel = "Konrad".into();
    // Andere dürfen lesen, aber nicht löschen.
    let griff = fs::OpenOptions::new().read(true).share_mode(1).open(&datei).unwrap();
    assert!(super::schreiben::speichere_am_platz(ort.path(), &aufbau, &mut kurt, &datei, true).is_err());
    drop(griff);
    assert_eq!((zahl(), fs::read(&datei).unwrap()), (anzahl, vorher), "alles wie vorher");
    let neu = super::schreiben::speichere_am_platz(ort.path(), &aufbau, &mut kurt, &datei, true).unwrap();
    assert!(neu.ends_with("Konrad.md") && !datei.exists());
    assert_eq!(zahl(), anzahl);
}

// ---------- Kalender ----------

/// Drei erfundene Kalender mit dem Aufbau der Weltkalender: einer zählt
/// rückwärts, einer in Epochen, einer mit fünf Monaten ab dem 5. Tag des
/// 8. Monats; dazu ein Zwerg und eine tote Zwergin.
fn kalenderwelt() -> (tempfile::TempDir, Verzeichnis, Aufbau) {
    let (ort, mut v, aufbau) = welt();
    let a = ort.path();
    let monate = [41, 38, 40, 41, 40, 41, 40, 41, 40, 41].iter().enumerate().map(|(i, t)| format!("  - {{ name: G{}, tage: {t} }}\n", i + 1)).collect::<String>();
    schreibe(
        a,
        "Welt-Zeit/Kalender/Grund.md",
        &artikel(
            "grund0001",
            "Grundkalender",
            "welt-zeit",
            "Kalender",
            &format!(
                "kalender:\n  monate:\n{monate}  wochentage: [W1, W2, W3, W4, W5, W6, W7]\n  erster_wochentag: 5\n  jahreszeiten:\n  - {{ name: Frühling, monat: 1, tag: 1 }}\n  - {{ name: Sommer, monat: 3, tag: 1 }}\n  jahresnamen: {{ 1: Siegesjahr }}\n  rhythmen:\n  - {{ name: Tiere, jahre: [Jahr des Bären, Jahr des Drachen, Jahr der Eule], ab: 1, unter_namen: true }}\n  - {{ name: Farben, jahre: [Rotes Jahr, Blaues Jahr] }}\n  monde:\n  - {{ name: Schnell, zyklus: 22, farbe: black, bild: monde/schnell.png }}\n  - {{ name: Mittel, zyklus: 75 }}\n  - {{ name: Geheim, zyklus: 403, nur_spielleitung: true }}\n  - {{ name: Lang, zyklus: 4022 }}\n  feste:\n  - {{ name: Neujahr, monat: 1, tag: 1 }}\n  bild_jahr: kalender/jahr.png\n"
            ),
            "",
        ),
    );
    schreibe(
        a,
        "Welt-Zeit/Kalender/Epochen.md",
        &artikel(
            "epoch0001",
            "Epochenkalender",
            "welt-zeit",
            "Kalender",
            &format!("kalender:\n  monate:\n{}  zaehlung: vorwaerts\n  beginnt: {{ kalender: grund0001, datum: -5173-01-01 }}\n  epochen: {{ jahre: 3000, ohne_angabe: 3 }}\n", monate.replace("G", "E")),
            "",
        ),
    );
    schreibe(
        a,
        "Welt-Zeit/Kalender/Fuenf.md",
        &artikel(
            "fuenf0001",
            "Fünferkalender",
            "welt-zeit",
            "Kalender",
            "kalender:\n  monate:\n  - { name: Paarung, tage: 118 }\n  - { name: Blüte, tage: 79 }\n  - { name: Sommer, tage: 121 }\n  - { name: Regen, tage: 82 }\n  - { name: Fest, tage: 3 }\n  zaehlung: vorwaerts\n  erster_tag: 0-05-01\n  beginnt: { kalender: grund0001, datum: 935-08-05 }\n  jahr: F-{}\n  feste:\n  - { name: Festzeit, monat: 5, tag: 1, tage: 3 }\n  - { name: Mondnacht, monat: 4, tag: 47 }\n  - { name: Zehnerfest, monat: 1, tag: 2, alle_jahre: 10, ab: 3 }\n  - { name: Geheimfest, monat: 1, tag: 2, nur_spielleitung: true }\n",
            "",
        ),
    );
    schreibe(a, "Lebewesen/NPC/Zwerg.md", &artikel("zwerg0001", "Zwerg", "lebewesen", "NPC", "zeit:\n  von: 788-06-03\n  kalender: grund0001\n", ""));
    schreibe(a, "Lebewesen/NPC/Zwergin.md", &artikel("zwergin01", "Zwergin", "lebewesen", "NPC", "zeit:\n  von: 1190\n  bis: 1250-02-01\n  kalender: grund0001\n", ""));
    schreibe(a, "Lebewesen/NPC/Alter Zwerg.md", &artikel("altzwerg1", "Alter Zwerg", "lebewesen", "NPC", "zeit:\n  von: 1100\n  kalender: grund0001\nfelder:\n  status: tot\n", ""));
    schreibe(a, "Welt/Orte/Ruine.md", &artikel("ruine0001", "Ruine", "welt", "Orte", "zeit:\n  von: 411-07-04\n  kalender: epoch0001\n", ""));
    schreibe(a, "Lebewesen/NPC/Mondkind.md", &artikel("mondkind1", "Mondkind", "lebewesen", "NPC", "zeit:\n  von: 1-01-01\n  kalender: grund0001\n", ""));
    schreibe(a, "Ereignisse/Jahrhundertflut.md", &artikel("flut00001", "Jahrhundertflut", "ereignisse", "", "zeit:\n  von: 788\n  kalender: grund0001\n", ""));
    schreibe(a, "Ereignisse/Stiller Pakt.md", &artikel("pakt00001", "Stiller Pakt", "ereignisse", "", "zeit:\n  von: 788\n  kalender: grund0001\n", "").replace("sicht: alle", "sicht: spielleiter"));
    schreibe(a, "Ereignisse/Zwergenfest.md", &artikel("zwfest001", "Zwergenfest", "ereignisse", "", "zeit:\n  von: 788-06\n  kalender: grund0001\n", ""));
    schreibe(a, "Ereignisse/Verschwoerung.md", &artikel("geheim001", "Verschwörung", "ereignisse", "", "zeit:\n  von: 788-06-05\n  kalender: grund0001\n", "").replace("sicht: alle", "sicht: spielleiter"));
    v.aktualisiere().unwrap();
    (ort, v, aufbau)
}

pub(crate) fn kalendereinst() -> Wikieinstellungen {
    Wikieinstellungen { standardkalender: Some("grund0001".into()), gegenwart: Some(Weltdatum::tag(1252, 3, 22)), ..Default::default() }
}

fn alle_dateien(ordner: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut aus = std::collections::BTreeMap::new();
    let mut stapel = vec![ordner.to_path_buf()];
    while let Some(o) = stapel.pop() {
        for e in fs::read_dir(&o).unwrap().flatten() {
            if e.path().is_dir() {
                stapel.push(e.path());
            } else {
                aus.insert(e.path(), fs::read(e.path()).unwrap());
            }
        }
    }
    aus
}

#[test]
fn daten_in_allen_kalendern_mit_rhythmus_und_alter() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let einst = kalendereinst();
    let a = w.ansicht("zwerg0001", &einst).unwrap();
    let z = &a.zeit[0];
    assert_eq!((z.art.as_str(), z.text.as_str(), z.kalender.as_deref()), ("Geboren", "3. G6 788 n.d.g.K", None));
    assert_eq!(z.rhythmus.as_deref(), Some("im Jahr des Drachen"));
    let texte: Vec<_> = z.umrechnung.iter().map(|u| (u.kalender.as_str(), u.text.as_str())).collect();
    assert!(texte.contains(&("Grundkalender", "3. G6 788 n.d.g.K")));
    assert!(texte.contains(&("Epochenkalender", "3. E6 2961 2E")), "{texte:?}");
    assert!(texte.contains(&("Fünferkalender", "vor dem Beginn von Fünferkalender")));
    assert_eq!(z.umrechnung[0].kalender, "Grundkalender", "der eigene zuerst");
    assert_eq!(z.umrechnung[0].rhythmen, ["Tiere: Jahr des Drachen", "Farben: Blaues Jahr"]);
    assert!(z.umrechnung[0].wochentag.is_some());
    assert_eq!(a.alter, Some(kalender::Alter { jahre: 463, beim_tod: false, ungefaehr: false, im_jahr: None }));

    // Angezeigt in einem anderen Kalender.
    let anders = Wikieinstellungen { anzeigekalender: Some("epoch0001".into()), ..kalendereinst() };
    let z = &w.ansicht("zwerg0001", &anders).unwrap().zeit[0];
    assert_eq!((z.text.as_str(), z.kalender.as_deref()), ("3. E6 2961 2E", Some("Epochenkalender")));

    // Die Gegenwart in allen drei Kalendern.
    let heute = w.kalender_von(None, Some(&einst)).unwrap().spanne(&Weltdatum::tag(1252, 3, 22)).unwrap();
    let werk = w.kalenderwerk();
    let kal = |k: &str| werk.finde(&Kennung::parse(k).unwrap()).unwrap();
    assert_eq!(kal("epoch0001").umrechnung(heute, 2).text, "22. E3 425 3E");
    assert_eq!(kal("fuenf0001").umrechnung(heute, 2).text, "22. Sommer F-317");

    // Ein altes Datum ohne Epoche liegt in der eingestellten Epoche.
    let ruine = w.ansicht("ruine0001", &einst).unwrap();
    assert_eq!(ruine.zeit[0].text, "4. E7 411 3E");
    assert_eq!(w.kurz(v.finde_str("ruine0001").unwrap()).beginn.as_deref(), Some("411 3E"));
}

#[test]
fn alter_beim_tod_und_tote_charaktere() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let einst = kalendereinst();
    assert_eq!(w.ansicht("zwergin01", &einst).unwrap().alter, Some(kalender::Alter { jahre: 60, beim_tod: true, ungefaehr: true, im_jahr: None }));
    assert_eq!(w.ansicht("altzwerg1", &einst).unwrap().alter, None, "tot ohne Todesdatum: kein Alter");
    let tot = |k: &str| w.kurz(v.finde_str(k).unwrap()).tot;
    assert!(tot("zwergin01"), "mit Todesdatum");
    assert!(tot("altzwerg1"), "mit Status tot");
    assert!(!tot("zwerg0001"));
    assert!(!tot("ruine0001"), "nur Lebewesen sterben");
    // Ohne Gegenwart in den Einstellungen und ohne Kanka-Datum gibt es kein Alter.
    let ohne = Wikieinstellungen { gegenwart: None, ..kalendereinst() };
    assert_eq!(w.ansicht("zwerg0001", &ohne).unwrap().alter, None);
}

#[test]
fn falsche_daten_werden_beim_speichern_abgelehnt() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let medien = ort.path().join("medien");
    let versuch = |v: &Verzeichnis, von: &str, kalender: &str| {
        let w = Wiki::neu(v, &aufbau, &medien);
        let mut e = w.entwurf("zwerg0001").unwrap();
        e.von = Some(von.into());
        e.kalender = Some(kalender.into());
        w.speichere(&e, true).map(|_| ())
    };
    let fehler = |r: Ergebnis<()>| match r {
        Err(Fehler::Kalender(t)) => t,
        anders => panic!("{anders:?}"),
    };
    assert!(fehler(versuch(&v, "0", "grund0001")).contains("Jahr 0"));
    assert!(fehler(versuch(&v, "42.1.1200", "grund0001")).contains("nur 41 Tage"));
    assert!(fehler(versuch(&v, "1.4.0", "fuenf0001")).contains("beginnt erst"));
    assert!(fehler(versuch(&v, "1.1.3001", "epoch0001")).contains("zwischen 1 und 3000"));
    versuch(&v, "41.1.1200", "grund0001").unwrap();
    versuch(&v, "3.5.0", "fuenf0001").unwrap();
    versuch(&v, "1.1.1 2E", "epoch0001").unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(w.entwurf("zwerg0001").unwrap().von.as_deref(), Some("1.1.1 2E"));
    assert_eq!(w.ansicht("zwerg0001", &kalendereinst()).unwrap().zeit[0].text, "1. E1 1 2E");
}

#[test]
fn kalender_bearbeiten_aendert_keine_daten() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let b = w.kalenderbearbeitung("grund0001").unwrap();
    assert_eq!((b.name.as_str(), b.regeln.monate.len(), b.nutzer), ("Grundkalender", 10, 8));
    assert_eq!(b.andere.len(), 3, "die beiden übrigen und der Kanka-Kalender");

    let vorher = alle_dateien(ort.path());
    let mut regeln = b.regeln.clone();
    regeln.monate[5].tage = 2;
    let s = w.speichere_kalender("grund0001", "Grundkalender", &regeln, false).unwrap();
    assert!(!s.gespeichert);
    assert_eq!(s.betroffen.iter().map(|b| b.titel.as_str()).collect::<Vec<_>>(), ["Verschwörung", "Zwerg"]);
    assert_eq!(alle_dateien(ort.path()), vorher, "ohne Bestätigung ändert sich nichts");

    assert!(matches!(w.speichere_kalender("grund0001", "Grund", &crate::kalender::Kalenderregeln::default(), true), Err(Fehler::Kalender(_))));
    let s = w.speichere_kalender("grund0001", "Neuer Grund", &regeln, true).unwrap();
    assert!(s.gespeichert);
    let nachher = alle_dateien(ort.path());
    let geaendert: Vec<_> = vorher.keys().filter(|k| nachher.get(*k) != vorher.get(*k)).collect();
    assert_eq!(geaendert.len(), 1, "nur der Kalender selbst: {geaendert:?}");
    assert!(geaendert[0].ends_with("Grund.md"), "die alte Datei ist umbenannt");
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(w.kalenderbearbeitung("grund0001").unwrap().regeln, regeln);
    assert_eq!(w.kalenderbearbeitung("grund0001").unwrap().name, "Neuer Grund");
    assert!(w.ansicht("zwerg0001", &einst).is_ok(), "der Zwerg zeigt sich weiter, sein Datum ist unverändert");

    let neu = w.neuer_kalender("Mondkalender", &einst).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let e = v.finde(&neu).unwrap();
    assert!(e.ist_kalender);
    assert_eq!((e.typ.as_str(), e.unter.as_deref()), ("welt-zeit", Some("Kalender")));
    assert_eq!(w.kalenderbearbeitung(neu.als_str()).unwrap().regeln.monate.len(), 10, "beginnt mit den Monaten des Standardkalenders");
    assert!(w.uebersicht(&einst).kalender.iter().any(|k| k.titel == "Mondkalender"), "auch ohne Nutzer in der Liste");
}

#[test]
fn zufallsdatum_haelt_sich_an_den_kalender() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    for _ in 0..50 {
        let d = w.zufallsdatum("fuenf0001", Weltdatum::jahr(0), None, None).unwrap();
        assert_eq!((d.jahr, d.monat), (0, Some(5)), "im Jahr 0 gibt es nur die Festtage");
        let d = w.zufallsdatum("epoch0001", Weltdatum::jahr(5).in_epoche(Some(1)), None, None).unwrap();
        assert_eq!((d.jahr, d.epoche), (5, Some(1)));
    }
    assert!(w.zufallsdatum("grund0001", Weltdatum::jahr(0), None, None).is_err());
}


// ---------- Monde und Kalenderansicht ----------

#[test]
fn jeder_mond_ist_nach_genau_einem_zyklus_wieder_voll() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let werk = w.kalenderwerk();
    assert_eq!(werk.vollmonde(0, true).len(), 4, "am 1. Tag des Jahres 1 sind alle Monde voll");
    assert!(werk.vollmonde(0, false).iter().all(|m| m.name != "Geheim"), "Spieler sehen den geheimen Mond nicht");
    // 3.000 Jahre in beide Richtungen, Tag für Tag.
    let grenze = 3000 * 403;
    let mut zuletzt: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    let mut zahl: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    for t in -grenze..=grenze {
        for m in werk.vollmonde(t, true) {
            if let Some(vorher) = zuletzt.insert(m.name.clone(), t) {
                assert_eq!(t - vorher, i64::from(m.zyklus), "{} am Tag {t}", m.name);
            }
            *zahl.entry(m.name.clone()).or_default() += 1;
        }
    }
    assert_eq!(zahl["Schnell"], (2 * (grenze / 22) + 1) as u64);
    assert_eq!(zahl.len(), 4);
}

#[test]
fn alle_kalender_zeigen_denselben_vollmond_am_selben_tag() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let einst = kalendereinst();
    let tage = |kennung: &str, ab: i64| {
        let b = w.kalenderblatt(kennung, Some(ab), 3, false, true, &einst).unwrap();
        let monde = b.monde.clone();
        b.jahre.iter().flat_map(|j| j.monate.iter()).flat_map(|m| m.vollmonde.iter().map(|v| (m.start + i64::from(v.tag) - 1, monde[v.mond].name.clone())).collect::<Vec<_>>()).collect::<std::collections::BTreeSet<_>>()
    };
    let grund = tage("grund0001", 1251);
    let epoche = tage("epoch0001", 6424); // 1251 im Grundkalender ist 424 3E.
    let fuenf = tage("fuenf0001", 316);
    let fenster = |a: &std::collections::BTreeSet<(i64, String)>, b: &std::collections::BTreeSet<(i64, String)>| {
        let von = a.iter().next().unwrap().0.max(b.iter().next().unwrap().0);
        let bis = a.iter().last().unwrap().0.min(b.iter().last().unwrap().0);
        let teil = |x: &std::collections::BTreeSet<(i64, String)>| x.iter().filter(|(t, _)| (von..=bis).contains(t)).cloned().collect::<Vec<_>>();
        (teil(a), teil(b))
    };
    let (a, b) = fenster(&grund, &epoche);
    assert!(a.len() > 50);
    assert_eq!(a, b);
    let (a, b) = fenster(&grund, &fuenf);
    assert!(a.len() > 50);
    assert_eq!(a, b);
}

#[test]
fn kalenderblatt_mit_festen_und_terminen() {
    let (ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let einst = kalendereinst();
    let vorher = alle_dateien(ort.path());

    let b = w.kalenderblatt("grund0001", Some(788), 1, true, true, &einst).unwrap();
    assert_eq!((b.jahre.len(), b.jahre[0].text.as_str(), b.jahre[0].monate.len()), (1, "788 n.d.g.K", 10));
    assert_eq!(b.jahre[0].rhythmen, ["Tiere: Jahr des Drachen", "Farben: Blaues Jahr"]);
    let m6 = &b.jahre[0].monate[5];
    let termine: Vec<_> = m6.termine.iter().map(|t| (t.tag, t.titel.as_str(), t.art.as_str())).collect();
    assert_eq!(termine, [(None, "Zwergenfest", "Beginn"), (Some(3), "Zwerg", "Geboren"), (Some(5), "Verschwörung", "Beginn")]);
    let alle: usize = b.jahre[0].monate.iter().map(|m| m.termine.iter().filter(|t| t.titel == "Zwerg").count()).sum();
    assert_eq!(alle, 1, "jede Geburt genau einmal");
    assert_eq!(b.jahre[0].monate[0].feste[0].name, "Neujahr");
    assert_eq!(b.jahre[0].monate[0].wochentag, (5 + 787 * 403) % 7);

    // Spieler: ohne geheimen Artikel, Mond und Fest.
    let s = w.kalenderblatt("grund0001", Some(788), 1, true, false, &einst).unwrap();
    assert!(s.jahre[0].monate[5].termine.iter().all(|t| t.titel != "Verschwörung"));
    assert!(s.monde.iter().all(|m| m.name != "Geheim"));
    let ohne = w.kalenderblatt("grund0001", Some(788), 1, false, true, &einst).unwrap();
    assert!(ohne.jahre[0].monate.iter().all(|m| m.termine.is_empty()), "Ereignisse lassen sich abschalten");

    // Die Feste anderer Kalender stehen mit ihrem Kalender da.
    let f = w.kalenderblatt("fuenf0001", Some(0), 2, false, true, &einst).unwrap();
    assert_eq!(f.jahre[0].text, "F-0");
    assert_eq!(f.jahre[0].monate.iter().map(|m| m.nummer).collect::<Vec<_>>(), [5], "im Jahr 0 nur die Festtage");
    assert_eq!(f.jahre[0].monate[0].feste.iter().map(|x| (x.tag, x.name.as_str())).collect::<Vec<_>>(), [(1, "Festzeit"), (2, "Festzeit"), (3, "Festzeit")]);
    let mondnacht = f.jahre[1].monate[3].feste.iter().find(|x| x.name == "Mondnacht").unwrap();
    assert_eq!(mondnacht.tag, 47);
    // Ein Fest alle zehn Jahre steht nur in seinen Jahren, auch im anderen Kalender (0.5.3).
    let mit = |kalender: &str, von: i64| {
        let b = w.kalenderblatt(kalender, Some(von as _), 25, false, true, &einst).unwrap();
        b.jahre.iter().filter(|j| j.monate.iter().any(|m| m.feste.iter().any(|x| x.name.starts_with("Zehnerfest")))).map(|j| j.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(mit("fuenf0001", 1), ["F-3", "F-13"]);
    assert_eq!(mit("grund0001", 930).len(), 2, "dieselben Tage im Grundkalender: {:?}", mit("grund0001", 930));
    let im_grund = w.kalenderblatt("grund0001", Some(936), 1, false, true, &einst).unwrap();
    assert!(im_grund.jahre[0].monate[6].feste.iter().any(|x| x.tag == 6 && x.name == "Mondnacht (Fünferkalender)"), "47. Regen ist der 6. Tag des 7. Monats");
    assert!(!w.kalenderblatt("fuenf0001", Some(1), 1, false, false, &einst).unwrap().jahre[0].monate[0].feste.iter().any(|x| x.name == "Geheimfest"));

    // Vor dem ersten Jahr gibt es nichts; rückwärts geht es zehn Jahre zurück, ohne Jahr 0.
    assert_eq!(w.kalenderblatt("fuenf0001", Some(0), -10, false, true, &einst).unwrap().jahre.len(), 0);
    let zurueck = w.kalenderblatt("grund0001", Some(3), -5, false, true, &einst).unwrap();
    assert_eq!(zurueck.jahre.iter().map(|j| j.jahr).collect::<Vec<_>>(), [-3, -2, -1, 1, 2]);
    let heute = w.kalenderblatt("grund0001", None, 1, false, true, &einst).unwrap();
    assert_eq!((heute.jahr_heute, heute.jahre[0].jahr), (Some(1252), 1252));
    assert_eq!(alle_dateien(ort.path()), vorher, "die Ansicht ändert keine Datei");
}

#[test]
fn vollmond_an_geburt_und_daten_mit_monatsnamen() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let medien = ort.path().join("medien");
    let w = Wiki::neu(&v, &aufbau, &medien);
    let a = w.ansicht("mondkind1", &kalendereinst()).unwrap();
    let monde: Vec<_> = a.zeit[0].vollmonde.iter().map(|m| (m.name.as_str(), m.nur_spielleitung)).collect();
    assert_eq!(monde, [("Schnell", false), ("Mittel", false), ("Geheim", true), ("Lang", false)]);
    assert!(w.ansicht("zwerg0001", &kalendereinst()).unwrap().zeit[0].vollmonde.iter().all(|m| m.name != "Lang"));

    let lies = |kal: &str, t: &str| w.kalenderwerk().finde(&Kennung::parse(kal).unwrap()).unwrap().lies(t);
    assert_eq!(lies("grund0001", "3. G6 788"), Ok(Weltdatum::tag(788, 6, 3)));
    assert_eq!(lies("grund0001", "3. g6 788 n.d.g.K"), Ok(Weltdatum::tag(788, 6, 3)));
    assert_eq!(lies("grund0001", "G6 200 v.d.g.K"), Ok(Weltdatum::monat(-200, 6)));
    assert_eq!(lies("grund0001", "22.3.1252"), Ok(Weltdatum::tag(1252, 3, 22)));
    assert_eq!(lies("epoch0001", "22. E3 425 3E"), Ok(Weltdatum::tag(425, 3, 22).in_epoche(Some(3))));
    assert_eq!(lies("fuenf0001", "1. Paarung F-317"), Ok(Weltdatum::tag(317, 1, 1)));
    assert_eq!(lies("fuenf0001", "2. Fest 0"), Ok(Weltdatum::tag(0, 5, 2)));
    assert!(lies("grund0001", "42. G1 1200").unwrap_err().contains("nur 41 Tage"));
    assert!(lies("grund0001", "3. Gx 788").is_err());
    assert!(lies("grund0001", "3. G6").is_err());
    assert_eq!(w.kalenderdatum("epoch0001", "22. E3 425 3E").unwrap(), (6425, 3, 22));

    let mut e = w.entwurf("zwerg0001").unwrap();
    e.von = Some("4. G6 788 n.d.g.K".into());
    w.speichere(&e, true).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.finde_str("zwerg0001").unwrap().beginn, Some(Weltdatum::tag(788, 6, 4)));
}

#[test]
fn daten_ohne_tag_stehen_genau_einmal_unter_ihrem_jahr() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let einst = kalendereinst();
    let b = w.kalenderblatt("grund0001", Some(787), 3, true, true, &einst).unwrap();
    fn titel(j: &super::kalender::Blattjahr) -> Vec<(&str, Option<u16>)> {
        j.termine.iter().map(|t| (t.titel.as_str(), t.tag)).collect()
    }
    assert_eq!(titel(&b.jahre[0]), []);
    assert_eq!(titel(&b.jahre[1]), [("Jahrhundertflut", None), ("Stiller Pakt", None)]);
    assert_eq!(titel(&b.jahre[2]), []);
    assert!(b.jahre[1].monate.iter().all(|m| m.termine.iter().all(|t| t.titel != "Jahrhundertflut")));
    let s = w.kalenderblatt("grund0001", Some(788), 1, true, false, &einst).unwrap();
    assert_eq!(titel(&s.jahre[0]), [("Jahrhundertflut", None)], "Spieler sehen nichts Geheimes");
    // Der Fünferkalender beginnt erst 935: dort erscheint 788 nirgends.
    let alle: usize = (1..=10)
        .map(|i| w.kalenderblatt("fuenf0001", Some(i * 20 - 19), 20, true, true, &einst).unwrap())
        .flat_map(|b| b.jahre)
        .map(|j| j.termine.iter().filter(|t| t.titel == "Jahrhundertflut").count() + j.monate.iter().map(|m| m.termine.iter().filter(|t| t.titel == "Jahrhundertflut").count()).sum::<usize>())
        .sum();
    assert_eq!(alle, 0, "788 liegt vor dem Beginn des Fünferkalenders");
}

#[test]
fn bilder_fuer_seiten_und_monde() {
    let (_ort, v, aufbau) = kalenderwelt();
    let medien = Path::new("M");
    let w = Wiki::neu(&v, &aufbau, medien);
    let einst = kalendereinst();
    let g = w.kalenderblatt("grund0001", Some(788), 1, false, true, &einst).unwrap();
    assert_eq!(g.bild_jahr.as_deref(), Some(medien.join("kalender/jahr.png").to_string_lossy().as_ref()));
    assert_eq!(g.bild_monat, None);
    let e = w.kalenderblatt("epoch0001", Some(6425), 1, false, true, &einst).unwrap();
    assert_eq!(e.bild_jahr, g.bild_jahr, "ohne eigenes Bild das des Standardkalenders");
    assert_eq!(g.monde[0].bild.as_deref(), Some(medien.join("monde/schnell.png").to_string_lossy().as_ref()));
    assert_eq!(g.monde[1].bild, None);
}

// ---------- Fehlerblock A1 ----------

/// P-65: Zu jedem Bild ist bekannt, wo es benutzt wird; unbenutzte stehen getrennt.
#[test]
fn bildverwendungen_finden_jede_stelle() {
    let (ort, mut v, aufbau) = welt();
    let a = ort.path();
    let medien = a.join("medien");
    for (bild, inhalt) in [("karten/nord.png", "n"), ("figuren/berta.png", "b"), ("bilder/im text.webp", "t"), ("bilder/unbenutzt.jpg", "123456")] {
        schreibe(&medien, bild, inhalt);
    }
    schreibe(a, "Welt/Orte/Eishafen.md", &artikel("eishafen1", "Eishafen", "welt", "Orte", "uebergeordnet: nordreich1\n", "![Hafen](medien/bilder/im%20text.webp)"));
    schreibe(a, "einstellungen/rahmen.toml", "bild = \"figuren/berta.png\"\n");
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, &medien);
    let b = wiki.bildverwendungen(a).unwrap();
    assert_eq!(b.bilder, 4);
    assert_eq!(b.unbenutzt, vec![("bilder/unbenutzt.jpg".to_string(), 6)]);
    let titel = |bild: &str| b.von(bild).into_iter().map(|s| s.titel).collect::<Vec<_>>();
    assert_eq!(titel("karten/nord.png"), ["Karte des Nordens"]);
    assert_eq!(titel("figuren/berta.png"), ["Berta", "einstellungen/rahmen.toml"]);
    assert_eq!(titel("medien/bilder/im text.webp"), ["Eishafen"]);
    assert_eq!(b.von("karten/nord.png")[0].kennung.as_deref(), Some("karte0001"));
    assert!(medien.join("bilder/unbenutzt.jpg").exists(), "gelöscht wird nichts");
}

/// Ruckler beim Start: Fremde Änderungen werden höchstens alle zwei
/// Sekunden nachgesehen, eigene sofort.
#[test]
fn verzeichnis_gleicht_nur_bei_bedarf_ab() {
    let (ort, mut v, _) = welt();
    let a = ort.path();
    v.aktualisiere().unwrap();
    let anzahl = v.anzahl();
    // Von außen, ohne dass die App davon weiß:
    schreibe(a, "Welt/Orte/Neu.md", &artikel("neuort001", "Neuort", "welt", "Orte", "", "Neu."));
    v.aktualisiere_falls_noetig().unwrap();
    assert_eq!(v.anzahl(), anzahl, "innerhalb von zwei Sekunden wird nicht erneut gesucht");
    // Schreibt die App selbst etwas, sieht der nächste Abruf es sofort.
    crate::ablage::vermerke_aenderung();
    v.aktualisiere_falls_noetig().unwrap();
    assert_eq!(v.anzahl(), anzahl + 1);
}

/// Das Einlesen meldet, wie weit es ist, und endet bei der vollen Zahl.
#[test]
fn einlesen_meldet_seinen_fortschritt() {
    let ort = tempfile::tempdir().unwrap();
    for i in 0..40 {
        schreibe(ort.path(), &format!("Welt/A{i}.md"), &artikel(&format!("artik{i:04}"), &format!("Artikel {i}"), "welt", "", "", "Text."));
    }
    let mut v = Verzeichnis::neu(ort.path());
    let mut meldungen = Vec::new();
    v.aktualisiere_mit(&mut |f, g| meldungen.push((f, g))).unwrap();
    assert_eq!(meldungen.first(), Some(&(0, 40)));
    assert_eq!(meldungen.last(), Some(&(40, 40)));
    assert!(meldungen.windows(2).all(|w| w[0].0 <= w[1].0), "es geht nur vorwärts");
    assert_eq!(v.anzahl(), 40);
}

// ---------- Fehlerblock A2: Speichern ohne Verlust ----------

/// B-01: Wer im Quelltext einen geheimen Absatz teilt, behält beide Teile geheim,
/// gleich bei welchem Teil die alte ID bleibt.
#[test]
fn geteilter_geheimer_absatz_bleibt_geheim() {
    for (vorn, hinten) in [("Geheim: Kurt", "ist ihr Mann."), ("Kurt", "Geheim: Kurt ist ihr Mann.")] {
        let (ort, mut v, aufbau) = welt();
        let medien = ort.path().join("medien");
        let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
        e.quelltext = Some(format!("## Leben\n\n{vorn}\n\n{hinten}\n\n## Leben\n\nSie lebt in Eishafen."));
        Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
        v.aktualisiere().unwrap();
        let e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
        assert_eq!(e.absaetze.len(), 5);
        assert!(!e.absaetze[0].nur_spielleitung, "die Überschrift bleibt offen");
        assert!(e.absaetze[1].nur_spielleitung && e.absaetze[2].nur_spielleitung, "beide Teile bleiben geheim ({vorn} | {hinten})");
        assert!(!e.absaetze[4].nur_spielleitung);
        // Verschieben und erneut speichern ändert daran nichts.
        let mut e2 = e.clone();
        e2.absaetze.swap(1, 2);
        Wiki::neu(&v, &aufbau, &medien).speichere(&e2, false).unwrap();
        v.aktualisiere().unwrap();
        let e3 = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
        assert!(e3.absaetze[1].nur_spielleitung && e3.absaetze[2].nur_spielleitung);
    }
}

/// B-04: Fällt eine Feldzeile weg, rutscht ihre Freigabe nicht auf die nächste.
#[test]
fn freigabe_rutscht_nicht_auf_andere_zeile() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    let f = e.felder.iter_mut().find(|f| f.kennung == "mitgliedschaft").unwrap();
    assert_eq!(f.werte.len(), 2);
    assert!(f.werte[1].nur_spielleitung, "fehlt0001 ist geheim");
    f.werte.remove(0);
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    let a = Artikel::lies_datei(&v.datei(&crate::kennung::Kennung::parse("berta0001").unwrap()).unwrap()).unwrap();
    let crate::artikel::kopf::Feld::Angaben(liste) = &a.kopf.felder["mitgliedschaft"] else { panic!("Angaben erwartet") };
    assert_eq!(liste.len(), 1);
    assert_eq!(liste[0].sicht, Some(Sicht::Spielleiter), "die geheime Zeile bleibt geheim");
}

/// B-09: Der Schutz vor Überschreiben vergleicht den Inhalt, nicht die Uhrzeit.
#[test]
fn aenderung_von_aussen_mit_gleicher_uhrzeit_faellt_auf() {
    let (ort, v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("kurt00001").unwrap();
    let datei = ort.path().join("Lebewesen/NPC/Kurt.md");
    let alt = fs::read_to_string(&datei).unwrap();
    fs::write(&datei, alt.replace("Kurt.\n", "Kurt, von außen geändert.\n")).unwrap();
    assert_eq!(Artikel::lies_datei(&datei).unwrap().kopf.geaendert, Artikel::lies(&alt).unwrap().kopf.geaendert, "die Uhrzeit ist gleich");
    e.absaetze[0].text = "Kurt im Editor.".into();
    let fehler = Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap_err();
    assert!(matches!(fehler, Fehler::ArtikelGeaendert(_)), "{fehler:?}");
    assert!(fs::read_to_string(&datei).unwrap().contains("von außen geändert"), "nichts wurde überschrieben");
    // Die neue Basis nach dem Speichern passt zum nächsten Speichern.
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("kurt00001").unwrap();
    let g = Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    e.basis = g.basis;
    e.absaetze[0].text = "Noch einmal.".into();
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
}

/// P-10: „Kürzlich geändert“ zählt nur Text, Titel und Beiträge.
#[test]
fn kuerzlich_geaendert_nur_bei_text_titel_und_beitraegen() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let k = crate::kennung::Kennung::parse("kurt00001").unwrap();
    let zeit = |v: &Verzeichnis| v.finde(&k).unwrap().geaendert;
    let anfang = zeit(&v);

    // Ein anderes Werkzeug (etwa der Stammbaum) schreibt die Datei: kein Inhalt.
    let datei = v.datei(&k).unwrap();
    let mut a = Artikel::lies_datei(&datei).unwrap();
    a.kopf.rahmen = Some("ritter-silber".into());
    a.speichere_datei(&datei).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(zeit(&v), anfang, "Stammbaum-Rahmen zählt nicht");

    // Steckbrief und Bild im Editor: kein Inhalt.
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("kurt00001").unwrap();
    e.bild = Some("figuren/kurt.png".into());
    if let Some(f) = e.felder.iter_mut().find(|f| f.kennung == "status") {
        f.werte = vec![Werteingabe { wert: "tot".into(), ..Default::default() }];
    }
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(zeit(&v), anfang, "Steckbrief und Bild zählen nicht");

    // Der Text zählt.
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("kurt00001").unwrap();
    e.absaetze[0].text = "Kurt hat eine neue Geschichte.".into();
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    assert!(zeit(&v) > anfang, "der Text zählt");
    let nach_text = zeit(&v);

    // Ein Beitrag zählt auch, ohne dass sich ein Wort ändert.
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("kurt00001").unwrap();
    // Die Zeit zählt in ganzen Sekunden.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    e.absaetze[0].beitrag = true;
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();
    assert!(zeit(&v) > nach_text, "ein neuer Beitrag zählt");
}

/// B-35: Scheitert die Mehrfachaktion beim 11. von 20 Artikeln, ist alles wie vorher.
#[test]
fn mehrfach_papierkorb_ganz_oder_gar_nicht() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let a = b.artikel_ordner();
    let kennungen: Vec<String> = (1..=20).map(|i| format!("figur{i:04}")).collect();
    for (i, k) in kennungen.iter().enumerate() {
        schreibe(&a, &format!("Lebewesen/NPC/Figur {i}.md"), &artikel(k, &format!("Figur {i}"), "lebewesen", "NPC", "", "Figur."));
    }
    let vorher = dateien(&a);
    let aufbau = b.aufbau().unwrap();
    let medien = b.medien_ordner();
    v.aktualisiere().unwrap();
    let mut liste = kennungen.clone();
    liste.insert(10, "gibtsnicht".into());
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    assert!(w.wirf_viele_weg(&liste).is_err(), "der 11. fehlt");
    assert_eq!(dateien(&a), vorher, "alle zehn davor sind zurück, Byte für Byte");
    assert!(b.papierkorb().eintraege().is_empty(), "der Papierkorb ist leer");
    // Ein voller Datenträger mitten in der Aktion: ebenso.
    crate::ablage::scheitere_nach(Some(12));
    let ergebnis = w.wirf_viele_weg(&kennungen);
    crate::ablage::scheitere_nach(None);
    assert!(ergebnis.is_err());
    assert_eq!(dateien(&a), vorher);
    // Und ohne Fehler wirken alle 20.
    assert_eq!(w.wirf_viele_weg(&kennungen).unwrap().len(), 20);
}

/// B-23: Wird ein Platzhalter zum Artikel, während die Person an seiner
/// Linie im Papierkorb liegt, geht die Linie nicht verloren und nichts bricht ab.
#[test]
fn umwandeln_neben_person_im_papierkorb_behaelt_die_linie() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let a = b.artikel_ordner();
    let personen = "  - id: zora00001\n    x: 0\n    \"y\": 0\n  - id: platz-1\n    name: Unbekannter Vater\n    x: 200\n    \"y\": 0\n";
    let linien = "  linien:\n  - von: zora00001\n    art: ehe\n    nach: platz-1\n";
    schreibe(&a, "Welt/Orte/Baum.md", &artikel("baum00001", "Baum", "welt", "Orte", &format!("stammbaum:\n  rahmen: schlicht\n  personen:\n{personen}{linien}"), ""));
    let aufbau = b.aufbau().unwrap();
    let medien = b.medien_ordner();
    v.aktualisiere().unwrap();
    Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb()).wirf_artikel_weg("zora00001").unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    let neu = w.wandle_platzhalter("baum00001", "platz-1", "lebewesen", Some("NPC")).expect("das Umwandeln bricht nicht ab");
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    let baum = w.stammbaum("baum00001").unwrap();
    let hat_ehe = |l: &super::stammbaum::Baumverbindung| l.art == "ehe" && [l.von.as_str(), l.nach.as_str()].contains(&"zora00001") && [l.von.as_str(), l.nach.as_str()].contains(&neu.als_str());
    assert!(baum.linien.iter().any(hat_ehe), "die Ehe steht weiter im Baum: {:?}", baum.linien);
    // Auch nach dem nächsten Speichern des Baums (etwa beim Verschieben).
    w.speichere_stammbaum("baum00001", baum.roh.clone()).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(b.papierkorb());
    assert!(w.stammbaum("baum00001").unwrap().linien.iter().any(hat_ehe), "die Linie überlebt das Speichern");
}

/// B-43: Rückgängig bei den Weltdaten lässt einen später von Hand gesetzten Stand stehen.
#[test]
fn weltdaten_rueckgaengig_laesst_spaetere_aenderung_stehen() {
    use super::weltdaten::{Weltuebernahme, uebernimm_weltdaten};
    let (_ort, mut v, _aufbau) = welt();
    let u = |k: &str| Weltuebernahme {
        kennung: k.into(),
        titel: k.into(),
        name: k.into(),
        name_passt: true,
        stand: "1252".into(),
        alt_stand: Some("Altstand".into()),
        abgeschlossen: false,
        pruefen: false,
        grundlage: String::new(),
        begruendung: String::new(),
        alt_schlagworte: vec![],
        alt_fest: false,
    };
    let liste = [u("kurt00001"), u("zora00001")];
    assert_eq!(uebernimm_weltdaten(&v, &liste, false).unwrap(), 2);
    // Danach setzt jemand bei Zora von Hand einen anderen Stand.
    let k = crate::kennung::Kennung::parse("zora00001").unwrap();
    let datei = v.datei(&k).unwrap();
    let mut a = Artikel::lies_datei(&datei).unwrap();
    a.kopf.stand = Some("1240".into());
    a.speichere_datei(&datei).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(uebernimm_weltdaten(&v, &liste, true).unwrap(), 1, "nur Kurt wird zurückgenommen");
    let stand = |k: &str| Artikel::lies_datei(&v.datei(&crate::kennung::Kennung::parse(k).unwrap()).unwrap()).unwrap().kopf.stand;
    assert_eq!(stand("kurt00001").as_deref(), Some("Altstand"));
    assert_eq!(stand("zora00001").as_deref(), Some("1240"), "die spätere Änderung bleibt");
}

// ---------- Fehlerblock B: Kalender ----------

/// B-25: Lesen, Prüfen und Speichern nehmen den Standardkalender aus den
/// Wiki-Einstellungen, nicht irgendeinen.
#[test]
fn ein_standardkalender_fuer_anzeige_und_speichern() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let medien = ort.path().join("medien");
    schreibe(ort.path(), "Welt/Orte/Turm.md", &artikel("turm00001", "Turm", "welt", "Orte", "", ""));
    v.aktualisiere().unwrap();
    let einst = Wikieinstellungen { standardkalender: Some("epoch0001".into()), ..kalendereinst() };
    let w = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&einst);
    assert_eq!(w.kalender_von(None, None).unwrap().name, "Epochenkalender", "derselbe wie in der Anzeige");
    assert_eq!(w.kalender_von(None, None).unwrap().name, w.kalender_von(None, Some(&einst)).unwrap().name);
    // Ein Datum ohne Kalender wird im Standardkalender geprüft: Das Jahr 3001
    // gibt es dort nicht (es heißt 1 2E).
    let mut e = w.entwurf("turm00001").unwrap();
    e.von = Some("1.1.3001".into());
    let fehler = w.speichere(&e, true).unwrap_err();
    assert!(matches!(&fehler, Fehler::Kalender(t) if t.contains("zwischen 1 und 3000")), "{fehler:?}");
    // Die Kurzanzeige nimmt denselben Kalender (B-31).
    e.von = Some("425".into());
    w.speichere(&e, true).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&einst);
    assert_eq!(w.kurz(v.finde_str("turm00001").unwrap()).beginn.as_deref(), Some("425 3E"));
}

/// B-26: Ein Bezugstag im Kreis wird abgelehnt, statt den Beginn auf Tag 0
/// springen zu lassen.
#[test]
fn bezugstag_im_kreis_wird_abgelehnt() {
    let (ort, v, aufbau) = kalenderwelt();
    let medien = ort.path().join("medien");
    let w = Wiki::neu(&v, &aufbau, &medien);
    let vorher = alle_dateien(ort.path());
    let mut b = w.kalenderbearbeitung("grund0001").unwrap();
    b.regeln.beginnt = Some(crate::kalender::Bezugstag { kalender: Kennung::parse("epoch0001").unwrap(), datum: Weltdatum::tag(1, 1, 1).in_epoche(Some(1)) });
    let fehler = w.speichere_kalender("grund0001", &b.name, &b.regeln, true).unwrap_err();
    assert!(matches!(&fehler, Fehler::Kalender(t) if t.contains("im Kreis")), "{fehler:?}");
    assert_eq!(alle_dateien(ort.path()), vorher, "nichts geändert");
    // Ein Bezug auf einen Kalender, der nicht an diesem hängt, geht weiter.
    let mut f = w.kalenderbearbeitung("fuenf0001").unwrap();
    f.regeln.beginnt = Some(crate::kalender::Bezugstag { kalender: Kennung::parse("epoch0001").unwrap(), datum: Weltdatum::tag(1, 1, 1).in_epoche(Some(2)) });
    assert!(w.speichere_kalender("fuenf0001", &f.name, &f.regeln, false).is_ok());
}

/// B-27: Die Warnung zählt jedes Datum, das nicht mehr passt: auch in
/// Feldern, Beziehungen und bei Artikeln im Standardkalender, jedes genau
/// einmal.
#[test]
fn folgenwarnung_zaehlt_jedes_datum() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let a = ort.path();
    schreibe(a, "Lebewesen/NPC/Feldzwerg.md", &artikel("feldzwg01", "Feldzwerg", "lebewesen", "NPC", "felder:\n  mitgliedschaft:\n  - wert: eisvolk01\n    zeit:\n      von: 1000-06-03\n      kalender: grund0001\n", ""));
    schreibe(a, "Lebewesen/NPC/Bandzwerg.md", &artikel("bandzwg01", "Bandzwerg", "lebewesen", "NPC", "beziehungen:\n- art: ehe\n  ziel: zwerg0001\n  zeit:\n    bis: 900-06-04\n    kalender: grund0001\n", ""));
    schreibe(a, "Lebewesen/NPC/Ohnezwerg.md", &artikel("ohnezwg01", "Ohnezwerg", "lebewesen", "NPC", "zeit:\n  von: 700-06-03\n  bis: 760-06-09\n", ""));
    v.aktualisiere().unwrap();
    let medien = a.join("medien");
    let w = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&kalendereinst());
    let mut b = w.kalenderbearbeitung("grund0001").unwrap();
    b.regeln.monate[5].tage = 2;
    let betroffen = w.betroffen_von(&Kennung::parse("grund0001").unwrap(), &b.name, &b.regeln);
    let namen: Vec<&str> = betroffen.iter().map(|b| b.titel.as_str()).collect();
    assert_eq!(namen, ["Bandzwerg", "Feldzwerg", "Ohnezwerg", "Verschwörung", "Zwerg"], "{betroffen:#?}");
    assert!(betroffen[0].grund.contains("Beziehung zu „Zwerg“"), "{}", betroffen[0].grund);
    assert!(betroffen[1].grund.contains("Mitgliedschaft"), "{}", betroffen[1].grund);
    assert!(betroffen[2].grund.contains("700-06-03") && betroffen[2].grund.contains("760-06-09"), "beide Daten in einer Angabe: {}", betroffen[2].grund);
    // Gespeichert wird erst nach Bestätigung, und keine Artikeldatei ändert sich.
    let vorher = alle_dateien(&a.join("Lebewesen"));
    assert!(!w.speichere_kalender("grund0001", &b.name, &b.regeln, false).unwrap().gespeichert);
    assert!(w.speichere_kalender("grund0001", &b.name, &b.regeln, true).unwrap().gespeichert);
    assert_eq!(alle_dateien(&a.join("Lebewesen")), vorher);
}

/// B-28: Eine unmögliche Gegenwart wird abgelehnt.
#[test]
fn unmoegliche_gegenwart_wird_abgelehnt() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let mit = |g: Weltdatum| Wikieinstellungen { gegenwart: Some(g), ..kalendereinst() };
    assert!(w.pruefe_gegenwart(&mit(Weltdatum::tag(1252, 3, 22))).is_ok());
    let fehler = w.pruefe_gegenwart(&mit(Weltdatum::tag(1252, 3, 45))).unwrap_err();
    assert!(matches!(&fehler, Fehler::Kalender(t) if t.contains("Gegenwart")), "{fehler:?}");
    assert!(w.pruefe_gegenwart(&mit(Weltdatum::tag(0, 1, 1))).is_err(), "kein Jahr 0");
    assert!(w.pruefe_gegenwart(&Wikieinstellungen { gegenwart: None, ..kalendereinst() }).is_ok(), "leer heißt: das Datum aus Kanka");
}

/// B-29: Ein unlesbarer Zeitraum in einem Feld fällt nie still weg.
#[test]
fn unlesbare_feldzeit_wird_nicht_still_verworfen() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let medien = ort.path().join("medien");
    let datei = ort.path().join("Lebewesen/NPC/Zwerg.md");
    let vorher = fs::read(&datei).unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&kalendereinst());
    let mut e = w.entwurf("zwerg0001").unwrap();
    let zeile = |von: &str| super::schreiben::Werteingabe { wert: "eisvolk01".into(), ehemalig: false, rolle: None, von: Some(von.into()), bis: None, nur_spielleitung: false, freigabe: None };
    let feld = |e: &mut super::schreiben::Entwurf| -> usize {
        if let Some(i) = e.felder.iter().position(|f| f.kennung == "mitgliedschaft") {
            i
        } else {
            e.felder.push(super::schreiben::Feldeingabe { kennung: "mitgliedschaft".into(), werte: Vec::new() });
            e.felder.len() - 1
        }
    };
    let i = feld(&mut e);
    e.felder[i].werte = vec![zeile("unsinn")];
    let fehler = w.speichere(&e, true).unwrap_err();
    assert!(matches!(&fehler, Fehler::Kalender(t) if t.starts_with("Im Feld „Mitgliedschaft“ ist die Zeit bei „Eisvolk“")), "{fehler:?}");
    assert_eq!(fs::read(&datei).unwrap(), vorher, "die Datei bleibt, wie sie war");
    // Ein unmöglicher Tag ebenso.
    e.felder[i].werte = vec![zeile("45.6.788")];
    assert!(w.speichere(&e, true).is_err());
    // Mit Monatsnamen wird die Zeit gelesen und bleibt.
    e.felder[i].werte = vec![zeile("3. G6 788")];
    w.speichere(&e, true).unwrap();
    v.aktualisiere().unwrap();
    let a = Artikel::lies_datei(&v.datei(&Kennung::parse("zwerg0001").unwrap()).unwrap()).unwrap();
    let crate::artikel::kopf::Feld::Angaben(liste) = &a.kopf.felder["mitgliedschaft"] else { panic!("Angaben erwartet: {:?}", a.kopf.felder) };
    assert_eq!(liste[0].zeit.as_ref().and_then(|z| z.von), Some(Weltdatum::tag(788, 6, 3)));
    // Die Anzeige schreibt sie wie alle Daten, mit Monatsnamen (B-31).
    let w = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&kalendereinst());
    let ansicht = w.ansicht("zwerg0001", &kalendereinst()).unwrap();
    let zeit = ansicht.felder.iter().find(|f| f.kennung == "mitgliedschaft").and_then(|f| f.werte[0].zeit.clone());
    assert_eq!(zeit.as_deref(), Some("seit 3. G6 788 n.d.g.K"));
}

/// B-30: „Nach Weltdatum“ ordnet nach dem Tag, über Epochen und Kalender.
#[test]
fn nach_weltdatum_ueber_epochen_hinweg() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let a = ort.path();
    for (id, titel, jahr) in [("spaet0001", "Spät", "\"3000 1E\""), ("frueh0001", "Früh", "\"1 2E\""), ("mitte0001", "Mitte", "\"2 2E\"")] {
        schreibe(a, &format!("Ereignisse/{titel}.md"), &artikel(id, titel, "ereignisse", "", &format!("zeit:\n  von: {jahr}\n  kalender: epoch0001\n"), ""));
    }
    v.aktualisiere().unwrap();
    let medien = a.join("medien");
    let w = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&kalendereinst());
    let liste = w.liste(&Listenanfrage { kategorie: "ereignisse".into(), unter: None, merkmale: Default::default(), sortierung: Sortierung::Beginn, seite: 1, je_seite: 0 });
    let titel: Vec<&str> = liste.kacheln.iter().map(|k| k.artikel.titel.as_str()).collect();
    assert_eq!(titel, ["Spät", "Früh", "Mitte", "Jahrhundertflut", "Stiller Pakt", "Zwergenfest", "Verschwörung"], "nur ein Jahr steht am Anfang des Jahres");
    assert_eq!(liste.kacheln[1].artikel.beginn.as_deref(), Some("1 2E"));
}

/// B-45: Der Würfel legt die Geburt nie hinter einen bekannten Tod.
#[test]
fn geburt_nie_nach_dem_tod_gewuerfelt() {
    let (_ort, v, aufbau) = kalenderwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let tod = Weltdatum::tag(1250, 1, 5);
    for _ in 0..200 {
        let d = w.zufallsdatum("grund0001", Weltdatum::jahr(1250), None, Some(tod)).unwrap();
        assert!(d.monat == Some(1) && d.tag.unwrap() <= 5, "{d}");
    }
    // Liegen Geburtsjahr und Tod so, dass kein Tag passt, sagt die App es.
    assert!(w.zufallsdatum("grund0001", Weltdatum::jahr(1251), None, Some(tod)).is_err());
}

// ---------- Sichtfilter für alles (P-14, Schritt 4c) ----------

/// Das Codewort steckt in jeder Art von Versteck. Spieler dürfen es nirgends
/// zu sehen bekommen, die Spielleitung überall.
pub(crate) const CODEWORT: &str = "xylofant";

/// Die Kalenderwelt und dazu ein geheimes Codewort in jeder Art von Versteck:
/// geheimer Artikel (verlinkt aus offenem Text), geheimer Absatz, geheimes
/// Feld, geheimer Feldverweis, geheime Beziehung, geheimer Oberartikel,
/// geheime Karte, geheime Person und Linie im Stammbaum, geheimer Mond und
/// geheimes Fest, unbekannte Zusatzangaben und ein Artikel nur für einen
/// anderen Spieler.
pub(crate) fn codewortwelt() -> (tempfile::TempDir, Verzeichnis, Aufbau) {
    let (ort, mut v, aufbau) = kalenderwelt();
    let a = ort.path();
    let geheim = |id: &str, titel: &str, typ: &str, unter: &str, weiteres: &str, text: &str| artikel(id, titel, typ, unter, weiteres, text).replace("sicht: alle", "sicht: spielleiter");
    schreibe(a, "Geheim/Rat.md", &geheim("xylofantrat", "Xylofant-Rat", "ereignisse", "", "", "Der xylofant tagt."));
    schreibe(a, "Geheim/Volk.md", &geheim("xylofantvolk", "Xylofant-Volk", "voelker", "Sterbliche", "", "Ein xylofant Volk."));
    schreibe(a, "Geheim/Kind.md", &geheim("xylofantkind", "Xylofant-Kind", "lebewesen", "NPC", "zeit:\n  von: 1240\n  kalender: grund0001\n", "Das xylofant Kind."));
    schreibe(a, "Geheim/Vater.md", &geheim("xylofantvater", "Xylofant-Vater", "welt", "Orte", "", "Ort des xylofant."));
    schreibe(a, "Geheim/Karte.md", &geheim("xylofantkarte", "Xylofant-Karte", "welt", "Karten", "bild: karten/xylofant.png\n", ""));
    schreibe(
        a,
        "Geheim/Anna.md",
        &artikel("xylofantanna", "Xylofant für Anna", "ereignisse", "", "", "Nur Anna kennt den xylofant.").replace("sicht: alle", "sicht:\n  spieler: [annaanna]"),
    );
    schreibe(
        a,
        "Lebewesen/NPC/Graf.md",
        &artikel(
            "graf00001",
            "Graf Offen",
            "lebewesen",
            "NPC",
            "uebergeordnet: xylofantvater\nbildmitte:\n  x: 10\n  \"y\": 20\nzeit:\n  von: 1200\n  kalender: grund0001\nfelder:\n  volk:\n  - eisvolk01\n  - xylofantvolk\n  alter:\n  - wert: \"40\"\n  - wert: Xylofant-Alter\n    sicht: spielleiter\n  mitgliedschaft:\n  - wert: xylofantvolk\n    rolle: Bote\nbeziehungen:\n- art: ehe\n  ziel: zora00001\n  name: Xylofantbund\n  sicht: spielleiter\n- art: ehe\n  ziel: xylofantkind\n- art: ehe\n  ziel: berta0001\nkarten: [xylofantkarte, karte0001]\neigene_notiz: Der xylofant weiß es.\nherkunft:\n  kanka:\n    notiz: xylofant\nabsaetze:\n  gr0002:\n    sicht: spielleiter\n",
            "<!--^gr0001-->\nEr dient dem [Rat der Nacht](artikel:xylofantrat) treu und kennt [Berta](artikel:berta0001).\n\n<!--^gr0002-->\nGeheim: Der xylofant plant den Umsturz.\n\n<!--^gr0003-->\nEr kennt auch [ihn](artikel:xylofantkind).",
        ),
    );
    schreibe(
        a,
        "Familien/Grafenbaum.md",
        &artikel(
            "baum00001",
            "Grafenbaum",
            "welt",
            "Orte",
            "stammbaum:\n  rahmen: holz\n  oberhaupt: xylofantkind\n  personen:\n  - { id: graf00001, x: 0, y: 0 }\n  - { id: zora00001, x: 100, y: 0 }\n  - { id: xylofantkind, x: 50, y: 100 }\n  - { id: platz-1, name: Unbekannte Mutter, x: 200, y: 0 }\n  linien:\n  - { von: graf00001, art: ehe, nach: platz-1, name: Xylofantlinie, sicht: spielleiter }\n  - { von: zora00001, art: ehe, nach: platz-1 }\n  weiter:\n  - { personen: [graf00001, zora00001], baum: xylofbaum }\n  - { personen: [zora00001], baum: baum00002 }\n",
            "",
        ),
    );
    // Ein geheimer Stammbaum, auf den ein Verweis-Pfeil zeigt, und ein offener.
    schreibe(a, "Familien/Geheimbaum.md", &geheim("xylofbaum", "Xylofant-Baum", "welt", "Orte", "stammbaum:\n  personen:\n  - { id: graf00001, x: 0, y: 0 }\n", ""));
    schreibe(a, "Familien/Offenbaum.md", &artikel("baum00002", "Offener Baum", "welt", "Orte", "stammbaum:\n  personen:\n  - { id: zora00001, x: 0, y: 0 }\n", ""));
    // Ein Historikbaum mit geheimer Zeile, einer Zeile zu einem geheimen
    // Artikel, einer Zeile darunter und geheimen Ereignissen.
    schreibe(
        a,
        "Welt-Zeit/Historik.md",
        &artikel(
            "hist00001",
            "Länder der Welt",
            "welt-zeit",
            "Kalender",
            "historik:\n  zeilen:\n  - { id: zeile-offen, name: Offenes Reich, von: 0, bis: 4000, eintraege: [graf00001, xylofantrat, xylofantkind] }\n  - { id: zeile-geheim, name: Xylofantreich, von: 100, sicht: spielleiter }\n  - { id: zeile-unter, name: Xylofantprovinz, unter: zeile-geheim, von: 200, bis: 300 }\n  - { id: zeile-volk, artikel: xylofantvolk, von: 50, bis: 60 }\n",
            "",
        ),
    );
    // Geheimer Mond und geheimes Fest im Mondkalender.
    let grund = a.join("Welt-Zeit/Kalender/Grund.md");
    let text = fs::read_to_string(&grund)
        .unwrap()
        .replace("  - { name: Geheim, zyklus: 403, nur_spielleitung: true }\n", "  - { name: Xylofantmond, zyklus: 3, nur_spielleitung: true }\n")
        .replace("  - { name: Neujahr, monat: 1, tag: 1 }\n", "  - { name: Neujahr, monat: 1, tag: 1 }\n  - { name: Xylofantfest, monat: 1, tag: 2, nur_spielleitung: true }\n");
    assert!(text.contains("Xylofantmond") && text.contains("Xylofantfest"), "die Testwelt hat ihre Geheimnisse");
    fs::write(&grund, text).unwrap();
    v.aktualisiere().unwrap();
    (ort, v, aufbau)
}

/// Ruft jeden lesenden Teil des Wikis auf und gibt alles als einen Text
/// zurück, in Kleinbuchstaben. Die Spielleitung darf mit `spielleitung`
/// auch das Kalenderblatt mit Geheimem verlangen; ein Spieler verlangt es
/// genauso, bekommt es aber nicht.
pub(crate) fn alles_lesbare(w: &Wiki, einst: &Wikieinstellungen) -> String {
    let j = |x: serde_json::Result<String>| x.unwrap();
    let mut aus = Vec::new();
    aus.push(j(serde_json::to_string(&w.uebersicht(einst))));
    aus.push(j(serde_json::to_string(&w.statistik(false, None))));
    aus.push(j(serde_json::to_string(&w.kalenderliste())));
    aus.push(format!("{:?}", w.standardkalender(einst)));
    aus.push(j(serde_json::to_string(&w.bilder())));
    aus.push(j(serde_json::to_string(&w.zuletzt(0, 500))));
    for kat in ["lebewesen", "voelker", "welt", "welt-zeit", "ereignisse"] {
        aus.push(j(serde_json::to_string(&w.liste(&anfrage(kat, None)))));
        let quelle = Zufallsquelle { kategorie: kat.into(), unter: None, frage: None };
        for _ in 0..30 {
            aus.push(j(serde_json::to_string(&w.zufall(std::slice::from_ref(&quelle), 30))));
        }
        aus.push(j(serde_json::to_string(&w.suchfilter(Some(kat)))));
        let abfrage = listen::Abfrage { kategorie: Some(kat.into()), spalten: vec!["volk".into(), "alter".into(), "mitgliedschaft".into()], ..Default::default() };
        aus.push(j(serde_json::to_string(&w.lebende_liste(&abfrage))));
    }
    aus.push(j(serde_json::to_string(&w.suchfilter(None))));
    for text in ["xylofant", "graf", "rat", "geheim", "umsturz", ""] {
        for umfang in [suche::Umfang::NurTitel, suche::Umfang::TitelUndText] {
            let anfrage = suche::Suchanfrage { text: text.into(), umfang, anzahl: 200, ..Default::default() };
            aus.push(j(serde_json::to_string(&w.suche(&anfrage))));
        }
    }
    let kennungen: Vec<Kennung> = w.verzeichnis.eintraege().map(|e| e.kennung.clone()).collect();
    for k in &kennungen {
        aus.push(j(serde_json::to_string(&w.ansicht(k.als_str(), einst).unwrap())));
        aus.push(j(serde_json::to_string(&w.erwaehnungen(k))));
        aus.push(j(serde_json::to_string(&w.untereintraege(k))));
        aus.push(j(serde_json::to_string(&w.kinder_von(k))));
        aus.push(j(serde_json::to_string(&w.mitglieder(k))));
        aus.push(j(serde_json::to_string(&w.stammbaeume_zu(k.als_str()))));
    }
    aus.push(j(serde_json::to_string(&w.stammbaum("baum00001").unwrap())));
    aus.push(j(serde_json::to_string(&w.historikbaum("hist00001", einst).unwrap())));
    for kal in ["grund0001", "epoch0001", "fuenf0001"] {
        aus.push(j(serde_json::to_string(&w.kalenderblatt(kal, Some(0), 3, true, true, einst).unwrap())));
        aus.push(j(serde_json::to_string(&w.kalenderblatt(kal, None, 3, true, true, einst).unwrap())));
        aus.push(j(serde_json::to_string(&w.kalenderbearbeitung(kal).unwrap())));
    }
    aus.join("\n").to_lowercase()
}

#[test]
fn spieler_bekommen_kein_einziges_geheimnis_zu_sehen() {
    let (ort, v, aufbau) = codewortwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();

    // Die Spielleitung sieht alles: Das Codewort steht in jedem Versteck.
    let leitung = alles_lesbare(&Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&einst), &einst);
    for versteck in ["xylofant-baum", "xylofantreich", "xylofantprovinz", "xylofant-rat", "plant den umsturz", "xylofant-alter", "xylofantbund", "xylofantkind", "xylofantvater", "xylofantlinie", "xylofantmond", "xylofantfest", "xylofant für anna"] {
        assert!(leitung.contains(versteck), "die Spielleitung sieht „{versteck}“");
    }

    // Ein Spieler sieht keines davon, in keiner einzigen Antwort.
    let ben = crate::sicht::Betrachter::Spieler { konto: Kennung::parse("benbenben").unwrap(), gruppen: vec![] };
    let sicht = v.fuer(&ben);
    let w = Wiki::neu(&sicht, &aufbau, &medien).mit_einstellungen(&einst);
    let spieler = alles_lesbare(&w, &einst);
    if let Some(stelle) = spieler.find(CODEWORT) {
        let von = spieler[..stelle].char_indices().rev().nth(200).map_or(0, |(i, _)| i);
        let bis = (stelle + 200).min(spieler.len());
        let bis = (bis..spieler.len()).find(|i| spieler.is_char_boundary(*i)).unwrap_or(spieler.len());
        panic!("Ein Spieler sieht das Codewort:\n…{}…", &spieler[von..bis]);
    }
    // Auch in den Artikeln, die die Sicht selbst hält, steht nichts davon.
    for e in sicht.eintraege() {
        let datei = sicht.lies(&e.kennung).unwrap().schreibe().unwrap().to_lowercase();
        assert!(!datei.contains(CODEWORT), "{}:\n{datei}", e.kennung.als_str());
    }
    // Was offen ist, bleibt: der Satz mit dem Verweis auf den geheimen Rat
    // ist lesbar, aber ohne Verweis; der Verweis auf Berta bleibt.
    let graf = w.ansicht("graf00001", &einst).unwrap();
    let text: String = graf.absaetze.iter().map(|a| a.html.as_str()).collect();
    assert!(text.contains("Er dient dem Rat der Nacht treu"), "{text}");
    assert!(text.contains("data-artikel=\"berta0001\""), "{text}");
    assert!(spieler.contains("eisvolk"), "offene Feldwerte bleiben");
    assert!(spieler.contains("unbekannte mutter"), "Platzhalter bleiben im Baum");
    let baum = w.stammbaum("baum00001").unwrap();
    assert_eq!(baum.personen.len(), 3, "die geheime Person fehlt ganz");
    assert_eq!(baum.linien.iter().filter(|l| l.im_baum).count(), 1, "die geheime Linie fehlt, die offene bleibt");
    assert_eq!(baum.verweise.iter().map(|p| p.baum.as_str()).collect::<Vec<_>>(), ["baum00002"], "der Pfeil zum geheimen Baum fehlt, der offene bleibt");
    assert_eq!(baum.roh.weiter.len(), 1, "auch die gespeicherte Fassung verrät den geheimen Baum nicht");
    assert_eq!(baum.roh.oberhaupt, None, "ein geheimes Familienoberhaupt verrät sich nicht, der Baum öffnet wie ohne");
    let h = w.historikbaum("hist00001", &einst).unwrap();
    assert_eq!(h.zeilen.iter().map(|z| z.id.as_str()).collect::<Vec<_>>(), ["zeile-offen"], "geheime Zeilen fehlen samt allem, was unter ihnen hängt");
    assert_eq!(h.zeilen[0].marken.iter().map(|m| (m.kennung.as_str(), m.art.as_str())).collect::<Vec<_>>(), [("graf00001", "geburt")], "geheime Ereignisse fehlen");
    // Geheime Artikel gibt es für Spieler gar nicht.
    for k in ["xylofantrat", "xylofantkind", "xylofantanna"] {
        assert!(w.ansicht(k, &einst).is_err(), "{k}");
    }

    // Anna sieht ihren Artikel, aber nicht, wer sonst eingeweiht ist.
    let anna = crate::sicht::Betrachter::Spieler { konto: Kennung::parse("annaanna").unwrap(), gruppen: vec![] };
    let fuer_anna = v.fuer(&anna);
    let wa = Wiki::neu(&fuer_anna, &aufbau, &medien);
    assert!(wa.ansicht("xylofantanna", &einst).is_ok());
    assert!(wa.ansicht("xylofantrat", &einst).is_err());
}

/// Schritt 8: Ein echtes Spielerkonto meldet sich an, und die Welt mit
/// seinen Augen enthält kein einziges Geheimnis.
#[test]
fn ein_angemeldeter_testspieler_sieht_kein_geheimnis() {
    let (ort, v, aufbau) = codewortwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    let konten = tempfile::tempdir().unwrap();
    let daten = crate::datenordner::Datenordner::neu(konten.path());
    let jetzt = 1_800_000_000;
    let brief = daten.lege_konto_an_mit("testspieler", "Testspieler", &[], jetzt, crate::krypto::Kosten::PROBE, crate::krypto::Kosten::PROBE).unwrap();
    let anmeldung = daten.melde_spieler_an("testspieler", &brief.startkennwort, None, Some("Ein Passwort 123"), jetzt).unwrap();
    let betrachter = anmeldung.betrachter();
    assert!(!betrachter.ist_spielleiter());
    let sicht = v.fuer(&betrachter);
    let w = Wiki::neu(&sicht, &aufbau, &medien).mit_einstellungen(&einst);
    let gesehen = alles_lesbare(&w, &einst);
    assert!(!gesehen.contains(CODEWORT), "der angemeldete Testspieler sieht ein Geheimnis");
    assert!(gesehen.contains("eisvolk"), "Offenes sieht er");
}

#[test]
fn die_sicht_gibt_keine_pfade_heraus_und_liest_nichts_nach() {
    let (ort, v, aufbau) = codewortwelt();
    let ben = crate::sicht::Betrachter::Spieler { konto: Kennung::parse("benbenben").unwrap(), gruppen: vec![] };
    let sicht = v.fuer(&ben);
    let graf = Kennung::parse("graf00001").unwrap();
    assert!(sicht.datei(&graf).is_none(), "über die Sicht lässt sich keine Datei finden und also nichts schreiben");
    assert!(sicht.ist_sicht() && !v.ist_sicht());
    // Wird eine Datei danach geändert, bleibt die Sicht, wie sie war;
    // eine neue Sicht erkennt man am Stand.
    let stand = v.stand_nr();
    schreibe(ort.path(), "Lebewesen/NPC/Graf.md", &artikel("graf00001", "Graf Neu", "lebewesen", "NPC", "", "Neu."));
    let mut v = v;
    v.aktualisiere().unwrap();
    assert!(v.stand_nr() > stand);
    assert_eq!(sicht.lies(&graf).unwrap().kopf.titel, "Graf Offen");
    let _ = aufbau;
}

#[test]
fn verweise_auf_geheimes_werden_zu_text() {
    let sicht = |k: &str| match k {
        "offen0001" => Some(true),
        "geheim001" => Some(false),
        _ => None,
    };
    assert_eq!(
        crate::artikel::entlinke("… und der [Rat der Nacht](artikel:geheim001) und [Anna](artikel:offen0001), [Niemand](artikel:fehlt0001).", &sicht),
        "… und der Rat der Nacht und [Anna](artikel:offen0001), Niemand."
    );
    assert_eq!(crate::artikel::entlinke("Ohne Verweis.", &sicht), "Ohne Verweis.");
    assert_eq!(crate::artikel::entlinke("[a](artikel:geheim001)[b](artikel:geheim001)", &sicht), "ab");
}

// ---------- Zeitfilter nach Weltjahr (Schritt 5) ----------

fn zeitwelt() -> (tempfile::TempDir, Verzeichnis, Aufbau) {
    let (ort, mut v, aufbau) = kalenderwelt();
    let a = ort.path();
    schreibe(
        a,
        "Welt/Orte/Burg.md",
        &artikel(
            "burg00001",
            "Burg",
            "welt",
            "Orte",
            "zeit:\n  von: 1100\n  kalender: grund0001\nfelder:\n  herrscher:\n  - wert: Graf Alt\n    zeit: { von: 1202, bis: 1205 }\n  - wert: Graf Neu\n    zeit: { von: 1230 }\nbeziehungen:\n- art: ehe\n  ziel: zwerg0001\n  zeit: { von: 1211 }\nabsaetze:\n  zt0001:\n    zeit: { von: 1202, bis: 1211 }\n  zt0002:\n    zeit: { von: 1211 }\n",
            "<!--^zt0001-->\nDie alte Burg.\n\n<!--^zt0002-->\nDie neue Burg.\n\n<!--^zt0003-->\nEin Turm steht immer.",
        ),
    );
    schreibe(a, "Welt/Orte/Neustadt.md", &artikel("neust0001", "Neustadt", "welt", "Orte", "zeit:\n  von: 1260\n  kalender: grund0001\n", "Eine Stadt der Zukunft."));
    schreibe(a, "Welt/Orte/Rabe.md", &artikel("rabe00001", "Der Rabe", "welt", "Orte", "zeitlos: true\nzeit:\n  von: 1300\n  kalender: grund0001\nabsaetze:\n  rb0001:\n    zeit: { von: 1300 }\n", "<!--^rb0001-->\nDer Rabe sieht alles."));
    v.aktualisiere().unwrap();
    (ort, v, aufbau)
}

fn im_jahr<'a>(w: Wiki<'a>, text: &str, blass: bool, ausblenden: bool) -> Wiki<'a> {
    let wahl = zeitfilter::Weltwahl { text: Some(text.into()), blass, ausblenden };
    let einst = kalendereinst();
    assert!(w.weltzeit_aus(&wahl, &einst).unwrap().is_some(), "{text} ist lesbar");
    w.mit_einstellungen(&einst).mit_weltwahl(&wahl, &einst)
}

fn absatz_ids(a: &Ansicht) -> Vec<String> {
    a.absaetze.iter().filter_map(|x| x.id.clone()).collect()
}

#[test]
fn zeitfilter_zeigt_den_stand_des_weltjahrs() {
    let (ort, v, aufbau) = zeitwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    let vorher = alle_dateien(ort.path());
    let ohne = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&einst).ansicht("burg00001", &einst).unwrap();
    assert_eq!(absatz_ids(&ohne), ["zt0001", "zt0002", "zt0003"]);

    let w = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1205", false, false);
    let a = w.ansicht("burg00001", &einst).unwrap();
    assert_eq!(absatz_ids(&a), ["zt0001", "zt0003"], "1205: nur der erste und der ohne Zeit");
    let herrscher: Vec<_> = a.felder.iter().find(|f| f.kennung == "herrscher").unwrap().werte.iter().map(|x| x.text.as_str()).collect();
    assert_eq!(herrscher, ["Graf Alt"]);
    assert!(a.beziehungen.iter().all(|b| b.ziel.kennung != "zwerg0001"), "die Beziehung beginnt erst 1211");

    let a = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1215", false, false).ansicht("burg00001", &einst).unwrap();
    assert_eq!(absatz_ids(&a), ["zt0002", "zt0003"], "1215: nur der zweite und der ohne Zeit");
    assert!(a.felder.iter().all(|f| f.kennung != "herrscher"), "1215 herrscht keiner der beiden");
    assert!(a.beziehungen.iter().any(|b| b.ziel.kennung == "zwerg0001" && !b.ausser_zeit));

    let a = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1211", false, false).ansicht("burg00001", &einst).unwrap();
    assert_eq!(absatz_ids(&a), ["zt0001", "zt0002", "zt0003"], "1211 gelten beide");
    let a = im_jahr(Wiki::neu(&v, &aufbau, &medien), "3. G6 1205", false, false).ansicht("burg00001", &einst).unwrap();
    assert_eq!(absatz_ids(&a), ["zt0001", "zt0003"], "auch ein Tag lässt sich wählen");

    // Blass statt ausgeblendet: alles da, das Unpassende mit Zeitangabe.
    let a = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1205", true, false).ansicht("burg00001", &einst).unwrap();
    assert_eq!(absatz_ids(&a), ["zt0001", "zt0002", "zt0003"]);
    let blass: Vec<_> = a.absaetze.iter().map(|x| x.ausser_zeit.clone()).collect();
    assert_eq!(blass, [None, Some("seit 1211 n.d.g.K".to_string()), None]);
    let werte = &a.felder.iter().find(|f| f.kennung == "herrscher").unwrap().werte;
    assert_eq!(werte.iter().map(|x| (x.text.as_str(), x.ausser_zeit)).collect::<Vec<_>>(), [("Graf Alt", false), ("Graf Neu", true)]);
    assert!(a.beziehungen.iter().any(|b| b.ziel.kennung == "zwerg0001" && b.ausser_zeit));

    // Ohne Wahl ist der Filter aus: alles wie vorher. Keine Datei hat sich geändert.
    let leer = zeitfilter::Weltwahl::default();
    let wieder = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&einst).mit_weltwahl(&leer, &einst).ansicht("burg00001", &einst).unwrap();
    assert_eq!(serde_json::to_value(&wieder).unwrap(), serde_json::to_value(&ohne).unwrap());
    assert_eq!(alle_dateien(ort.path()), vorher, "der Zeitfilter ändert keine Datei");
}

#[test]
fn artikel_ausserhalb_des_weltjahrs_tragen_einen_hinweis() {
    let (ort, v, aufbau) = zeitwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    let w = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1252", false, false);
    let hinweis = |k: &str| w.kurz(v.finde_str(k).unwrap()).zeithinweis;
    assert_eq!(hinweis("neust0001").as_deref(), Some("entstanden 1260 n.d.g.K"));
    assert_eq!(hinweis("zwergin01").as_deref(), Some("gestorben 1250 n.d.g.K"));
    assert_eq!(hinweis("burg00001"), None);
    assert_eq!(hinweis("rabe00001"), None, "zeitlos gilt in jedem Jahr");
    assert_eq!(w.ansicht("neust0001", &einst).unwrap().zeithinweis.as_deref(), Some("entstanden 1260 n.d.g.K"));
    let rabe = w.ansicht("rabe00001", &einst).unwrap();
    assert!(rabe.zeitlos && rabe.zeithinweis.is_none());
    assert_eq!(absatz_ids(&rabe), ["rb0001"], "auch sein Text bleibt ganz");

    // Blass bleibt der Artikel in der Liste stehen; mit „ausblenden“ fehlt er in Liste und Suche.
    let titel = |w: &Wiki| w.liste(&anfrage("welt", Some("Orte"))).kacheln.iter().map(|k| k.artikel.titel.clone()).collect::<Vec<_>>();
    assert!(titel(&w).contains(&"Neustadt".to_string()));
    let weg = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1252", false, true);
    let liste = titel(&weg);
    assert!(!liste.contains(&"Neustadt".to_string()) && liste.contains(&"Der Rabe".to_string()) && liste.contains(&"Burg".to_string()), "{liste:?}");
    assert_eq!(such(&w, "Neustadt"), ["Neustadt"]);
    assert!(such(&weg, "Neustadt").is_empty());
    assert_eq!(such(&weg, "Rabe"), ["Der Rabe"]);
}

#[test]
fn alter_stimmt_im_gewaehlten_jahr_auch_ueber_die_zeitenwende() {
    let (ort, mut v, aufbau) = kalenderwelt();
    let a = ort.path();
    // 20 erfundene Charaktere, geboren am 1. G1 der Jahre 15 v.d.g.K bis 5 n.d.g.K.
    let jahre: Vec<i32> = (-15..=5).filter(|j| *j != 0).collect();
    for (i, j) in jahre.iter().enumerate() {
        let id = format!("kind{i:05}");
        schreibe(a, &format!("Lebewesen/NPC/Kind{i}.md"), &artikel(&id, &format!("Kind {i}"), "lebewesen", "NPC", &format!("zeit:\n  von: \"{j}-01-01\"\n  kalender: grund0001\n"), ""));
    }
    v.aktualisiere().unwrap();
    let medien = a.join("medien");
    let einst = kalendereinst();
    let w = im_jahr(Wiki::neu(&v, &aufbau, &medien), "5", false, false);
    assert_eq!(jahre.len(), 20);
    for (i, j) in jahre.iter().enumerate() {
        let alter = w.ansicht(&format!("kind{i:05}"), &einst).unwrap().alter.unwrap_or_else(|| panic!("kein Alter, geboren {j}"));
        // Kein Jahr 0: Wer 1 v.d.g.K geboren ist, ist am Ende des Jahres 5 n.d.g.K fünf.
        let erwartet = i64::from(5 - j - i32::from(*j < 0));
        assert_eq!((alter.jahre, alter.beim_tod, alter.im_jahr.as_deref()), (erwartet, false, Some("5 n.d.g.K")), "geboren {j}");
    }
    // Wer erst später geboren wird, hat im Jahr noch kein Alter; wer davor starb, das beim Tod.
    let w = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1227", false, false);
    let zwerg = w.ansicht("zwerg0001", &einst).unwrap().alter.unwrap();
    assert_eq!((zwerg.jahre, zwerg.im_jahr.as_deref()), (439, Some("1227 n.d.g.K")));
    let zwergin = w.ansicht("zwergin01", &einst).unwrap().alter.unwrap();
    assert_eq!((zwergin.jahre, zwergin.beim_tod), (37, false), "1227 lebt sie noch");
    let w = im_jahr(Wiki::neu(&v, &aufbau, &medien), "1251", false, false);
    assert!(w.ansicht("zwergin01", &einst).unwrap().alter.unwrap().beim_tod);
    let w = im_jahr(Wiki::neu(&v, &aufbau, &medien), "700", false, false);
    assert!(w.ansicht("zwerg0001", &einst).unwrap().alter.is_none(), "700 ist der Zwerg noch nicht geboren");
}

// ---------- Schritt 6: Stammbaum nachbessern und Historikbäume ----------

#[test]
fn platzhalter_behaelt_seinen_rahmen_und_pfeile_folgen_den_personen() {
    use crate::artikel::kopf::{Baumperson, Baumverweis};
    let (_ort, b, mut v) = bereich_mit_welt();
    let mut aufbau = b.aufbau().unwrap();
    aufbau.kategorien.iter_mut().find(|k| k.kennung == "welt-zeit").unwrap().unter.push("Stammbäume".into());
    b.speichere_aufbau(&aufbau).unwrap();
    let medien = b.medien_ordner();
    v.aktualisiere().unwrap();
    let baum = Wiki::neu(&v, &aufbau, &medien).lege_stammbaum_an("Erster Baum", "gewoehnlich-gold", None).unwrap();
    let ziel = Wiki::neu(&v, &aufbau, &medien).lege_stammbaum_an("Zweiter Baum", "gewoehnlich-gold", None).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let mut roh = w.stammbaum(baum.als_str()).unwrap().roh;
    roh.personen.push(Baumperson { id: "berta0001".into(), name: None, sicht: None, rahmen: None, x: 0.0, y: 0.0 });
    roh.personen.push(Baumperson { id: "platz-1".into(), name: Some("Unbekannt".into()), sicht: None, rahmen: Some("kleiner-adel-rot".into()), x: 200.0, y: 0.0 });
    roh.weiter.push(Baumverweis { personen: vec!["berta0001".into(), "platz-1".into()], baum: ziel.clone() });
    roh.weiter.push(Baumverweis { personen: vec!["weg000001".into()], baum: ziel.clone() });
    roh.textgroesse = Some(900);
    w.speichere_stammbaum(baum.als_str(), roh).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let a = w.stammbaum(baum.als_str()).unwrap();
    assert_eq!(a.roh.weiter.len(), 1, "ein Pfeil zu Personen, die nicht im Baum stehen, fällt weg");
    assert_eq!(a.roh.textgroesse, Some(200), "die Schriftgröße bleibt zwischen 50 und 200 %");
    assert_eq!(a.verweise.len(), 1);
    assert_eq!((a.verweise[0].titel.as_str(), a.verweise[0].fehlt), ("Zweiter Baum", false));
    assert_eq!(a.baeume.iter().map(|b| b.titel.as_str()).collect::<Vec<_>>(), ["Zweiter Baum"], "Ziele sind die anderen Bäume");
    let platz = a.personen.iter().find(|p| p.id == "platz-1").unwrap();
    assert_eq!(platz.rahmen, "kleiner-adel-rot", "ein Platzhalter hat seinen eigenen Rahmen");

    // Umgewandelt behält er ihn als Rahmen des Artikels, und der Pfeil zeigt auf den neuen Artikel.
    let neu = w.wandle_platzhalter(baum.als_str(), "platz-1", "lebewesen", Some("NPC")).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let a = w.stammbaum(baum.als_str()).unwrap();
    let person = a.personen.iter().find(|p| p.id == neu.als_str()).unwrap();
    assert_eq!((person.rahmen.as_str(), person.eigener_rahmen.as_deref()), ("kleiner-adel-rot", Some("kleiner-adel-rot")));
    assert_eq!(a.roh.weiter[0].personen, ["berta0001".to_string(), neu.als_str().to_string()]);
    assert_eq!(v.lies(&neu).unwrap().kopf.rahmen.as_deref(), Some("kleiner-adel-rot"));

    // Wird der Zielbaum gelöscht, zeigt die Spielleitung einen blassen Pfeil.
    let pfad = v.datei(&ziel).unwrap().to_path_buf();
    fs::remove_file(pfad).unwrap();
    v.aktualisiere().unwrap();
    let a = Wiki::neu(&v, &aufbau, &medien).stammbaum(baum.als_str()).unwrap();
    assert!(a.verweise[0].fehlt);
}

fn historikwelt() -> (tempfile::TempDir, Verzeichnis, Aufbau) {
    let (ort, mut v, mut aufbau) = kalenderwelt();
    let a = ort.path();
    aufbau.kategorien.iter_mut().find(|k| k.kennung == "welt-zeit").unwrap().unter.push("Historikbäume".into());
    schreibe(a, "Voelker/Reich.md", &artikel("reich0001", "Altes Reich", "voelker", "Sterbliche", "zeit:\n  von: 788\n  bis: 1211\n  kalender: grund0001\n", ""));
    schreibe(a, "Voelker/Bund.md", &artikel("bund00001", "Neuer Bund", "voelker", "Sterbliche", "zeit:\n  von: 1211-02-03\n  kalender: grund0001\n", ""));
    schreibe(a, "Ereignisse/Krieg.md", &artikel("krieg0001", "Großer Krieg", "ereignisse", "", "zeit:\n  von: 1200\n  bis: 1205\n  kalender: grund0001\n", ""));
    schreibe(a, "Ereignisse/Fest.md", &artikel("fest00001", "Krönung", "ereignisse", "", "zeit:\n  von: 1210\n  kalender: grund0001\n", ""));
    schreibe(a, "Lebewesen/NPC/Kaiser.md", &artikel("kaiser001", "Kaiser", "lebewesen", "NPC", "bild: kaiser.png\nzeit:\n  von: 1150\n  bis: 1227\n  kalender: grund0001\n", ""));
    v.aktualisiere().unwrap();
    (ort, v, aufbau)
}

#[test]
fn ein_von_hand_angelegter_artikel_unter_historikbaeume_ist_ein_historikbaum() {
    // Schritt 10: Linus legte einen Artikel in „Historikbäume“ über „Neuer
    // Artikel“ an; ihm fehlte der Knopf „Historikbaum öffnen“.
    let (ort, mut v, aufbau) = historikwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    let k = schreiben::lege_an(&v, &aufbau, "Westküste", "welt-zeit", Some("Historikbäume"), None).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert!(w.ansicht(k.als_str(), &einst).unwrap().ist_historik, "der Knopf erscheint");
    let leer = w.historikbaum(k.als_str(), &einst).expect("er öffnet als leerer Historikbaum");
    assert!(leer.zeilen.is_empty());
    let mut baum = leer.roh.clone();
    baum.zeilen.push(crate::artikel::kopf::Historikzeile { id: "z1".into(), name: Some("Küste".into()), ..Default::default() });
    w.speichere_historikbaum(k.als_str(), baum).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(w.historikbaum(k.als_str(), &einst).unwrap().zeilen.len(), 1);
    // Ein gewöhnlicher Artikel bleibt, was er ist.
    assert!(!w.ansicht("reich0001", &einst).unwrap().ist_historik);
    assert!(w.historikbaum("reich0001", &einst).is_err());
}

#[test]
fn historikbaum_anlegen_zeigen_und_speichern() {
    let (ort, mut v, aufbau) = historikwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(w.historik_ort(), Some(("welt-zeit".into(), "Historikbäume".into())));
    let k = w.lege_historikbaum_an("Länder").unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert!(w.ansicht(k.als_str(), &einst).unwrap().ist_historik);
    let leer = w.historikbaum(k.als_str(), &einst).unwrap();
    assert!(leer.zeilen.is_empty() && leer.gegenwart.is_some());

    // Eine neue Zeile übernimmt die Zeit ihres Artikels: ganzes Jahr bis ganzes Jahr.
    let kal = w.kalender_von(Some(&Kennung::parse("grund0001").unwrap()), None).unwrap().clone();
    let reich = w.historikzeile("reich0001").unwrap();
    assert_eq!(reich.von, Some(kal.tageszahl_roh(788, 1, 1)));
    assert_eq!(reich.bis, Some(kal.tageszahl_roh(1212, 1, 1) - 1), "„bis 1211“ meint das Ende von 1211");
    let bund = w.historikzeile("bund00001").unwrap();
    let mut baum = leer.roh.clone();
    let mut provinz = crate::artikel::kopf::Historikzeile { id: "provinz".into(), name: Some("  Provinz  ".into()), unter: Some(reich.id.clone()), von: Some(500), bis: Some(100), ..Default::default() };
    provinz.eintraege = vec![Kennung::parse("krieg0001").unwrap(), Kennung::parse("krieg0001").unwrap()];
    let mut reich = reich;
    reich.eintraege = vec![Kennung::parse("kaiser001").unwrap(), Kennung::parse("fest00001").unwrap()];
    // Reihenfolge absichtlich durcheinander, dazu ein Ring und eine doppelte Kennung.
    let ring = crate::artikel::kopf::Historikzeile { id: "ring".into(), unter: Some("ring".into()), ..Default::default() };
    baum.zeilen = vec![provinz.clone(), bund.clone(), reich.clone(), ring, crate::artikel::kopf::Historikzeile { id: "provinz".into(), ..Default::default() }];
    w.speichere_historikbaum(k.als_str(), baum).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let h = w.historikbaum(k.als_str(), &einst).unwrap();
    let roh_provinz = h.roh.zeilen.iter().find(|z| z.id == "provinz").unwrap();
    assert_eq!(roh_provinz.name.as_deref(), Some("Provinz"));
    assert_eq!((roh_provinz.von, roh_provinz.bis), (Some(100), Some(500)), "vertauschte Zeiten werden getauscht");
    assert_eq!(roh_provinz.eintraege.len(), 1, "doppelte Zuordnungen fallen weg");
    assert_eq!(roh_provinz.unter.as_deref(), Some(reich.id.as_str()), "eine Oberzeile darf auch weiter unten stehen");
    assert_eq!(h.roh.zeilen.len(), 4, "doppelte Kennungen fallen weg");
    assert_eq!(h.roh.zeilen.iter().find(|z| z.id == "ring").unwrap().unter, None, "eine Zeile hängt nie unter sich selbst");

    // Unterzeilen erscheinen gleich unter ihrer Oberzeile.
    let mut baum = h.roh.clone();
    baum.zeilen.iter_mut().find(|z| z.id == "provinz").unwrap().unter = Some(reich.id.clone());
    let p = baum.zeilen.iter().position(|z| z.id == "provinz").unwrap();
    let provinz = baum.zeilen.remove(p);
    baum.zeilen.push(provinz);
    w.speichere_historikbaum(k.als_str(), baum).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let h = w.historikbaum(k.als_str(), &einst).unwrap();
    let reihe: Vec<(&str, usize)> = h.zeilen.iter().map(|z| (z.titel.as_str(), z.ebene)).collect();
    assert_eq!(reihe, [("Neuer Bund", 0), ("Altes Reich", 0), ("Provinz", 1), ("Ohne Namen", 0)]);
    let bund = &h.zeilen[0];
    assert!(bund.offen && bund.bis.is_none(), "ohne Ende läuft der Balken bis heute");
    assert!(bund.zeit_text.starts_with("seit 3. G2 1211"), "{}", bund.zeit_text);
    let reich = &h.zeilen[1];
    assert_eq!(reich.marken.iter().map(|m| m.art.as_str()).collect::<Vec<_>>(), ["geburt", "ereignis", "tod"]);
    assert!(reich.marken[0].bild.as_deref().is_some_and(|b| b.ends_with("kaiser.png")), "Geburt und Tod zeigen das Bild der Person");
    let krieg = &h.zeilen[2].marken[0];
    assert_eq!(krieg.art, "krieg", "„Krieg“ im Titel macht gekreuzte Schwerter");
    assert!(krieg.bis.is_some(), "ein Krieg mit Ende hat eine Dauer");
    assert!(h.von < reich.von.unwrap() && h.bis > h.gegenwart.unwrap());
    assert!(h.jahre.iter().any(|j| j.jahr == 1000));

    // Geburten und Tode lassen sich ausschalten.
    let mut baum = h.roh.clone();
    baum.lebensdaten_aus = true;
    w.speichere_historikbaum(k.als_str(), baum).unwrap();
    v.aktualisiere().unwrap();
    let h = Wiki::neu(&v, &aufbau, &medien).historikbaum(k.als_str(), &einst).unwrap();
    assert_eq!(h.zeilen[1].marken.iter().map(|m| m.art.as_str()).collect::<Vec<_>>(), ["ereignis"]);

    // Zeitangaben als Text im Kalender des Baums.
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(w.historik_tage(None, "1211", &einst).unwrap(), (kal.tageszahl_roh(1211, 1, 1), kal.tageszahl_roh(1212, 1, 1) - 1));
    assert!(w.historik_tage(None, "45. G1 1211", &einst).is_err());
}

/// Umbau in 0.4.4 (H2, H5, H10, H11): Reihen, Anfang und Ende des Strahls,
/// gelöschte Artikel. Ein Baum aus älteren Fassungen bleibt, wie er ist.
#[test]
fn historikbaum_mit_reihen_und_eigenem_zeitstrahl() {
    use crate::artikel::kopf::Historikzeile;
    let (ort, mut v, aufbau) = historikwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    schreibe(
        ort.path(),
        "Welt-Zeit/Alt.md",
        &artikel("althist01", "Alt", "welt-zeit", "Historikbäume", "historik:\n  zeilen:\n  - { id: a, name: A, von: 0, bis: 400 }\n  - { id: b, name: B, unter: c, von: 0, bis: 400 }\n  - { id: c, name: C, von: 0, bis: 400, farbe: rot }\n", ""),
    );
    v.aktualisiere().unwrap();
    let datei = v.datei(&Kennung::parse("althist01").unwrap()).unwrap().to_path_buf();
    let vorher = fs::read(&datei).unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let alt = w.historikbaum("althist01", &einst).unwrap();
    let reihen = |h: &super::historik::Historikansicht| h.zeilen.iter().map(|z| (z.id.clone(), z.reihe)).collect::<Vec<_>>();
    assert_eq!(reihen(&alt), [("a".into(), 0), ("c".into(), 1), ("b".into(), 2)], "ohne Reihe gilt die alte Reihenfolge");
    let balken = |id: &str| alt.zeilen.iter().find(|z| z.id == id).unwrap();
    assert_eq!((balken("b").unter.as_deref(), balken("b").ebene, balken("c").farbe.as_deref()), (Some("c"), 1, Some("rot")));
    assert!(alt.zeilen.iter().all(|z| (z.von, z.bis) == (Some(0), Some(400))));
    assert_eq!(fs::read(&datei).unwrap(), vorher, "Öffnen schreibt nichts");

    // Leer: 100 Jahre vor und nach der Gegenwart, dann die eingetragenen Jahre.
    let k = w.lege_historikbaum_an("Reihen").unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let leer = w.historikbaum(k.als_str(), &einst).unwrap();
    let heute = leer.gegenwart.unwrap();
    assert_eq!((leer.von, leer.bis), (heute - 100 * leer.jahreslaenge, heute + 100 * leer.jahreslaenge));
    assert!(leer.anfang_text.is_none());
    let mut baum = leer.roh.clone();
    let (anfang, _) = w.historik_tage(None, "900", &einst).unwrap();
    let (_, ende) = w.historik_tage(None, "1100", &einst).unwrap();
    (baum.anfang, baum.ende) = (Some(anfang), Some(ende));
    let reich = |id: &str, von: &str, bis: &str| {
        let t = |x: &str| w.historik_tage(None, x, &einst).unwrap();
        Historikzeile { id: id.into(), artikel: Some(Kennung::parse("reich0001").unwrap()), von: Some(t(von).0), bis: Some(t(bis).1), reihe: Some(3), ..Default::default() }
    };
    baum.zeilen = vec![reich("erst", "910", "950"), reich("neu", "1000", "1050"), Historikzeile { id: "ohne".into(), name: Some("Ohne Reihe".into()), eintraege: vec![Kennung::parse("fest00001").unwrap()], ..Default::default() }];
    w.speichere_historikbaum(k.als_str(), baum.clone()).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let h = w.historikbaum(k.als_str(), &einst).unwrap();
    assert_eq!(reihen(&h), [("erst".into(), 3), ("neu".into(), 3), ("ohne".into(), 4)], "derselbe Artikel zweimal in einer Reihe");
    assert_eq!(h.zeilen[2].eintraege[0].titel, "Krönung");
    assert_eq!((h.von, h.anfang_text.is_some(), h.ende_text.is_some()), (anfang, true, true));
    // Der angezeigte Text lässt sich wieder eintragen und meint dasselbe Jahr.
    assert_eq!(w.historik_tage(None, h.anfang_text.as_deref().unwrap(), &einst).unwrap().0, anfang);
    assert_eq!(w.historik_tage(None, h.ende_text.as_deref().unwrap(), &einst).unwrap().1, ende);
    (baum.anfang, baum.ende) = (Some(ende), Some(anfang));
    assert!(w.speichere_historikbaum(k.als_str(), baum).is_err(), "das Ende liegt nie vor dem Anfang");

    // Endgültig gelöscht: Der Balken behält den Namen. War der Artikel
    // geheim, bleibt auch der Balken geheim.
    let mut reich = v.lies(&Kennung::parse("reich0001").unwrap()).unwrap();
    reich.kopf.sicht = crate::sicht::Sicht::Spielleiter;
    fs::remove_file(v.datei(&reich.kopf.id).unwrap()).unwrap();
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    assert_eq!(w.balken_ohne_artikel(&reich).unwrap(), 1);
    v.aktualisiere().unwrap();
    let h = Wiki::neu(&v, &aufbau, &medien).historikbaum(k.als_str(), &einst).unwrap();
    assert!(h.zeilen[..2].iter().all(|z| z.titel == "Altes Reich" && z.artikel.is_none() && !z.fehlt && z.nur_spielleitung));
}

/// H11: Weder der Balken noch die Lücke, die er ließe, noch die gespeicherte
/// Reihe verraten Spielern einen geheimen Balken.
#[test]
fn spieler_sehen_keine_leeren_reihen() {
    let (ort, mut v, aufbau) = historikwelt();
    schreibe(
        ort.path(),
        "Welt-Zeit/Luecke.md",
        &artikel("luecke001", "Lücke", "welt-zeit", "Historikbäume", "historik:\n  zeilen:\n  - { id: a, name: A, von: 0, bis: 400, reihe: 1 }\n  - { id: g, name: G, von: 0, bis: 400, reihe: 2, sicht: spielleiter }\n  - { id: b, name: B, von: 0, bis: 100, reihe: 5 }\n  - { id: c, name: C, von: 200, bis: 400, reihe: 5 }\n", ""),
    );
    v.aktualisiere().unwrap();
    let anna = crate::sicht::Betrachter::Spieler { konto: Kennung::parse("annaanna").unwrap(), gruppen: vec![] };
    let sicht = v.fuer(&anna);
    let h = Wiki::neu(&sicht, &aufbau, &ort.path().join("medien")).historikbaum("luecke001", &kalendereinst()).unwrap();
    assert_eq!(h.zeilen.iter().map(|z| (z.id.as_str(), z.reihe)).collect::<Vec<_>>(), [("a", 0), ("b", 1), ("c", 1)]);
    assert_eq!(h.roh.zeilen.iter().map(|z| z.reihe).collect::<Vec<_>>(), [Some(0), Some(1), Some(1)]);
}

#[test]
fn die_gemerkte_startansicht_bleibt_je_baum_und_verraet_spielern_nichts() {
    use crate::artikel::kopf::Startansicht;
    let (ort, mut v, aufbau) = historikwelt();
    schreibe(
        ort.path(),
        "Welt-Zeit/Luecke.md",
        &artikel("luecke001", "Lücke", "welt-zeit", "Historikbäume", "historik:\n  zeilen:\n  - { id: g, name: G, von: 0, bis: 400, reihe: 0, sicht: spielleiter }\n  - { id: h, name: H, von: 0, bis: 400, reihe: 1, sicht: spielleiter }\n  - { id: a, name: A, von: 0, bis: 400, reihe: 2 }\n  - { id: b, name: B, von: 0, bis: 400, reihe: 3 }\n", ""),
    );
    v.aktualisiere().unwrap();
    let medien = ort.path().join("medien");
    let k = Kennung::parse("luecke001").unwrap();
    let start = Startansicht { x: 200.5, y: 3.25, zoom: 12.5 };
    let w = Wiki::neu(&v, &aufbau, &medien);
    let mut baum = w.historikbaum("luecke001", &kalendereinst()).unwrap().roh;
    assert_eq!(baum.start, None, "ohne eigene Einstellung bleibt es dabei");
    baum.start = Some(start);
    w.speichere_historikbaum("luecke001", baum.clone()).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.lies(&k).unwrap().kopf.historik.unwrap().start, Some(start), "steht so in der Datei");
    let anna = crate::sicht::Betrachter::Spieler { konto: Kennung::parse("annaanna").unwrap(), gruppen: vec![] };
    let gefiltert = v.fuer(&anna).lies(&k).unwrap().kopf.historik.unwrap().start.unwrap();
    assert_eq!((gefiltert.x, gefiltert.zoom), (200.5, 12.5), "Spieler öffnen den Baum genauso");
    assert_eq!(gefiltert.y, 1.0, "die beiden geheimen Reihen zählen nicht mit");
    // Unsinn kommt nicht in die Datei, Entfernen räumt die Angabe weg.
    let w = Wiki::neu(&v, &aufbau, &medien);
    baum.start = Some(Startansicht { zoom: 0.0, ..start });
    w.speichere_historikbaum("luecke001", baum).unwrap();
    v.aktualisiere().unwrap();
    assert!(!std::fs::read_to_string(v.datei(&k).unwrap()).unwrap().contains("start:"));
}

#[test]
fn artikelzeit_aus_dem_balken_behaelt_die_genauigkeit_und_laesst_sich_zuruecknehmen() {
    let (ort, mut v, aufbau) = historikwelt();
    let medien = ort.path().join("medien");
    let w = Wiki::neu(&v, &aufbau, &medien);
    let kal = w.kalender_von(Some(&Kennung::parse("grund0001").unwrap()), None).unwrap().clone();
    let vorher = v.lies(&Kennung::parse("reich0001").unwrap()).unwrap().kopf.zeit;
    // Der Balken wanderte um zehn Jahre und ein paar Tage.
    let alt = w.setze_artikelzeit_aus_tagen("reich0001", Some(kal.tageszahl_roh(798, 2, 7)), Some(kal.tageszahl_roh(1221, 5, 3))).unwrap();
    v.aktualisiere().unwrap();
    let zeit = v.lies(&Kennung::parse("reich0001").unwrap()).unwrap().kopf.zeit.unwrap();
    assert_eq!(zeit.von.unwrap(), Weltdatum::jahr(798), "stand dort nur ein Jahr, steht dort wieder nur ein Jahr");
    assert_eq!(zeit.bis.unwrap(), Weltdatum::jahr(1221));
    assert_eq!(zeit.kalender.as_ref().map(Kennung::als_str), Some("grund0001"));
    // Ein Datum mit Tag bleibt eines mit Tag.
    let w = Wiki::neu(&v, &aufbau, &medien);
    w.setze_artikelzeit_aus_tagen("bund00001", Some(kal.tageszahl_roh(1212, 4, 9)), None).unwrap();
    v.aktualisiere().unwrap();
    let bund = v.lies(&Kennung::parse("bund00001").unwrap()).unwrap().kopf.zeit.unwrap();
    assert_eq!(bund.von.unwrap(), Weltdatum::tag(1212, 4, 9));
    // Zurück: Die alte Zeit steht wieder genau so da.
    assert_eq!(alt, vorher);
    let w = Wiki::neu(&v, &aufbau, &medien);
    w.setze_artikelzeit("reich0001", alt).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.lies(&Kennung::parse("reich0001").unwrap()).unwrap().kopf.zeit, vorher);
}

// ---------- Freigaben je Spieler und Gruppe (Schritt 9) ----------

#[test]
fn freigaben_je_spieler_und_gruppe() {
    use crate::sicht::{Betrachter, Freigabe};
    let (ort, mut v, aufbau) = codewortwelt();
    let medien = ort.path().join("medien");
    let einst = kalendereinst();
    let anna = Kennung::parse("annaanna").unwrap();
    let ben = Kennung::parse("benbenben").unwrap();
    let runde = Kennung::parse("runde0001").unwrap();
    let als = |konto: &Kennung, gruppen: Vec<Kennung>| Betrachter::Spieler { konto: konto.clone(), gruppen };
    let datei = ort.path().join("Lebewesen/NPC/Berta.md");
    let text_vorher = Artikel::lies_datei(&datei).unwrap().absaetze.iter().map(|a| a.text.clone()).collect::<Vec<_>>();

    // Berta wird geheim, aber für Anna freigegeben; ihr letzter Absatz ist
    // geheim und für die Gruppe „Runde“ freigegeben.
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    e.nur_spielleitung = true;
    e.freigabe = Some(Freigabe { spieler: vec![anna.clone()], gruppen: vec![runde.clone()] });
    e.absaetze[3].nur_spielleitung = true;
    e.absaetze[3].freigabe = Some(Freigabe { spieler: vec![], gruppen: vec![runde.clone()] });
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    v.aktualisiere().unwrap();

    let a = Artikel::lies_datei(&datei).unwrap();
    assert_eq!(a.kopf.sicht, Sicht::Auswahl { spieler: vec![anna.clone()], gruppen: vec![runde.clone()] });
    assert_eq!(a.absaetze.iter().map(|a| a.text.clone()).collect::<Vec<_>>(), text_vorher, "eine Freigabe ändert keinen Text");
    // Der Editor zeigt die Freigabe wieder an.
    let e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    assert!(e.nur_spielleitung);
    assert_eq!(e.freigabe.as_ref().map(|f| f.spieler.clone()), Some(vec![anna.clone()]));
    assert_eq!(e.absaetze[3].freigabe.as_ref().map(|f| f.gruppen.clone()), Some(vec![runde.clone()]));

    let erster = "sie lebt in".to_string();
    assert!(text_vorher[3].to_lowercase().starts_with(&erster));
    let sieht = |b: &Betrachter| {
        let sicht = v.fuer(b);
        let w = Wiki::neu(&sicht, &aufbau, &medien).mit_einstellungen(&einst);
        w.ansicht("berta0001", &einst).ok().map(|x| x.absaetze.iter().map(|a| a.html.to_lowercase()).collect::<String>())
    };
    // Anna sieht Berta, aber nicht den Absatz der Runde.
    let fuer_anna = sieht(&als(&anna, vec![])).expect("Anna sieht den für sie freigegebenen Artikel");
    assert!(!fuer_anna.contains(&erster), "der Absatz gehört nur der Runde");
    // Ben sieht Berta nicht, außer er ist in der Runde; dann auch den Absatz.
    assert!(sieht(&als(&ben, vec![])).is_none(), "ein Artikel für A erscheint nicht bei B");
    let fuer_ben = sieht(&als(&ben, vec![runde.clone()])).expect("in der Gruppe sieht Ben, was der Gruppe gehört");
    assert!(fuer_ben.contains(&erster));
    // In der Fassung eines Spielers verrät nichts, wer sonst noch etwas sieht.
    let sicht = v.fuer(&als(&ben, vec![runde.clone()]));
    let roh = sicht.lies(&Kennung::parse("berta0001").unwrap()).unwrap().schreibe().unwrap();
    assert!(!roh.contains("annaanna") && !roh.contains("runde0001"), "{roh}");
    assert!(!sicht.finde_str("berta0001").unwrap().nur_spielleitung, "für den Spieler ist es kein Geheimnis");

    // „Was sieht …“: die Übersicht der Spielleitung je Spieler und Gruppe.
    let eintrag = |b: &Betrachter| v.freigaben_fuer(b).into_iter().find(|e| e.kennung.als_str() == "berta0001");
    let fuer_anna = eintrag(&als(&anna, vec![])).expect("Anna ist Berta freigegeben");
    assert!(fuer_anna.artikel && fuer_anna.absaetze == 0, "{fuer_anna:?}");
    let fuer_runde = eintrag(&als(&ben, vec![runde.clone()])).expect("der Runde ist Berta freigegeben");
    assert!(fuer_runde.artikel && fuer_runde.absaetze == 1, "{fuer_runde:?}");
    assert!(eintrag(&als(&ben, vec![])).is_none(), "Ben allein ist nichts freigegeben");
    assert!(v.freigaben_fuer(&als(&ben, vec![])).iter().all(|e| !e.titel.to_lowercase().contains("xylofant")), "nichts Geheimes ohne Freigabe");

    // „Für alle“ hebt die Freigabe auf; „Nur Spielleitung“ ohne Auswahl auch.
    let mut e = Wiki::neu(&v, &aufbau, &medien).entwurf("berta0001").unwrap();
    e.freigabe = Some(Freigabe::default());
    Wiki::neu(&v, &aufbau, &medien).speichere(&e, false).unwrap();
    assert_eq!(Artikel::lies_datei(&datei).unwrap().kopf.sicht, Sicht::Spielleiter);
}

#[test]
fn geheime_monde_und_feste_fuer_einzelne_spieler() {
    let (ort, mut v, _aufbau) = codewortwelt();
    let grund = ort.path().join("Welt-Zeit/Kalender/Grund.md");
    let text = fs::read_to_string(&grund)
        .unwrap()
        .replace("{ name: Xylofantmond, zyklus: 3, nur_spielleitung: true }", "{ name: Xylofantmond, zyklus: 3, nur_spielleitung: true, freigabe: { spieler: [annaanna] } }")
        .replace("{ name: Xylofantfest, monat: 1, tag: 2, nur_spielleitung: true }", "{ name: Xylofantfest, monat: 1, tag: 2, nur_spielleitung: true, freigabe: { gruppen: [runde0001] } }");
    fs::write(&grund, text).unwrap();
    v.aktualisiere().unwrap();
    let kalender = |b: &crate::sicht::Betrachter| {
        let sicht = v.fuer(b);
        let e = sicht.eintraege().find(|e| e.titel.to_lowercase().contains("grund")).map(|e| e.kennung.clone()).unwrap();
        sicht.lies(&e).unwrap().schreibe().unwrap().to_lowercase()
    };
    let anna = crate::sicht::Betrachter::Spieler { konto: Kennung::parse("annaanna").unwrap(), gruppen: vec![] };
    let runde = crate::sicht::Betrachter::Spieler { konto: Kennung::parse("benbenben").unwrap(), gruppen: vec![Kennung::parse("runde0001").unwrap()] };
    let k = kalender(&anna);
    assert!(k.contains("xylofantmond") && !k.contains("xylofantfest"), "{k}");
    assert!(!k.contains("nur_spielleitung") && !k.contains("annaanna"), "die Freigabe selbst verrät nichts: {k}");
    let k = kalender(&runde);
    assert!(!k.contains("xylofantmond") && k.contains("xylofantfest"), "{k}");
}

/// 0.4.8: Schlagworte beachten, was für wen sichtbar ist.
#[test]
fn schlagworte_beachten_die_sicht() {
    use crate::sicht::Betrachter;
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    let geheim = |id: &str, titel: &str| artikel(id, titel, "lebewesen", "NPC", "", "Streng geheim.").replace("sicht: alle", "sicht: spielleiter");
    let ort_npc = |n: &str| format!("Lebewesen/NPC/{n}.md");
    schreibe(ort.path(), &ort_npc("Geheim"), &geheim("geheim001", "Drachenkult"));
    schreibe(ort.path(), &ort_npc("Volk"), &geheim("geheim002", "Nebelvolk"));
    schreibe(ort.path(), &ort_npc("Offen"), &artikel("offen0001", "Schenke", "lebewesen", "NPC", "felder:\n  volk:\n  - geheim002\n", "Hier trifft sich [eine Runde](artikel:geheim001) am Abend."));
    // Ein alter Stand, einer mit selbst festgelegten Worten, einer nennt den Namen offen.
    schreibe(ort.path(), &ort_npc("Alt"), &artikel("altalt001", "Altar", "lebewesen", "NPC", "schlagworte: [Drachenkult, Stein]\n", "Ein Stein."));
    schreibe(ort.path(), &ort_npc("Fest"), &artikel("festfest1", "Kerker", "lebewesen", "NPC", "schlagworte: [Drachenkult]\nschlagworte_fest: true\n", "Dunkel."));
    schreibe(ort.path(), &ort_npc("Nennt"), &artikel("nennt0001", "Markt", "lebewesen", "NPC", "schlagworte: [Drachenkult]\n", "Man flüstert vom Drachenkult."));
    schreibe(ort.path(), &ort_npc("Daten"), &artikel("daten0001", "Turm", "lebewesen", "NPC", "schlagworte: [Drachenkult, abgeschlossen]\nschlagworte_fest: true\n", "Hoch."));
    // Gleichnamig: offen im Feld ist offen, „graben“ ist aber kein „Rabe“.
    schreibe(ort.path(), &ort_npc("Magier"), &geheim("geheim003", "Magier"));
    schreibe(ort.path(), &ort_npc("Rabe"), &geheim("geheim004", "Rabe"));
    schreibe(ort.path(), &ort_npc("Feld"), &artikel("feld00001", "Hof", "lebewesen", "NPC", "schlagworte: [Magier, Rabe]\nfelder:\n  beruf: Magier\n", "Sie graben tief."));
    // In einem offenen Artikel aufgegangen, die Verbindung ist geheim.
    schreibe(ort.path(), &ort_npc("Leandro"), &artikel("leandro01", "Leandro", "lebewesen", "NPC", "frueher:\n- kennung: maske0001\n  titel: Der Maskierte\n  sicht: spielleiter\n", "Ein Händler."));
    schreibe(ort.path(), &ort_npc("Gasse"), &artikel("gasse0001", "Gasse", "lebewesen", "NPC", "felder:\n  volk:\n  - maske0001\n", "Hier wartet [jemand](artikel:maske0001)."));
    v.aktualisiere().unwrap();
    let worte = |v: &Verzeichnis, k: &str| v.fuer(&Betrachter::Zuschauer).lies(&Kennung::parse(k).unwrap()).unwrap().kopf.schlagworte;
    assert_eq!(worte(&v, "altalt001"), ["Stein"], "auch ohne neues Erzeugen");
    assert_eq!(worte(&v, "festfest1"), ["Drachenkult"], "selbst festgelegte bleiben");
    assert_eq!(worte(&v, "nennt0001"), ["Drachenkult"], "steht ohnehin offen da");
    assert_eq!(worte(&v, "daten0001"), ["abgeschlossen"], "beim Einlesen festgeschrieben");
    assert_eq!(worte(&v, "feld00001"), ["Magier"]);

    Wiki::neu(&v, &aufbau, &medien).erzeuge_schlagworte().unwrap();
    v.aktualisiere().unwrap();
    let roh = |k: &str| v.lies(&Kennung::parse(k).unwrap()).unwrap().kopf.schlagworte;
    for k in ["offen0001", "altalt001"] {
        assert!(!roh(k).iter().any(|w| w == "Drachenkult" || w == "Nebelvolk"), "{k}: {:?}", roh(k));
    }
    assert!(roh("offen0001").contains(&"Runde".to_string()));
    assert!(!roh("gasse0001").iter().any(|w| w == "Leandro"), "{:?}", roh("gasse0001"));
    assert_eq!(roh("festfest1"), ["Drachenkult"]);
}

/// Fließtext (0.6.5): Die Angabe bleibt erhalten, Überschriften im Block
/// stehen im Inhaltsverzeichnis, und ohne die Angabe steht nichts Neues da.
#[test]
fn ein_fliesstext_bleibt_ein_block_mit_inhaltsverzeichnis() {
    let ort = tempfile::tempdir().unwrap();
    let text = "Anfang\\\n\\\n## Beet\nErde";
    schreibe(ort.path(), "Welt/Fluss.md", &artikel("fluss0001", "Flusslauf", "welt", "Orte", "fliesstext: true\n", text));
    schreibe(ort.path(), "Welt/Alt.md", &artikel("altes0001", "Altlauf", "welt", "Orte", "", text));
    let mut v = Verzeichnis::neu(ort.path());
    v.aktualisiere().unwrap();
    let aufbau = crate::aufbau::Aufbau::default();
    let w = Wiki::neu(&v, &aufbau, ort.path());
    let ansicht = |k: &str| w.ansicht(k, &Wikieinstellungen::default()).unwrap();
    let a = ansicht("fluss0001");
    assert_eq!((a.absaetze.len(), a.inhalt.iter().map(|u| u.text.as_str()).collect::<Vec<_>>()), (1, vec!["Beet"]));
    assert!(ansicht("altes0001").inhalt.is_empty());
    let k = Kennung::parse("fluss0001").unwrap();
    assert!(v.lies(&k).unwrap().schreibe().unwrap().contains("fliesstext: true"));
}

/// „Fertig“ (0.6.10): Der Wechsel in den Quelltext rechnet nur. Schlösser und
/// Absätze, die erst im Entwurf stehen, gelten danach trotzdem.
#[test]
fn probieren_schreibt_nichts_und_behaelt_schloesser_aus_dem_entwurf() {
    let (ort, mut v, aufbau) = welt();
    let medien = ort.path().join("medien");
    schreibe(ort.path(), "Welt/Orte/Burg.md", &artikel("burg00001", "Burg", "welt", "Orte", "", "<!--^ab0001-->\nOffen.\n\n<!--^ab0002-->\nWird geheim."));
    v.aktualisiere().unwrap();
    let datei = v.datei(&Kennung::parse("burg00001").unwrap()).unwrap();
    let vorher = std::fs::read(&datei).unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let mut e = w.entwurf("burg00001").unwrap();
    e.absaetze[1].nur_spielleitung = true;
    e.absaetze.push(Absatzeingabe { id: None, text: "Neu und geheim.".into(), nur_spielleitung: true, ..e.absaetze[0].clone() });
    let probe = w.probiere(&e).unwrap();
    assert_eq!(probe.absaetze.iter().map(|a| a.nur_spielleitung).collect::<Vec<_>>(), [false, true, true]);
    assert!(probe.absaetze.iter().all(|a| a.id.is_some()), "jeder Absatz hat eine ID");
    assert_eq!(probe.basis, e.basis);

    // Im Quelltext weitergeschrieben, dann zurück und schließlich gespeichert.
    e.quelltext = Some("Offen und länger.\n\nWird geheim.\n\nNeu und geheim.".into());
    e.vor_quelltext = Some(probe.absaetze.clone());
    let zurueck = w.probiere(&e).unwrap();
    assert_eq!(zurueck.absaetze.iter().map(|a| (a.id.clone(), a.nur_spielleitung)).collect::<Vec<_>>(), probe.absaetze.iter().map(|a| (a.id.clone(), a.nur_spielleitung)).collect::<Vec<_>>());
    assert_eq!(std::fs::read(&datei).unwrap(), vorher, "bis „Fertig“ steht nichts in der Datei");
    w.speichere(&e, false).unwrap();
    let jetzt = w.entwurf("burg00001").unwrap();
    assert_eq!(jetzt.absaetze.iter().map(|a| a.nur_spielleitung).collect::<Vec<_>>(), [false, true, true]);
}

/// 0.6.11: Rückgängig nimmt alle Verweise eines Absatzes zurück, auch nach
/// Umlauten und bei mehreren im selben Absatz, Zeichen für Zeichen. Ein
/// Absatz, den inzwischen jemand geändert hat, bleibt, wie er ist.
#[test]
fn verweise_gehen_absatzweise_zurueck_und_wieder_vor() {
    use super::verlinkung::{Setzung, entlinke, verlinke_mit_wechsel, wechsle_absaetze};
    let (ort, mut v, _aufbau) = welt_mit_namen();
    let text = "Äbtissin Öda grüßt Kurt, und Kurt grüßt Ärger. Später kommt Kurt.";
    schreibe(ort.path(), "Lebewesen/Sonstiges/Ida.md", &artikel("ida000001", "Ida", "lebewesen", "Sonstiges", "", text));
    v.aktualisiere().unwrap();
    let datei = ort.path().join("Lebewesen/Sonstiges/Ida.md");
    let stellen: Vec<usize> = text.match_indices("Kurt").map(|(i, _)| i).collect();
    assert_eq!(stellen.len(), 3);
    let setzungen: Vec<Setzung> = stellen.iter().map(|i| Setzung { artikel: "ida000001".into(), absatz: 0, start: *i, ende: i + 4, text: "Kurt".into(), ziel: "kurt00001".into() }).collect();
    let steht = |teil: &str| fs::read_to_string(&datei).unwrap().contains(teil);
    let verlinkt = "Äbtissin Öda grüßt [Kurt](artikel:kurt00001), und [Kurt](artikel:kurt00001) grüßt Ärger. Später kommt [Kurt](artikel:kurt00001).";

    let g = verlinke_mit_wechsel(&v, &setzungen).unwrap();
    assert_eq!((g.anzahl, g.wechsel.len(), g.wechsel[0].stellen), (3, 1, 3));
    assert_eq!((g.wechsel[0].vorher.as_str(), g.wechsel[0].nachher.as_str()), (text, verlinkt));
    assert!(steht(verlinkt));
    // Der alte Weg stolperte über die Umlaute: Die alte Stelle lag mitten in einem Zeichen.
    assert_eq!(entlinke(&v, &setzungen).unwrap(), 3);
    assert!(steht(text) && !steht("](artikel:"));

    verlinke_mit_wechsel(&v, &setzungen).unwrap();
    let z = wechsle_absaetze(&v, &g.wechsel, true).unwrap();
    assert_eq!((z.stellen, z.ausgelassen), (3, 0));
    assert!(steht(text) && !steht("](artikel:"), "Zeichen für Zeichen wie vorher");
    assert_eq!(wechsle_absaetze(&v, &g.wechsel, true).unwrap().ausgelassen, 0, "schon zurückgenommen ist nichts ausgelassen");
    let w = wechsle_absaetze(&v, &g.wechsel, false).unwrap();
    assert_eq!((w.stellen, w.ausgelassen), (3, 0));
    assert!(steht(verlinkt));

    // Inzwischen geändert: Der Absatz bleibt, und die App erfährt, wie viele Stellen das waren.
    let geaendert = fs::read_to_string(&datei).unwrap().replace("Später kommt", "Viel später kommt");
    fs::write(&datei, &geaendert).unwrap();
    for zurueck in [true, false] {
        let e = wechsle_absaetze(&v, &g.wechsel, zurueck).unwrap();
        assert_eq!((e.stellen, e.ausgelassen), (0, 3), "zurück: {zurueck}");
        assert_eq!(fs::read_to_string(&datei).unwrap(), geaendert);
    }
}

/// Ein Monatsname in einem Datum ist kein Anlass für einen Verweis (0.6.12).
#[test]
fn daten_im_text_werden_nicht_verlinkt() {
    let (ort, mut v, aufbau) = kalenderwelt();
    schreibe(ort.path(), "Welt-Zeit/Blüte.md", &artikel("bluete001", "Blüte", "welt-zeit", "", "", ""));
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, Path::new("M"));
    let leer = crate::wiki::verlinkung::Verlinkung::default();
    let was = |text: &str| wiki.vorschlaege(&leer, None, &[text.to_string()]).vorschlaege.iter().map(|x| text[x.start..x.ende].to_string()).collect::<Vec<_>>();
    for datum in ["Am 1. Blüte zog er los.", "Am 1.Blüte zog er los.", "Vom 3. bis 5. Blüte regnete es.", "Seit Blüte 788 steht der Turm.", "Am 12.  Blüte 788 war Markt."] {
        assert!(was(datum).is_empty(), "{datum}");
    }
    assert_eq!(was("In der Blüte beginnt die Ernte."), ["Blüte"]);
    assert_eq!(was("Am 1. Blüte zog er los. In der Blüte beginnt die Ernte."), ["Blüte"], "ein Datum davor zählt nicht als erste Nennung");
    assert_eq!(was("Die Blüte. 12 Tage später kam Frost."), ["Blüte"], "ein Satzende ist kein Datum");
    // Im ganzen Wiki gilt dasselbe.
    schreibe(ort.path(), "Ereignisse/Markt.md", &artikel("markt0001", "Markt", "ereignisse", "", "", "Am 1. Blüte war Markt.\n\nIn der Blüte ist es warm."));
    v.aktualisiere().unwrap();
    let wiki = Wiki::neu(&v, &aufbau, Path::new("M"));
    let alle = wiki.unverlinkte(&leer);
    let bluete: Vec<_> = alle.iter().filter(|e| e.name == "Blüte").collect();
    assert_eq!(bluete.iter().map(|e| e.stellen.len()).sum::<usize>(), 1);
}
