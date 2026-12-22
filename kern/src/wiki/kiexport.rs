//! KI-Export (0.4.5): ein Artikel als lesbarer Text für die Zwischenablage.
//!
//! Namen statt Kennungen, keine Dateipfade, keine technischen Angaben.
//! Was nicht hineindarf, entscheidet nicht dieses Modul: Ohne Geheimes läuft
//! der Export über die Sicht eines Zuschauers (`Verzeichnis::fuer`), in der
//! Geheimes gar nicht vorkommt. Mit Geheimem ist jede Stelle markiert.

use super::*;
use super::darstellung::link;

const GEHEIM: &str = "[GEHEIM]";

/// Eine Angabe mit Zusätzen in Klammern, etwa „Nordbund (Botin, seit 1200) [GEHEIM]“.
fn mit_zusatz(text: String, zusatz: &[Option<String>], geheim: bool) -> String {
    let z: Vec<&str> = zusatz.iter().flatten().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    let mut aus = text;
    if !z.is_empty() {
        aus.push_str(&format!(" ({})", z.join(", ")));
    }
    if geheim {
        aus.push_str(&format!(" {GEHEIM}"));
    }
    aus
}

impl Wiki<'_> {
    /// Der Artikel, so wie dieses Wiki ihn sieht, als Markdown.
    pub fn ki_export(&self, kennung: &str, einst: &Wikieinstellungen) -> Ergebnis<String> {
        let artikel = self.verzeichnis.lies(&Kennung::parse(kennung)?)?;
        let a = self.ansicht_von(&artikel, einst);
        let mut genannt = HashSet::new();
        let mut aus = format!("# {}\n\n", a.titel);
        if a.nur_spielleitung {
            aus.push_str(&format!("{GEHEIM} Der ganze Artikel ist nur für die Spielleitung.\n\n"));
        }
        let mut zeile = |name: &str, wert: String| {
            if !wert.trim().is_empty() {
                aus.push_str(&format!("- {name}: {}\n", wert.trim()));
            }
        };
        zeile("Kategorie", [a.kategorie.clone().or(Some(gross(&a.typ))), a.unter.clone()].into_iter().flatten().collect::<Vec<_>>().join(" › "));
        zeile("Gehört zu", a.pfad.iter().map(|b| mit_zusatz(b.titel.clone(), &[], b.nur_spielleitung)).collect::<Vec<_>>().join(" › "));
        zeile("Bearbeitungsstand", a.stand.clone().unwrap_or_default());
        zeile("Weitere Namen", a.namen.join(", "));
        zeile("Tags", a.tags.join(", "));

        let mut steckbrief = Vec::new();
        for z in &a.zeit {
            steckbrief.push(format!("- {}: {}", z.art, z.text));
        }
        if let Some(alter) = &a.alter {
            let ungefaehr = if alter.ungefaehr { "etwa " } else { "" };
            steckbrief.push(format!("- {}: {ungefaehr}{} Jahre", if alter.beim_tod { "Alter beim Tod" } else { "Alter" }, alter.jahre));
        }
        for f in &a.felder {
            // Ein Verweis ins Leere trägt nur eine Kennung; die hilft niemandem.
            let werte: Vec<String> = f
                .werte
                .iter()
                .filter(|w| !w.fehlt)
                .map(|w| {
                    let geheim = w.nur_spielleitung || w.verweis.as_ref().is_some_and(|b| b.nur_spielleitung);
                    mit_zusatz(self.ohne_kennungen(&w.text, &mut genannt), &[w.rolle.clone(), w.zeit.clone()], geheim)
                })
                .collect();
            if !werte.is_empty() {
                steckbrief.push(format!("- {}: {}", f.name, werte.join("; ")));
            }
        }
        if !steckbrief.is_empty() {
            aus.push_str(&format!("\n## Steckbrief\n\n{}\n", steckbrief.join("\n")));
        }
        if !a.beziehungen.is_empty() {
            aus.push_str("\n## Beziehungen\n\n");
            for b in &a.beziehungen {
                let art = b.name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&b.art);
                let ziel = mit_zusatz(b.ziel.titel.clone(), &[b.zeit.clone()], b.nur_spielleitung || b.ziel.nur_spielleitung);
                aus.push_str(&format!("- {art}: {ziel}\n"));
            }
        }

        let mut text = Vec::new();
        let mut im_geheimen = false;
        for absatz in &artikel.absaetze {
            let angaben = absatz.id.as_ref().and_then(|id| artikel.kopf.absaetze.get(id));
            let geheim = angaben.and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
            let inhalt = if listen::ist_liste(&absatz.text) { self.liste_als_text(&absatz.text) } else { self.ohne_kennungen(&absatz.text, &mut genannt) };
            if inhalt.trim().is_empty() {
                continue;
            }
            if geheim != im_geheimen {
                text.push(if geheim { "[GEHEIM: Anfang, nur für die Spielleitung]" } else { "[GEHEIM: Ende]" }.to_string());
                im_geheimen = geheim;
            }
            text.push(inhalt.trim_end().to_string());
        }
        if im_geheimen {
            text.push("[GEHEIM: Ende]".to_string());
        }
        if !text.is_empty() {
            aus.push_str(&format!("\n## Text\n\n{}\n", text.join("\n\n")));
        }
        Ok(aus)
    }

    /// Eine lebende Liste: ihre Beschreibung und die Artikel, die gerade darin stehen.
    fn liste_als_text(&self, text: &str) -> String {
        let Ok(abfrage) = listen::Abfrage::lies(text) else { return String::new() };
        let liste = self.lebende_liste(&abfrage);
        let zeilen: Vec<String> = liste.zeilen.iter().map(|z| format!("- {}", mit_zusatz(z.artikel.titel.clone(), &[], z.artikel.nur_spielleitung))).collect();
        format!("Liste ({}):\n\n{}", liste.beschreibung, zeilen.join("\n"))
    }

    /// Text ohne Verweise auf Kennungen und Dateien. Heißt der Artikel anders
    /// als die Stelle im Text, steht sein Titel beim ersten Mal dahinter.
    fn ohne_kennungen(&self, text: &str, genannt: &mut HashSet<String>) -> String {
        let z: Vec<char> = text.chars().collect();
        let mut aus = String::with_capacity(text.len());
        let mut i = 0;
        while i < z.len() {
            if z[i] == '\\' && i + 1 < z.len() {
                aus.extend([z[i], z[i + 1]]);
                i += 2;
                continue;
            }
            let bild = z[i] == '!' && z.get(i + 1) == Some(&'[');
            let von = if bild { i + 1 } else { i };
            if z[von] == '['
                && let Some((text_ende, ziel, ende)) = link(&z, von)
            {
                let innen: String = z[von + 1..text_ende].iter().collect();
                if bild {
                    let alt = darstellung::klartext(&innen);
                    aus.push_str(&if alt.is_empty() { "[Bild]".to_string() } else { format!("[Bild: {alt}]") });
                } else if let Some(k) = ziel.strip_prefix("artikel:") {
                    aus.push_str(&self.ohne_kennungen(&innen, genannt));
                    if let Some(e) = self.verzeichnis.finde_str(k.trim())
                        && genannt.insert(e.kennung.als_str().to_string())
                    {
                        let anders = !darstellung::klartext(&innen).to_lowercase().contains(&e.titel.to_lowercase());
                        if anders || e.nur_spielleitung {
                            aus.push_str(&format!(" (Artikel: {})", mit_zusatz(e.titel.clone(), &[], e.nur_spielleitung)));
                        }
                    }
                } else if darstellung::adresse_erlaubt(&ziel) {
                    aus.extend(&z[von..ende]);
                } else {
                    aus.push_str(&self.ohne_kennungen(&innen, genannt));
                }
                i = ende;
                continue;
            }
            aus.push(z[i]);
            i += 1;
        }
        aus
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{artikel, bereich_mit_welt};
    use super::*;
    use crate::sicht::Betrachter;
    use std::fs;

    const KOPF: &str = "uebergeordnet: geheimbund1\nnamen: [Die Alte]\nfelder:\n  status: lebt\n  mitgliedschaft:\n  - wert: eisvolk01\n    rolle: Botin\n  - wert: geheimbund1\n    rolle: Spitzel\n  titel:\n  - wert: Fürstin\n  - wert: Verräterin der Krone\n    sicht: spielleiter\nbeziehungen:\n- art: ehe\n  ziel: berta0001\n- art: elternteil\n  ziel: zora00001\n  sicht: spielleiter\nabsaetze:\n  ab0002:\n    sicht: spielleiter\n  ab0003:\n    sicht:\n      spieler: [konto0001]\n  ab0004:\n    beitrag: true\n";
    const TEXT: &str = "Vera traf [die Heilerin](artikel:berta0001) und [einen Bund](artikel:geheimbund1). ![Wappen](figuren/geheimpfad.png)\n\n<!--^ab0002-->\nSie plant den Umsturz.\n\n<!--^ab0003-->\nNur Anna weiß vom Dolch.\n\n<!--^ab0004-->\n## Jugend\n\nSie wuchs in [Eishafen](artikel:eishafen1) auf.";
    /// Nichts davon darf ohne Haken im Export stehen.
    const VERBOTEN: [&str; 9] = ["Schattenbund", "Spitzel", "Verräterin", "Umsturz", "Dolch", "Zora", "GEHEIM", "Rächer", "geheimpfad"];

    #[test]
    fn geheimes_steht_nur_mit_haken_im_export() {
        let (_ort, b, mut v) = bereich_mit_welt();
        let ordner = b.artikel_ordner();
        fs::write(ordner.join("Vera.md"), artikel("vera00001", "Vera", "lebewesen", "Held", KOPF, TEXT)).unwrap();
        let geheim = |a: String| a.replace("sicht: alle\nstand", "sicht: spielleiter\nstand");
        fs::write(ordner.join("Bund.md"), geheim(artikel("geheimbund1", "Schattenbund", "organisationen", "Kulte", "", "Ein Bund."))).unwrap();
        // Ein geheimer Artikel, der von sich aus auf Vera zeigt.
        fs::write(ordner.join("R.md"), geheim(artikel("raecher01", "Rächer", "lebewesen", "Held", "beziehungen:\n- art: elternteil\n  ziel: vera00001\n", ""))).unwrap();
        v.aktualisiere().unwrap();
        let (aufbau, medien, einst) = (b.aufbau().unwrap(), b.medien_ordner(), Wikieinstellungen::default());

        let sicht = v.fuer(&Betrachter::Zuschauer);
        let offen = Wiki::neu(&sicht, &aufbau, &medien).ki_export("vera00001", &einst).unwrap();
        for wort in VERBOTEN {
            assert!(!offen.contains(wort), "„{wort}“ ist geheim:\n{offen}");
        }
        for wort in ["# Vera", "Lebewesen › Held", "Die Alte", "Fürstin", "(Botin", "die Heilerin (Artikel: Berta)", "einen Bund.", "[Bild: Wappen]", "## Jugend", "Eishafen auf"] {
            assert!(offen.contains(wort), "„{wort}“ fehlt:\n{offen}");
        }
        // Ein ganz geheimer Artikel kommt ohne Haken gar nicht heraus.
        assert!(matches!(Wiki::neu(&sicht, &aufbau, &medien).ki_export("geheimbund1", &einst), Err(Fehler::ArtikelFehlt(_))));

        let voll = Wiki::neu(&v, &aufbau, &medien);
        let alles = voll.ki_export("vera00001", &einst).unwrap();
        for wort in ["Schattenbund [GEHEIM]", "Verräterin der Krone [GEHEIM]", "[GEHEIM: Anfang, nur für die Spielleitung]\n\nSie plant den Umsturz.\n\nNur Anna weiß vom Dolch.\n\n[GEHEIM: Ende]\n\n## Jugend", "Rächer [GEHEIM]"] {
            assert!(alles.contains(wort), "„{wort}“ fehlt:\n{alles}");
        }
        assert!(voll.ki_export("geheimbund1", &einst).unwrap().contains("[GEHEIM] Der ganze Artikel"));
        // Namen statt Kennungen, in beiden Fassungen.
        for text in [&offen, &alles] {
            for technisch in ["artikel:", "berta0001", "geheimbund1", "eisvolk01", "eishafen1", "vera00001", "<!--", "figuren/", "konto0001"] {
                assert!(!text.contains(technisch), "„{technisch}“ ist technisch:\n{text}");
            }
        }
    }
}
