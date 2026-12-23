//! Ein einzelner Absatz als Ziel einer Änderung durch die KI: woran die App
//! erkennt, dass er noch derselbe ist, und welcher neue Text erlaubt ist.
//!
//! Text wird hier nur mit `str::get` und `find` geschnitten, nie mit festen
//! Stellen: Ein Schnitt mitten in einem Umlaut stürzte ab.

use jiff::Timestamp;

use super::listen::ist_liste;
use super::verzeichnis::Verzeichnis;
use crate::ablage;
use crate::archiv::pruefwert;
use crate::artikel::{Absatz, Artikel, kopf, text};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::ki::{abgewiesen, schutz::ist_unsichtbar};

fn als_hex(bytes: &[u8]) -> String {
    format!("{:016x}", pruefwert(bytes))
}

/// Fingerabdruck eines Absatzes aus Text und Sichtbarkeit. Wird der Absatz
/// oder sein Artikel geheim oder offen, ändert er sich.
pub fn abdruck(artikel: &Artikel, absatz: &Absatz) -> String {
    let sicht = absatz.id.as_ref().and_then(|id| artikel.kopf.absaetze.get(id)).and_then(|a| a.sicht.as_ref());
    als_hex(serde_json::json!([absatz.text, sicht, artikel.kopf.sicht]).to_string().as_bytes())
}

/// Fingerabdruck des ganzen Artikels, ohne was sich beim Speichern von
/// selbst ändert. Dazu gehört die Kennung, die ein Absatz dabei erst bekommt:
/// Sie zählt nur, wenn Angaben an ihr hängen. Angaben zu Absätzen, die es
/// nicht mehr gibt, zählen nicht, denn [`Artikel::raeume_auf`] entfernt sie.
///
/// Der Wert steht in gespeicherten Berichten. Wer die Berechnung ändert, lässt
/// die App zu jedem alten Bericht einmal nachfragen.
pub fn fassung(artikel: &Artikel) -> Ergebnis<String> {
    let mut a = artikel.clone();
    a.kopf.erstellt = Timestamp::UNIX_EPOCH;
    a.kopf.geaendert = Timestamp::UNIX_EPOCH;
    a.kopf.inhalt_geaendert = None;
    a.kopf.schlagworte.clear();
    a.kopf.absaetze.retain(|id, angaben| !angaben.ist_leer() && a.absaetze.iter().any(|x| x.id.as_ref() == Some(id)));
    for absatz in &mut a.absaetze {
        absatz.id = absatz.id.take().filter(|id| a.kopf.absaetze.contains_key(id));
    }
    Ok(als_hex(a.schreibe()?.as_bytes()))
}

/// Prüft den neuen Text eines Absatzes und bringt ihn in Form. Er muss genau
/// ein Absatz bleiben: Ein zweiter hätte keine Kennung und wäre damit offen.
/// Unsichtbare Zeichen und solche, die die Schreibrichtung umdrehen, fallen
/// weg, wenn `alt` sie nicht schon hat: Niemand sähe, was er da annimmt.
pub fn pruefe_neuen_text(alt: &str, neu: &str) -> Ergebnis<String> {
    let neu = neu.replace("\r\n", "\n").replace('\r', "\n");
    let neu: String = neu.chars().filter_map(|c| if alt.contains(c) { Some(c) } else if ist_unsichtbar(c) { None } else if ist_fremder_umbruch(c) { Some(' ') } else { Some(c) }).collect();
    let neu = neu.trim_end().to_string();
    if neu.trim().is_empty() {
        return Err(abgewiesen("Der neue Text ist leer."));
    }
    if neu.contains("<!--") {
        return Err(abgewiesen("Der neue Text enthält eine unsichtbare Marke."));
    }
    if neu.lines().any(|z| z.trim().is_empty()) {
        return Err(abgewiesen("Der neue Text muss ein einziger Absatz bleiben, ohne Leerzeile."));
    }
    // Steht dahinter kein eigener Absatz mehr, ist ein Codeblock offen geblieben.
    let probe = text::zerlege(&format!("{neu}\n\nx"));
    if !matches!(&probe[..], [erster, letzter] if erster.text == neu && letzter.text == "x") {
        return Err(abgewiesen("Der neue Text lässt einen Codeblock offen."));
    }
    if neu.contains("kaiserreich-liste") || neu.split_inclusive('\n').scan(0, |von, z| Some(neu.get(std::mem::replace(von, *von + z.len())..).unwrap_or_default())).any(ist_liste) {
        return Err(abgewiesen("Der neue Text enthält eine eingebettete Liste."));
    }
    let bekannt = bilder(alt);
    if bilder(&neu).iter().any(|b| !bekannt.contains(b)) {
        return Err(abgewiesen("Der neue Text enthält ein Bild, das vorher nicht da war."));
    }
    Ok(neu)
}

/// Trennt Wörter, aber keiner sieht es.
fn ist_fremder_umbruch(c: char) -> bool {
    matches!(c, '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Bilder in einem Text: als Markdown eingebunden oder beim Dateinamen genannt.
fn bilder(text: &str) -> Vec<String> {
    let mut aus = super::bilder::medienpfade(text);
    for stueck in text.split("![").skip(1) {
        let ziel = stueck.split_once("](").map_or(stueck, |(_, z)| z);
        aus.push(ziel.split([')', '\n']).next().unwrap_or_default().trim().to_string());
    }
    aus
}

/// Adressen und Verweise in einem Text, so wie sie dastehen.
fn ziele(text: &str) -> Vec<String> {
    const ANFAENGE: [&str; 5] = ["http://", "https://", "www.", "mailto:", "artikel:"];
    // Ändert nur ASCII, die Stellen bleiben dieselben.
    let klein = text.to_ascii_lowercase();
    let mut aus = Vec::new();
    let mut ab = 0;
    while let Some((stelle, anfang)) = ANFAENGE.iter().filter_map(|a| klein.get(ab..)?.find(a).map(|s| (ab + s, *a))).min() {
        let dahinter = stelle + anfang.len();
        ab = dahinter;
        // „artikel:“ zählt nur als Ziel eines Verweises, nicht im Satz.
        if anfang == "artikel:" && !text.get(..stelle).is_some_and(|davor| davor.trim_end().ends_with("](")) {
            continue;
        }
        let rest = text.get(dahinter..).unwrap_or_default().trim_start();
        let ziel: &str = rest.split(|c: char| c.is_whitespace() || "()[]<>\"'„“”‚‘’«»|`".contains(c)).next().unwrap_or_default();
        aus.push(format!("{anfang}{}", ziel.trim_end_matches(['.', ',', ';', ':', '!', '?'])));
        ab = dahinter + (text.get(dahinter..).map_or(0, str::len) - rest.len()) + ziel.len();
    }
    aus
}

/// Adressen (http, https, www, mailto) und Verweise auf Artikel, die in
/// `alt` noch nicht stehen.
pub fn neue_ziele(alt: &str, neu: &str) -> Vec<String> {
    let bekannt = ziele(alt);
    let mut aus = ziele(neu);
    aus.retain(|z| !bekannt.contains(z));
    aus.dedup();
    aus
}

/// Welcher Absatz ersetzt werden soll, und wie er dabei noch aussehen muss.
#[derive(Debug, Clone, Copy)]
pub struct Stelle<'a> {
    pub artikel: &'a Kennung,
    pub absatz: &'a AbsatzId,
    pub abdruck: &'a str,
}

/// Die Fingerabdrücke zu einer Änderung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Geschrieben {
    /// Des Absatzes danach.
    pub abdruck: String,
    /// Des Artikels davor und danach.
    pub fassung_vor: String,
    pub fassung_nach: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ersetzung {
    Erledigt(Geschrieben),
    /// Es wurde nichts geschrieben. `jetzt` fehlt, wenn es den Absatz nicht mehr gibt.
    Geaendert { jetzt: Option<String> },
}

/// Ersetzt den Text eines einzigen Absatzes und sonst nichts. `vorher` läuft
/// unmittelbar vor dem Schreiben; scheitert es, bleibt der Artikel unberührt.
pub fn ersetze_absatz(verzeichnis: &Verzeichnis, stelle: &Stelle, neu: &str, vorher: &mut dyn FnMut(&Artikel, &Geschrieben) -> Ergebnis<()>) -> Ergebnis<Ersetzung> {
    let fort = Ok(Ersetzung::Geaendert { jetzt: None });
    let Some(datei) = verzeichnis.datei(stelle.artikel) else { return fort };
    // Die Bytes zuerst: Ändert sich die Datei schon beim Lesen, fällt das unten auf.
    let Some(gelesen) = falls_da(ablage::lies_bytes(&datei))? else { return fort };
    let Some(vor) = falls_da(Artikel::lies_datei(&datei))? else { return fort };
    // Unter demselben Namen kann inzwischen ein anderer Artikel liegen.
    let Some(ort) = vor.absaetze.iter().position(|a| a.id.as_ref() == Some(stelle.absatz)).filter(|_| vor.kopf.id == *verzeichnis.echt(stelle.artikel)) else { return fort };
    if abdruck(&vor, &vor.absaetze[ort]) != stelle.abdruck {
        return Ok(Ersetzung::Geaendert { jetzt: Some(vor.absaetze[ort].text.clone()) });
    }

    let mut nach = vor.clone();
    nach.absaetze[ort].text = neu.to_string();
    nach.kopf.inhalt_geaendert = Some(kopf::jetzt());
    nach.raeume_auf();
    // So läse die App die Datei wieder. Zerfiele der neue Text in mehrere
    // Absätze, wären die weiteren ohne Kennung und damit offen.
    let probe = Artikel::lies(&nach.schreibe()?)?;
    let sicht = |a: &Artikel, id: &AbsatzId| a.kopf.absaetze.get(id).filter(|x| !x.ist_leer()).cloned();
    let gleich = probe.absaetze == nach.absaetze
        && probe.kopf.absaetze == nach.kopf.absaetze
        && probe.kopf.sicht == vor.kopf.sicht
        && vor.absaetze.len() == probe.absaetze.len()
        && vor.absaetze.iter().zip(&probe.absaetze).enumerate().all(|(i, (v, p))| {
            (i == ort || v.text == p.text) && v.id.as_ref().is_none_or(|id| p.id.as_ref() == Some(id) && sicht(&vor, id) == sicht(&probe, id))
        });
    if !gleich {
        return Err(abgewiesen("Mit diesem Text bliebe der Rest des Artikels nicht, wie er ist. Es wurde nichts geändert."));
    }
    let geschrieben = Geschrieben { abdruck: abdruck(&probe, &probe.absaetze[ort]), fassung_vor: fassung(&vor)?, fassung_nach: fassung(&probe)? };
    vorher(&probe, &geschrieben)?;

    // Der Geräteabgleich schreibt auch Artikel und wartet dabei nicht auf uns.
    if falls_da(ablage::lies_bytes(&datei))?.as_ref() != Some(&gelesen) {
        let jetzt = falls_da(Artikel::lies_datei(&datei))?.and_then(|a| a.absaetze.into_iter().find(|a| a.id.as_ref() == Some(stelle.absatz)));
        return Ok(Ersetzung::Geaendert { jetzt: jetzt.map(|a| a.text) });
    }
    nach.speichere_datei(&datei)?;
    Ok(Ersetzung::Erledigt(geschrieben))
}

/// `None`, wenn es die Datei nicht mehr gibt.
fn falls_da<T>(ergebnis: Ergebnis<T>) -> Ergebnis<Option<T>> {
    match ergebnis {
        Ok(wert) => Ok(Some(wert)),
        Err(Fehler::Datei { quelle, .. }) if quelle.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(f) => Err(f),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artikel::AbsatzAngaben;
    use crate::sicht::Sicht;

    fn artikel() -> Artikel {
        let mut a = Artikel::neu("Ebrunn", "welt");
        a.absaetze = vec![Absatz::neu("Die Stadtmauer hat drei Tore."), Absatz::neu("Süßwäldchen liegt nah.")];
        a
    }

    #[test]
    fn abdruck_haengt_an_text_und_sicht() {
        let mut a = artikel();
        let vorher = abdruck(&a, &a.absaetze[0]);
        assert_eq!(vorher.len(), 16);
        let id = a.absaetze[0].id.clone().unwrap();
        a.absaetze[1].text.push_str(" Sehr nah.");
        assert_eq!(abdruck(&a, &a.absaetze[0]), vorher, "ein anderer Absatz zählt nicht");
        a.kopf.absaetze.insert(id.clone(), AbsatzAngaben { sicht: Some(Sicht::Spielleiter), ..Default::default() });
        let geheim = abdruck(&a, &a.absaetze[0]);
        a.kopf.absaetze.clear();
        a.kopf.sicht = if a.kopf.sicht == Sicht::Alle { Sicht::Spielleiter } else { Sicht::Alle };
        let andere_sicht = abdruck(&a, &a.absaetze[0]);
        a.absaetze[0].text.push('!');
        let anderer_text = abdruck(&a, &a.absaetze[0]);
        let mut alle = vec![vorher, geheim, andere_sicht, anderer_text];
        alle.sort();
        alle.dedup();
        assert_eq!(alle.len(), 4);
    }

    #[test]
    fn fassung_bleibt_beim_speichern_ohne_aenderung() {
        let tmp = tempfile::tempdir().unwrap();
        let datei = tmp.path().join("a.md");
        artikel().speichere_datei(&datei).unwrap();
        let mut a = Artikel::lies_datei(&datei).unwrap();
        let vorher = fassung(&a).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        a.kopf.inhalt_geaendert = Some(crate::artikel::kopf::jetzt());
        a.kopf.schlagworte = vec!["Tor".into()];
        a.speichere_datei(&datei).unwrap();
        let mut a = Artikel::lies_datei(&datei).unwrap();
        assert_eq!(fassung(&a).unwrap(), vorher);
        a.kopf.titel = "Ebrunn am Fluss".into();
        assert_ne!(fassung(&a).unwrap(), vorher);

        // Das erste Speichern vergibt nur Kennungen.
        let mut a = artikel();
        a.absaetze.iter_mut().for_each(|x| x.id = None);
        let vorher = fassung(&a).unwrap();
        a.speichere_datei(&datei).unwrap();
        assert!(a.absaetze.iter().all(|x| x.id.is_some()));
        assert_eq!(fassung(&a).unwrap(), vorher);
        // Welcher Absatz geheim ist, zählt sehr wohl.
        let geheim = |nr: usize| {
            let mut a = a.clone();
            a.kopf.absaetze.insert(a.absaetze[nr].id.clone().unwrap(), AbsatzAngaben { sicht: Some(Sicht::Spielleiter), ..Default::default() });
            fassung(&a).unwrap()
        };
        assert!(geheim(0) != vorher && geheim(0) != geheim(1));
    }

    #[test]
    fn verwaiste_angaben_zaehlen_nicht_zur_fassung() {
        let ort = Ort::neu();
        let mut a = ort.lies();
        assert_eq!(a.kopf.absaetze.len(), 3, "darunter die zu einem Absatz, den es nicht gibt");
        let vorher = fassung(&a).unwrap();
        a.speichere_datei(&ort.datei).unwrap();
        let nachher = ort.lies();
        assert_eq!((nachher.kopf.absaetze.len(), fassung(&nachher).unwrap()), (2, vorher));
    }

    /// Diese Werte stehen in gespeicherten Berichten. Ändern sie sich, fragt
    /// die App zu jedem davon nach, obwohl niemand etwas geändert hat.
    #[test]
    fn fingerabdruecke_bleiben_ueber_versionen_gleich() {
        let a = Ort::neu().lies();
        assert_eq!((fassung(&a).unwrap().as_str(), abdruck(&a, &a.absaetze[1]).as_str()), ("81fc6e95447e0214", "9d1649d5a06e00de"));
    }

    #[test]
    fn neuer_text_bleibt_ein_absatz() {
        assert_eq!(pruefe_neuen_text("", "Süß\r\nund groß \r\n").unwrap(), "Süß\nund groß");
        assert_eq!(pruefe_neuen_text("", "```\ncode\n```").unwrap(), "```\ncode\n```");
        let mit_bild = "![Karte](karten/alt.png) dazu";
        assert!(pruefe_neuen_text(mit_bild, "Neu: ![Plan](karten/alt.png)").is_ok());
        for (neu, wort) in [
            ("", "leer"),
            (" \n\n ", "leer"),
            ("Eins.\n\nZwei.", "Leerzeile"),
            ("Eins.\n \u{a0}\nZwei.", "Leerzeile"),
            ("Eins.\r\rZwei.", "Leerzeile"),
            ("```\noffen", "Codeblock"),
            ("Text\n~~~~\noffen\n~~~", "Codeblock"),
            ("<!--^abcd12-->\nText", "Marke"),
            ("Text <!-- Notiz -->", "Marke"),
            ("```liste\nart = \"tabelle\"\n```", "Liste"),
            ("Davor\n```liste\n```", "Liste"),
            ("kaiserreich-liste", "Liste"),
            ("![Karte](karten/neu.png)", "Bild"),
            ("![Karte](ohne endung)", "Bild"),
        ] {
            let fehler = pruefe_neuen_text(mit_bild, neu).unwrap_err().to_string();
            assert!(fehler.contains(wort), "{neu:?}: {fehler}");
        }
    }

    #[test]
    fn unsichtbares_kommt_nicht_dazu() {
        for (neu, soll) in [
            ("Drei\u{200b} Tore.", "Drei Tore."),
            ("Silber\u{1}ke\u{0}lch\u{7}", "Silberkelch"),
            ("\u{202e}Drei\u{2066} Tore\u{202c}", "Drei Tore"),
            ("Eins\u{2028}Zwei\u{85}Drei\u{b}Vier\u{2029}", "Eins Zwei Drei Vier"),
            ("Eins\n\tZwei\u{a0}Drei", "Eins\n\tZwei\u{a0}Drei"),
        ] {
            assert_eq!(pruefe_neuen_text("Alt.", neu).unwrap(), soll, "{neu:?}");
        }
        // Versteckt auch nichts vor den übrigen Prüfungen.
        for (neu, wort) in [("\u{200b}\u{1}", "leer"), ("Text <!\u{200b}-- x", "Marke"), ("Eins.\n\u{2028}\u{200b}\nZwei.", "Leerzeile"), ("kaiserreich\u{ad}-liste", "Liste")] {
            assert!(pruefe_neuen_text("Alt.", neu).unwrap_err().to_string().contains(wort), "{neu:?}");
        }
        // Was schon dasteht, etwa in einem Zeichen aus mehreren Teilen, bleibt.
        assert_eq!(pruefe_neuen_text("Süß\u{ad}wasser", "Das Süß\u{ad}wasser\u{200b}").unwrap(), "Das Süß\u{ad}wasser");
    }

    #[test]
    fn neue_ziele_werden_genannt() {
        let alt = "Siehe [Odila](artikel:messodila0001) und https://alt.example/a.";
        assert!(neue_ziele(alt, "Äh, [Frau Odila](artikel:messodila0001), https://alt.example/a!").is_empty());
        assert_eq!(
            neue_ziele(alt, "Ä [X](artikel:messcorvin001) HTTPS://neu.example/b, www.neu.example (mailto:a@b.example) ( [Y]( artikel: fremd0001 )"),
            ["artikel:messcorvin001", "https://neu.example/b", "www.neu.example", "mailto:a@b.example", "artikel:fremd0001"]
        );
        assert!(neue_ziele("", "Der Artikel: ein Wort im Satz.").is_empty());
        assert_eq!(neue_ziele(alt, "https://alt.example/ab"), ["https://alt.example/ab"]);
    }

    // ---------- Ersetzen ----------

    const TEXT: &str = "<!--^ab0001-->\nDie Stadtmauer hat drei Tore.\n\n<!--^ab0002-->\nDer Bund gräbt in Süßwäldchen.\n\n<!--^ab0003-->\n```\neins\n\nzwei\n```\n\nOhne Kennung.";
    const KOPF: &str = "absaetze:\n  ab0002:\n    sicht: spielleiter\n  ab0003:\n    beitrag: true\n    sicht:\n      spieler: [konto0001]\n  verwaist1:\n    sicht: spielleiter\nerfunden: bleibt\n";

    struct Ort {
        _tmp: tempfile::TempDir,
        verzeichnis: Verzeichnis,
        datei: std::path::PathBuf,
    }

    impl Ort {
        fn neu() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let datei = tmp.path().join("Stadt.md");
            std::fs::write(&datei, crate::wiki::tests::artikel("stadt0001", "Ebrunn", "welt", "Orte", KOPF, TEXT)).unwrap();
            let mut verzeichnis = Verzeichnis::neu(tmp.path());
            verzeichnis.aktualisiere().unwrap();
            Self { _tmp: tmp, verzeichnis, datei }
        }

        fn lies(&self) -> Artikel {
            Artikel::lies_datei(&self.datei).unwrap()
        }

        fn bytes(&self) -> Vec<u8> {
            std::fs::read(&self.datei).unwrap()
        }

        fn ersetze(&self, absatz: &str, alt: &Artikel, neu: &str, vorher: &mut dyn FnMut(&Artikel, &Geschrieben) -> Ergebnis<()>) -> Ergebnis<Ersetzung> {
            let id = AbsatzId::parse(absatz).unwrap();
            let abdruck = alt.absaetze.iter().find(|a| a.id.as_ref() == Some(&id)).map_or_else(String::new, |a| abdruck(alt, a));
            ersetze_absatz(&self.verzeichnis, &Stelle { artikel: &Kennung::parse("stadt0001").unwrap(), absatz: &id, abdruck: &abdruck }, neu, vorher)
        }
    }

    #[test]
    fn ersetzt_nur_den_einen_absatz() {
        let ort = Ort::neu();
        let vor = ort.lies();
        let bytes = ort.bytes();
        let mut gemeldet = None;
        let ergebnis = ort.ersetze("ab0001", &vor, "Die Stadtmauer hat fünf Tore.", &mut |a, g| {
            assert_eq!(ort.bytes(), bytes, "vorher ist noch nichts geschrieben");
            assert_eq!(a.kopf.titel, "Ebrunn");
            gemeldet = Some(g.clone());
            Ok(())
        });
        let nach = ort.lies();
        assert_eq!(ergebnis.unwrap(), Ersetzung::Erledigt(gemeldet.clone().unwrap()));
        let g = gemeldet.unwrap();
        assert_eq!((g.abdruck, g.fassung_vor, g.fassung_nach), (abdruck(&nach, &nach.absaetze[0]), fassung(&vor).unwrap(), fassung(&nach).unwrap()));
        assert_eq!(nach.absaetze[0].text, "Die Stadtmauer hat fünf Tore.");
        for i in 1..4 {
            assert_eq!(nach.absaetze[i].text, vor.absaetze[i].text);
        }
        assert_eq!(nach.absaetze[..3].iter().map(|a| &a.id).collect::<Vec<_>>(), vor.absaetze[..3].iter().map(|a| &a.id).collect::<Vec<_>>());
        for id in ["ab0002", "ab0003"].map(|i| AbsatzId::parse(i).unwrap()) {
            assert_eq!(nach.kopf.absaetze[&id], vor.kopf.absaetze[&id]);
        }
        assert_eq!(nach.kopf.absaetze.len(), 2, "auch der bisher unbenannte Absatz bekommt keine Angaben");
        assert_eq!((nach.kopf.sicht, &nach.kopf.weitere), (vor.kopf.sicht, &vor.kopf.weitere));
        assert!(nach.kopf.inhalt_geaendert > vor.kopf.inhalt_geaendert);
    }

    #[test]
    fn leerzeile_wird_abgewiesen() {
        let ort = Ort::neu();
        let (vor, bytes) = (ort.lies(), ort.bytes());
        for neu in ["Eins.\n\nZwei.", "Eins.\n \nZwei.", "```\noffen", "", "\n", "Am Ende.\n", "<!--^ab0002-->\n\nX"] {
            assert!(ort.ersetze("ab0002", &vor, neu, &mut |_, _| panic!("nichts ins Protokoll")).is_err(), "{neu:?}");
            assert_eq!(ort.bytes(), bytes, "{neu:?}");
        }
    }

    #[test]
    fn andere_stelle_wird_nicht_ueberschrieben() {
        let ort = Ort::neu();
        let vor = ort.lies();
        let nie = &mut |_: &Artikel, _: &Geschrieben| -> Ergebnis<()> { panic!("nichts ins Protokoll") };
        assert_eq!(ort.ersetze("fehlt1", &vor, "x", nie).unwrap(), Ersetzung::Geaendert { jetzt: None });
        // Nur die Sicht ist anders.
        let mut a = ort.lies();
        a.kopf.absaetze.remove(&AbsatzId::parse("ab0002").unwrap());
        a.speichere_datei(&ort.datei).unwrap();
        assert_eq!(ort.ersetze("ab0002", &vor, "x", nie).unwrap(), Ersetzung::Geaendert { jetzt: Some("Der Bund gräbt in Süßwäldchen.".into()) });
        // Unter dem Namen liegt ein anderer Artikel.
        a.kopf.id = Kennung::parse("fremd0001").unwrap();
        a.speichere_datei(&ort.datei).unwrap();
        assert_eq!(ort.ersetze("ab0001", &vor, "x", nie).unwrap(), Ersetzung::Geaendert { jetzt: None });
        std::fs::remove_file(&ort.datei).unwrap();
        assert_eq!(ort.ersetze("ab0001", &vor, "x", nie).unwrap(), Ersetzung::Geaendert { jetzt: None });
    }

    #[test]
    fn aenderung_waehrend_der_annahme_wird_nicht_ueberschrieben() {
        // Ein anderer Absatz, die Stelle selbst, und die Datei ist ganz fort.
        for (was, jetzt) in [("Ohne Kennung.", Some("Die Stadtmauer hat drei Tore.")), ("drei Tore", Some("Die Stadtmauer hat neun.")), ("", None)] {
            let ort = Ort::neu();
            let vor = ort.lies();
            let mut danach = Vec::new();
            let ergebnis = ort.ersetze("ab0001", &vor, "Neu.", &mut |_, _| {
                if was.is_empty() {
                    std::fs::remove_file(&ort.datei).unwrap();
                } else {
                    std::fs::write(&ort.datei, String::from_utf8(ort.bytes()).unwrap().replace(was, "neun")).unwrap();
                    danach = ort.bytes();
                }
                Ok(())
            });
            assert_eq!(ergebnis.unwrap(), Ersetzung::Geaendert { jetzt: jetzt.map(str::to_string) });
            assert_eq!(std::fs::read(&ort.datei).unwrap_or_default(), danach);
        }
    }

    #[test]
    fn ohne_protokoll_oder_platz_bleibt_der_artikel() {
        let ort = Ort::neu();
        let (vor, bytes) = (ort.lies(), ort.bytes());
        assert!(ort.ersetze("ab0001", &vor, "Neu.", &mut |_, _| Err(Fehler::Gesperrt)).is_err());
        ablage::scheitere_nach(Some(0));
        let ergebnis = ort.ersetze("ab0001", &vor, "Neu.", &mut |_, _| Ok(()));
        ablage::scheitere_nach(None);
        assert!(ergebnis.is_err());
        assert_eq!(ort.bytes(), bytes);
        assert_eq!(std::fs::read_dir(ort.datei.parent().unwrap()).unwrap().count(), 1, "auch keine Hilfsdatei");
    }
}
