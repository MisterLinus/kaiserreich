//! KI-Export (0.4.5): ein Artikel als lesbarer Text für die Zwischenablage.
//! Seit 0.4.6 getrennt: der Hauptartikel (bei Stammbäumen samt Personen und
//! Verbindungen) oder nur seine Beiträge.
//!
//! Namen statt Kennungen, keine Dateipfade, keine technischen Angaben.
//! Was nicht hineindarf, entscheidet nicht dieses Modul: Ohne Geheimes läuft
//! der Export über die Sicht eines Zuschauers (`Verzeichnis::fuer`), in der
//! Geheimes gar nicht vorkommt. Mit Geheimem ist jede Stelle markiert.

use super::*;
use super::darstellung::link;
use crate::artikel::Hauptteil;

const GEHEIM: &str = "[GEHEIM]";

/// Was in den Export soll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KiTeil {
    Artikel,
    Beitraege,
}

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

/// Die Angaben über dem Text, jeweils Name und Wert.
#[derive(Default)]
struct Kopfteil {
    angaben: Vec<(String, String)>,
    steckbrief: Vec<(String, String)>,
    beziehungen: Vec<(String, String)>,
}

impl Wiki<'_> {
    /// Der Artikel oder seine Beiträge, so wie dieses Wiki sie sieht, als
    /// Markdown. `None`, wenn es keine sichtbaren Beiträge gibt. `haupt`
    /// stammt immer aus dem ganzen Artikel.
    pub fn ki_export(&self, kennung: &str, einst: &Wikieinstellungen, teil: KiTeil, haupt: &Hauptteil) -> Ergebnis<Option<String>> {
        let artikel = self.verzeichnis.lies(&Kennung::parse(kennung)?)?;
        if teil == KiTeil::Beitraege {
            let mut genannt = HashSet::new();
            let text = self.ki_text(&artikel, haupt, false, &mut genannt);
            if text.is_empty() {
                return Ok(None);
            }
            let geheim = if artikel.kopf.sicht == Sicht::Alle { String::new() } else { format!("{GEHEIM} Der ganze Artikel ist nur für die Spielleitung.\n\n") };
            return Ok(Some(format!("# {}: Beiträge\n\n{geheim}{text}\n", artikel.kopf.titel)));
        }
        let mut genannt = HashSet::new();
        let mut aus = self.kopf_als_text(&artikel, einst, &mut genannt, false)?;
        let text = self.ki_text(&artikel, haupt, true, &mut genannt);
        if !text.is_empty() {
            aus.push_str(&format!("\n## Text\n\n{text}\n"));
        }
        Ok(Some(aus))
    }

    /// Alles über dem Text, mit Marken an Geheimem, immer in derselben
    /// Reihenfolge: für den Ordner „Wiki-Texte“ (0.5.5).
    pub(crate) fn ki_kopf(&self, artikel: &Artikel, einst: &Wikieinstellungen) -> Ergebnis<String> {
        self.kopf_als_text(artikel, einst, &mut HashSet::new(), true)
    }

    fn kopf_als_text(&self, artikel: &Artikel, einst: &Wikieinstellungen, genannt: &mut HashSet<String>, sortiert: bool) -> Ergebnis<String> {
        let mut kopf = self.kopfteil(artikel, einst, genannt, true);
        if sortiert {
            kopf.beziehungen.sort();
        }
        let mut aus = format!("# {}\n\n", artikel.kopf.titel);
        if artikel.kopf.sicht != Sicht::Alle {
            aus.push_str(&format!("{GEHEIM} Der ganze Artikel ist nur für die Spielleitung.\n\n"));
        }
        let zeilen = |liste: &[(String, String)]| liste.iter().map(|(name, wert)| format!("- {name}: {wert}\n")).collect::<String>();
        aus.push_str(&zeilen(&kopf.angaben));
        for (titel, liste) in [("Steckbrief", &kopf.steckbrief), ("Beziehungen", &kopf.beziehungen)] {
            if !liste.is_empty() {
                aus.push_str(&format!("\n## {titel}\n\n{}", zeilen(liste)));
            }
        }
        if artikel.kopf.stammbaum.is_some() {
            aus.push_str(&self.ki_stammbaum(artikel.kopf.id.als_str())?);
        }
        Ok(aus)
    }

    /// Die Angaben eines Artikels für einen Auftrag an die KI: je Angabe eine
    /// Zeile, ohne Marken für Geheimes und ohne den Bearbeitungsstand. Der ist
    /// eine Angabe der Spielleitung.
    pub fn ki_angaben(&self, kennung: &str, einst: &Wikieinstellungen) -> Ergebnis<Vec<String>> {
        let mut artikel = self.verzeichnis.lies(&Kennung::parse(kennung)?)?;
        // Der Text spielt hier keine Rolle, und seine Listen kosten Zeit.
        artikel.absaetze.clear();
        let mut kopf = self.kopfteil(&artikel, einst, &mut HashSet::new(), false);
        // Die Beziehungen anderer Artikel kommen in keiner festen Reihenfolge.
        kopf.beziehungen.sort_by(|a, b| vergleich(&a.0, &b.0).then_with(|| vergleich(&a.1, &b.1)).then_with(|| a.cmp(b)));
        let zeile = |(name, wert): (String, String)| format!("{name}: {wert}").split_whitespace().collect::<Vec<_>>().join(" ");
        Ok([kopf.angaben, kopf.steckbrief, kopf.beziehungen].into_iter().flatten().map(zeile).collect())
    }

    /// Alles, was über dem Text steht. `export` setzt die Marken für Geheimes
    /// und nennt den Bearbeitungsstand.
    fn kopfteil(&self, artikel: &Artikel, einst: &Wikieinstellungen, genannt: &mut HashSet<String>, export: bool) -> Kopfteil {
        let a = self.ansicht_von(artikel, einst);
        let mut aus = Kopfteil::default();
        let mut zeile = |name: &str, wert: String| {
            if !wert.trim().is_empty() {
                aus.angaben.push((name.to_string(), wert.trim().to_string()));
            }
        };
        zeile("Kategorie", [a.kategorie.clone().or(Some(gross(&a.typ))), a.unter.clone()].into_iter().flatten().collect::<Vec<_>>().join(" › "));
        zeile("Gehört zu", a.pfad.iter().map(|b| mit_zusatz(b.titel.clone(), &[], export && b.nur_spielleitung)).collect::<Vec<_>>().join(" › "));
        if export {
            zeile("Bearbeitungsstand", a.stand.clone().unwrap_or_default());
        }
        zeile("Weitere Namen", a.namen.join(", "));
        zeile("Tags", a.tags.join(", "));

        for z in &a.zeit {
            aus.steckbrief.push((z.art.clone(), z.text.clone()));
        }
        if let Some(alter) = &a.alter {
            let ungefaehr = if alter.ungefaehr { "etwa " } else { "" };
            aus.steckbrief.push((if alter.beim_tod { "Alter beim Tod" } else { "Alter" }.to_string(), format!("{ungefaehr}{} Jahre", alter.jahre)));
        }
        for f in &a.felder {
            // Ein Verweis ins Leere trägt nur eine Kennung; die hilft niemandem.
            let werte: Vec<String> = f
                .werte
                .iter()
                .filter(|w| !w.fehlt)
                .map(|w| {
                    let geheim = w.nur_spielleitung || w.verweis.as_ref().is_some_and(|b| b.nur_spielleitung);
                    mit_zusatz(self.ohne_kennungen(&w.text, genannt, export), &[w.rolle.clone(), w.ehemalig.then(|| "ehemalig".to_string()), w.zeit.clone()], export && geheim)
                })
                .collect();
            if !werte.is_empty() {
                aus.steckbrief.push((f.name.clone(), werte.join("; ")));
            }
        }
        for b in &a.beziehungen {
            let art = b.name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&b.art);
            let ziel = mit_zusatz(b.ziel.titel.clone(), &[b.zeit.clone()], export && (b.nur_spielleitung || b.ziel.nur_spielleitung));
            aus.beziehungen.push((art.to_string(), ziel));
        }
        aus
    }

    /// Der Haupttext oder die Beiträge, Geheimes zwischen Marken.
    fn ki_text(&self, artikel: &crate::artikel::Artikel, haupt: &Hauptteil, im_haupt: bool, genannt: &mut HashSet<String>) -> String {
        let mut text = Vec::new();
        let mut im_geheimen = false;
        for (absatz, _) in artikel.absaetze.iter().zip(haupt.teile(artikel)).filter(|(_, h)| *h == im_haupt) {
            let angaben = absatz.id.as_ref().and_then(|id| artikel.kopf.absaetze.get(id));
            let geheim = angaben.and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
            let inhalt = if listen::ist_liste(&absatz.text) { self.liste_als_text(&absatz.text) } else { self.ohne_kennungen(&absatz.text, genannt, true) };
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
        text.join("\n\n")
    }

    /// Personen mit Lebensdaten und Zugehörigkeit, dann die Verbindungen.
    fn ki_stammbaum(&self, kennung: &str) -> Ergebnis<String> {
        let b = self.stammbaum(kennung)?;
        let geheim_im_baum = |id: &str| b.roh.personen.iter().any(|p| p.id == id && p.sicht.as_ref().is_some_and(|s| *s != Sicht::Alle));
        let mut aus = String::new();
        if let Some(f) = &b.familie {
            aus.push_str(&format!("\n- Familie: {}\n", mit_zusatz(f.titel.clone(), &[], f.nur_spielleitung)));
        }
        let mut namen: HashMap<&str, String> = HashMap::new();
        let mut zeilen = Vec::new();
        for p in &b.personen {
            let k = p.artikel.as_ref();
            let geheim = geheim_im_baum(&p.id) || k.is_some_and(|k| k.nur_spielleitung);
            namen.insert(&p.id, p.titel.clone());
            let leben = k.map(|k| [k.beginn.as_ref().map(|t| format!("geboren {t}")), k.ende.as_ref().map(|t| format!("gestorben {t}"))]).unwrap_or_default();
            let tot = k.filter(|k| k.tot && k.ende.is_none()).map(|_| "verstorben".to_string());
            let oberhaupt = (b.roh.oberhaupt.as_deref() == Some(p.id.as_str())).then(|| "Oberhaupt der Familie".to_string());
            let papierkorb = p.im_papierkorb.then(|| "im Papierkorb".to_string());
            let [geboren, gestorben] = leben;
            let mut zusatz = vec![geboren, gestorben, tot, oberhaupt, papierkorb];
            zusatz.extend(p.symbole.iter().map(|s| Some(format!("{}: {}", s.feld, s.titel))));
            zeilen.push(format!("- {}", mit_zusatz(p.titel.clone(), &zusatz, geheim)));
        }
        if !zeilen.is_empty() {
            zeilen.sort_by(|a, b| vergleich(a, b));
            aus.push_str(&format!("\n## Personen im Stammbaum\n\n{}\n", zeilen.join("\n")));
        }
        let mut linien: Vec<String> = b
            .linien
            .iter()
            .filter_map(|l| {
                let (von, nach) = (namen.get(l.von.as_str())?, namen.get(l.nach.as_str())?);
                let art = l.name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&l.artname);
                let geheim = l.nur_spielleitung || [&l.von, &l.nach].iter().any(|p| geheim_im_baum(p) || self.verzeichnis.finde_str(p).is_some_and(|e| e.nur_spielleitung));
                Some(format!("- {}", mit_zusatz(format!("{von} – {art} – {nach}"), &[], geheim)))
            })
            .collect();
        if !linien.is_empty() {
            linien.sort_by(|a, b| vergleich(a, b));
            linien.dedup();
            aus.push_str(&format!("\n## Verbindungen im Stammbaum\n\nGelesen von links nach rechts: Die Angabe in der Mitte sagt, was die zweite Person für die erste ist.\n\n{}\n", linien.join("\n")));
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
    fn ohne_kennungen(&self, text: &str, genannt: &mut HashSet<String>, marken: bool) -> String {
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
                    aus.push_str(&self.ohne_kennungen(&innen, genannt, marken));
                    if let Some(e) = self.verzeichnis.finde_str(k.trim())
                        && genannt.insert(e.kennung.als_str().to_string())
                    {
                        let anders = !darstellung::klartext(&innen).to_lowercase().contains(&e.titel.to_lowercase());
                        let geheim = marken && e.nur_spielleitung;
                        if anders || geheim {
                            aus.push_str(&format!(" (Artikel: {})", mit_zusatz(e.titel.clone(), &[], geheim)));
                        }
                    }
                } else if darstellung::adresse_erlaubt(&ziel) {
                    aus.extend(&z[von..ende]);
                } else {
                    aus.push_str(&self.ohne_kennungen(&innen, genannt, marken));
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

    const KOPF: &str = "uebergeordnet: geheimbund1\nnamen: [Die Alte]\nfelder:\n  status: lebt\n  mitgliedschaft:\n  - wert: eisvolk01\n    rolle: Botin\n  - wert: geheimbund1\n    rolle: Spitzel\n  titel:\n  - wert: Fürstin\n  - wert: Verräterin der Krone\n    sicht: spielleiter\nbeziehungen:\n- art: ehe\n  ziel: berta0001\n- art: elternteil\n  ziel: zora00001\n  sicht: spielleiter\nabsaetze:\n  ab0002:\n    sicht: spielleiter\n  ab0003:\n    sicht:\n      spieler: [konto0001]\n  ab0004:\n    beitrag: true\n  ab0005:\n    beitrag: true\n    sicht: spielleiter\n";
    const TEXT: &str = "Vera traf [die Heilerin](artikel:berta0001) und [einen Bund](artikel:geheimbund1). ![Wappen](figuren/geheimpfad.png)\n\n<!--^ab0002-->\nSie plant den Umsturz.\n\n<!--^ab0003-->\nNur Anna weiß vom Dolch.\n\n<!--^ab0004-->\n## Jugend\n\nSie wuchs in [Eishafen](artikel:eishafen1) auf.\n\n<!--^ab0005-->\n## Plan\n\n<!--^ab0006-->\nOffener Rest.";
    /// Nichts davon darf ohne Haken im Export stehen.
    const VERBOTEN: [&str; 10] = ["## Plan", "Schattenbund", "Spitzel", "Verräterin", "Umsturz", "Dolch", "Zora", "GEHEIM", "Rächer", "geheimpfad"];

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
        let haupt = |k: &str| Hauptteil::von(&v.lies(&Kennung::parse(k).unwrap()).unwrap());
        let nimm = |w: &Wiki, teil: KiTeil| w.ki_export("vera00001", &einst, teil, &haupt("vera00001")).unwrap();
        let offenes_wiki = Wiki::neu(&sicht, &aufbau, &medien);
        let offen = nimm(&offenes_wiki, KiTeil::Artikel).unwrap();
        let offene_beitraege = nimm(&offenes_wiki, KiTeil::Beitraege).unwrap();
        for wort in VERBOTEN {
            assert!(!offen.contains(wort), "„{wort}“ ist geheim:\n{offen}");
            assert!(!offene_beitraege.contains(wort), "„{wort}“ ist geheim:\n{offene_beitraege}");
        }
        for wort in ["# Vera", "Lebewesen › Held", "Die Alte", "Fürstin", "(Botin", "die Heilerin (Artikel: Berta)", "einen Bund.", "[Bild: Wappen]"] {
            assert!(offen.contains(wort), "„{wort}“ fehlt:\n{offen}");
        }
        // S23, S24: getrennt. Der geheime Anfang eines Beitrags macht aus
        // seinem offenen Rest keinen Haupttext.
        for wort in ["## Jugend", "Eishafen", "Offener Rest"] {
            assert!(!offen.contains(wort), "„{wort}“ gehört zu den Beiträgen:\n{offen}");
            assert!(offene_beitraege.contains(wort), "„{wort}“ fehlt:\n{offene_beitraege}");
        }
        assert!(offene_beitraege.starts_with("# Vera: Beiträge\n\n") && !offene_beitraege.contains("Steckbrief") && !offene_beitraege.contains("Heilerin"));
        // Ein ganz geheimer Artikel kommt ohne Haken gar nicht heraus.
        assert!(matches!(offenes_wiki.ki_export("geheimbund1", &einst, KiTeil::Artikel, &haupt("geheimbund1")), Err(Fehler::ArtikelFehlt(_))));

        let voll = Wiki::neu(&v, &aufbau, &medien);
        let alles = nimm(&voll, KiTeil::Artikel).unwrap();
        let alle_beitraege = nimm(&voll, KiTeil::Beitraege).unwrap();
        assert!(alle_beitraege.contains("[GEHEIM: Anfang, nur für die Spielleitung]\n\n## Plan\n\n[GEHEIM: Ende]\n\nOffener Rest"), "{alle_beitraege}");
        assert!(!alle_beitraege.contains("Umsturz"));
        for wort in ["Schattenbund [GEHEIM]", "Verräterin der Krone [GEHEIM]", "[GEHEIM: Anfang, nur für die Spielleitung]\n\nSie plant den Umsturz.\n\nNur Anna weiß vom Dolch.\n\n[GEHEIM: Ende]", "Rächer [GEHEIM]"] {
            assert!(alles.contains(wort), "„{wort}“ fehlt:\n{alles}");
        }
        let bund = |teil| voll.ki_export("geheimbund1", &einst, teil, &haupt("geheimbund1")).unwrap();
        assert!(bund(KiTeil::Artikel).unwrap().contains("[GEHEIM] Der ganze Artikel"));
        assert_eq!(bund(KiTeil::Beitraege), None, "ohne Beiträge gibt es nichts");
        // Namen statt Kennungen, in beiden Fassungen.
        for text in [&offen, &alles, &offene_beitraege, &alle_beitraege] {
            for technisch in ["artikel:", "berta0001", "geheimbund1", "eisvolk01", "eishafen1", "vera00001", "<!--", "figuren/", "konto0001"] {
                assert!(!text.contains(technisch), "„{technisch}“ ist technisch:\n{text}");
            }
        }
    }
    #[test]
    fn stammbaum_mit_personen_daten_und_verbindungen() {
        let (_ort, b, mut v) = bereich_mit_welt();
        let ordner = b.artikel_ordner();
        let person = |k: &str, name: &str, kopf: &str| fs::write(ordner.join(format!("{name}.md")), artikel(k, name, "lebewesen", "Held", kopf, "")).unwrap();
        person("vater0001", "Otto", "zeit:\n  von: \"1200\"\n  bis: \"1250\"\n");
        person("kind00001", "Lena", "beziehungen:\n- art: eltern\n  ziel: vater0001\n- art: ehe\n  ziel: heimlich1\n  sicht: spielleiter\n");
        person("heimlich1", "Kuno", "");
        let kopf = "stammbaum:\n  rahmen: gold\n  oberhaupt: vater0001\n  personen:\n  - id: vater0001\n    x: 0\n    y: 0\n  - id: kind00001\n    x: 0\n    y: 1\n  - id: heimlich1\n    x: 1\n    y: 1\n    sicht: spielleiter\n";
        fs::write(ordner.join("Baum.md"), artikel("baum00001", "Haus Otto", "welt-zeit", "Stammbäume", kopf, "Ein altes Haus.")).unwrap();
        v.aktualisiere().unwrap();
        let (aufbau, medien, einst) = (b.aufbau().unwrap(), b.medien_ordner(), Wikieinstellungen::default());
        let haupt = Hauptteil::von(&v.lies(&Kennung::parse("baum00001").unwrap()).unwrap());
        let nimm = |v: &Verzeichnis| Wiki::neu(v, &aufbau, &medien).ki_export("baum00001", &einst, KiTeil::Artikel, &haupt).unwrap().unwrap();
        let offen = nimm(&v.fuer(&Betrachter::Zuschauer));
        for wort in ["# Haus Otto", "## Personen im Stammbaum", "Otto (geboren 1200", "gestorben 1250", "Oberhaupt der Familie", "- Lena", "Lena – ", " – Otto", "Ein altes Haus."] {
            assert!(offen.contains(wort), "„{wort}“ fehlt:\n{offen}");
        }
        assert!(!offen.contains("Kuno") && !offen.contains("GEHEIM"), "{offen}");
        let alles = nimm(&v);
        assert!(alles.contains("- Kuno [GEHEIM]"), "{alles}");
        assert!(alles.lines().any(|z| z.contains("Lena") && z.contains("Kuno") && z.ends_with("[GEHEIM]")), "{alles}");
        for technisch in ["vater0001", "kind00001", "heimlich1", "baum00001"] {
            assert!(!alles.contains(technisch), "{alles}");
        }
    }

    /// Der Kopfteil dient auch den Aufträgen an die KI. Am Export darf sich
    /// dadurch kein Zeichen ändern.
    #[test]
    fn export_bleibt_zeichen_fuer_zeichen_gleich() {
        let (_ort, b, mut v) = bereich_mit_welt();
        let ordner = b.artikel_ordner();
        let kopf = KOPF.replace("felder:\n", "tags: [Rat, Norden]\nzeit:\n  von: \"1200\"\n  bis: \"1250\"\nfelder:\n  motto: \"[Freund](artikel:berta0001) der [Nacht](artikel:geheimbund1)\"\n");
        fs::write(ordner.join("Vera.md"), artikel("vera00001", "Vera", "lebewesen", "Held", &kopf, TEXT)).unwrap();
        fs::write(ordner.join("Bund.md"), artikel("geheimbund1", "Schattenbund", "organisationen", "Kulte", "", "Ein Bund.").replace("sicht: alle\nstand", "sicht: spielleiter\nstand")).unwrap();
        v.aktualisiere().unwrap();
        let (aufbau, medien, einst) = (b.aufbau().unwrap(), b.medien_ordner(), Wikieinstellungen::default());
        let haupt = Hauptteil::von(&v.lies(&Kennung::parse("vera00001").unwrap()).unwrap());
        let nimm = |v: &Verzeichnis| Wiki::neu(v, &aufbau, &medien).ki_export("vera00001", &einst, KiTeil::Artikel, &haupt).unwrap().unwrap();
        assert_eq!(nimm(&v), "# Vera\n\n- Kategorie: Lebewesen › Held\n- Gehört zu: Schattenbund [GEHEIM]\n- Bearbeitungsstand: Altstand\n- Weitere Namen: Die Alte\n- Tags: Rat, Norden\n\n## Steckbrief\n\n- Geboren: 1200 n.d.g.K\n- Gestorben: 1250 n.d.g.K\n- Alter beim Tod: etwa 50 Jahre\n- Status: lebt\n- Mitgliedschaft: Eisvolk (Botin); Schattenbund (Spitzel) [GEHEIM]\n- Motto: Freund (Artikel: Berta) der Nacht (Artikel: Schattenbund [GEHEIM])\n- Titel: Fürstin; Verräterin der Krone [GEHEIM]\n\n## Beziehungen\n\n- Ehe: Berta\n- Elternteil: Zora [GEHEIM]\n\n## Text\n\nVera traf die Heilerin und einen Bund. [Bild: Wappen]\n\n[GEHEIM: Anfang, nur für die Spielleitung]\n\nSie plant den Umsturz.\n\nNur Anna weiß vom Dolch.\n\n[GEHEIM: Ende]\n");
        assert_eq!(nimm(&v.fuer(&Betrachter::Zuschauer)), "# Vera\n\n- Kategorie: Lebewesen › Held\n- Bearbeitungsstand: Altstand\n- Weitere Namen: Die Alte\n- Tags: Rat, Norden\n\n## Steckbrief\n\n- Geboren: 1200 n.d.g.K\n- Gestorben: 1250 n.d.g.K\n- Alter beim Tod: etwa 50 Jahre\n- Status: lebt\n- Mitgliedschaft: Eisvolk (Botin)\n- Motto: Freund (Artikel: Berta) der Nacht\n- Titel: Fürstin\n\n## Beziehungen\n\n- Ehe: Berta\n\n## Text\n\nVera traf die Heilerin und einen Bund. [Bild: Wappen]\n");
    }

    #[test]
    fn ki_angaben_sind_flach_ohne_marken_und_ohne_bearbeitungsstand() {
        let (_ort, b, mut v) = bereich_mit_welt();
        let ordner = b.artikel_ordner();
        fs::write(ordner.join("Vera.md"), artikel("vera00001", "Vera", "lebewesen", "Held", KOPF, TEXT)).unwrap();
        fs::write(ordner.join("Bund.md"), artikel("geheimbund1", "Schattenbund", "organisationen", "Kulte", "", "Ein Bund.").replace("sicht: alle\nstand", "sicht: spielleiter\nstand")).unwrap();
        // Viele Beziehungen von außen: Ihre Reihenfolge im Verzeichnis ist Zufall.
        for i in 0..12 {
            fs::write(ordner.join(format!("K{i}.md")), artikel(&format!("kind{i:05}"), &format!("Kind {i}"), "lebewesen", "Held", "beziehungen:\n- art: elternteil\n  ziel: vera00001\n", "")).unwrap();
        }
        v.aktualisiere().unwrap();
        let (aufbau, medien, einst) = (b.aufbau().unwrap(), b.medien_ordner(), Wikieinstellungen::default());
        let nimm = |v: &Verzeichnis| Wiki::neu(v, &aufbau, &medien).ki_angaben("vera00001", &einst).unwrap();
        let alles = nimm(&v);
        for zeile in ["Kategorie: Lebewesen › Held", "Gehört zu: Schattenbund", "Mitgliedschaft: Eisvolk (Botin); Schattenbund (Spitzel)", "Ehe: Berta"] {
            assert!(alles.iter().any(|z| z == zeile), "„{zeile}“ fehlt: {alles:?}");
        }
        assert!(!alles.iter().any(|z| z.contains("GEHEIM") || z.contains("Altstand") || z.contains('#') || z.contains('\n')), "{alles:?}");
        let offen = nimm(&v.fuer(&Betrachter::Zuschauer));
        assert!(!offen.iter().any(|z| VERBOTEN.iter().any(|w| z.contains(w))), "{offen:?}");
        for _ in 0..5 {
            let mut frisch = Verzeichnis::neu(&ordner);
            frisch.aktualisiere().unwrap();
            assert_eq!(nimm(&frisch), alles, "die Reihenfolge steht fest");
        }
    }
}
