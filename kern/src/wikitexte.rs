//! Der Ordner „Wiki-Texte“ (0.5.5): alle Artikel als lesbare
//! Markdown-Dateien neben dem Datenordner, eine Datei je Artikel.
//!
//! Der Ordner ist nur eine Kopie. Die App schreibt hinein und liest ihn nie
//! wieder ins Wiki ein. Er ist unverschlüsselt und enthält auch Geheimes;
//! jede geheime Stelle steht zwischen Marken. Weil er außerhalb des
//! Datenordners liegt, kommt er in keine Sicherung, keinen Abgleich, keinen
//! Export und zu keinem Spieler.
//!
//! Gelöscht wird nur, was die App selbst angelegt hat. Das steht in
//! [`LISTE`], geschrieben jeweils vor der ersten Änderung.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::artikel::text;
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::sicht::{Betrachter, Sicht};
use crate::wiki::{Verzeichnis, Wiki};
use crate::{platte, raetsel};

pub mod zusammen;

pub const ORDNER: &str = "Wiki-Texte";
/// Was die App hier angelegt hat, und zu welchem Datenordner es gehört.
const LISTE: &str = ".wiki-texte.json";
const LIESMICH: &str = "LIESMICH.md";
const LIESMICH_TEXT: &str = "# Wiki-Texte\n\nDiesen Ordner schreibt Kaiserreich. Er enthält jeden Artikel als Kopie zum Lesen, auch Geheimes, unverschlüsselt.\n\n- Änderungen hier kommen nie ins Wiki. Die App überschreibt sie.\n- `geheim: ja` heißt: Der ganze Artikel ist nur für die Spielleitung. `geheim: teilweise` heißt: Einzelne Stellen sind es.\n- Geheime Absätze stehen einzeln zwischen `[GEHEIM: Anfang, nur für die Spielleitung]` und `[GEHEIM: Ende]`, geheime Angaben tragen `[GEHEIM]`.\n- Nichts Geheimes darf in etwas, das Spieler sehen.\n- Verweist ein offener Satz auf einen geheimen Artikel, steht am Satz keine Marke. Das zeigt erst die Datei des Artikels.\n- Bilder und Historikbäume fehlen.\n\n## So findest du als KI schnell das Richtige\n\nLies nie alle verlinkten Artikel. Es sind schnell mehrere hundert.\n\n1. Speichere den Auftrag als Textdatei. Starte `python3 suche.py finde --kern \"Artikel A; Artikel B\" --auftrag auftrag.txt --nach <Ordner außerhalb von Wiki-Texte>`. Kern sind die Artikel, die bearbeitet werden.\n2. Lies die Kernartikel ganz: `python3 suche.py lies \"Artikel A\"`.\n3. Lies die Fundstellen der Reihe nach, das Wichtigste steht vorn. Sind es mehr als zwei Dateien, lies zwei und starte die Suche dann für jeden Artikel einzeln, wenn er dran ist.\n4. Lies weitere Artikel nur ganz, wenn eine Fundstelle nicht reicht, höchstens 100.000 Zeichen zusätzlich. Bei langen Artikeln nur Abschnitte: `python3 suche.py lies \"Artikel C\" --teil \"Stichwort\"`.\n5. Themen ohne eigenen Artikel findest du mit `python3 suche.py wort \"Stichwort\"`.\n6. Sag am Ende, was du ganz und was du nur als Fundstelle gelesen hast.\n\n`[GEHEIM]` vor einer Zeile und `(GEHEIM)` hinter einem Titel gelten weiter. Heißt der Befehl auf deinem Gerät `python` statt `python3`, nimm den.\n\nOhne Python: Dateinamen durchsehen, Kernartikel lesen, dann im Ordner nach ihren Namen suchen und nur die Trefferabsätze lesen.\n\nAusschalten lässt sich der Ordner in den Einstellungen unter „Sicherung und Daten“.\n";
/// Das Suchprogramm für KIs (0.5.8). Dieselben Regeln in Rust: [`zusammen`].
const SUCHE: &str = "suche.py";
const SUCHE_TEXT: &str = include_str!("wikitexte/suche.py");
/// Was die App neben den Artikeln in den Ordner legt.
const BEIGABEN: [(&str, &str); 2] = [(LIESMICH, LIESMICH_TEXT), (SUCHE, SUCHE_TEXT)];
const ANFANG: &str = "[GEHEIM: Anfang, nur für die Spielleitung]";
const ENDE: &str = "[GEHEIM: Ende]";

fn geht_nicht(was: &str) -> impl Fn(std::io::Error) -> Fehler + '_ {
    move |e| Fehler::Wikitexte { grund: format!("{was}: {e}") }
}

/// Wo der Ordner für diesen Datenordner liegt: daneben, nie darin.
pub fn ordner_neben(datenordner: &Path) -> Ergebnis<PathBuf> {
    platz_neben(datenordner, ORDNER)
}

pub(crate) fn platz_neben(datenordner: &Path, name: &str) -> Ergebnis<PathBuf> {
    let ziel = datenordner.parent().filter(|p| !p.as_os_str().is_empty()).map(|p| p.join(name));
    let ziel = ziel.ok_or_else(|| Fehler::Wikitexte { grund: format!("Neben diesem Datenordner ist kein Platz für den Ordner „{name}“.") })?;
    if platte::liegt_in(&ziel, datenordner).map_err(geht_nicht("Der Ort lässt sich nicht prüfen"))? {
        return Err(Fehler::Wikitexte { grund: format!("Der Ordner „{name}“ darf nicht im Datenordner liegen.") });
    }
    Ok(ziel)
}

/// Ein kurzer Name für den Merkzettel zu diesem Datenordner.
pub fn merkname(datenordner: &Path) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(datenordner.to_string_lossy().to_lowercase().as_bytes()).iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Liegt dieser Ort in einem Ordner, der sich von selbst ins Netz hochlädt?
pub fn in_einer_cloud(pfad: &Path) -> bool {
    let p = pfad.to_string_lossy().to_lowercase();
    ["onedrive", "dropbox", "google drive", "googledrive", "icloud", "nextcloud"].iter().any(|w| p.contains(w))
}

// ---------- Was in den Dateien steht ----------

/// Alle Artikel eines Arbeitsbereichs: Pfad im Ordner und Inhalt. `ganz` ist
/// das ganze Verzeichnis, nie die Sicht eines Betrachters.
pub fn texte(bereich: &Arbeitsbereich, ganz: &Verzeichnis) -> Ergebnis<BTreeMap<String, String>> {
    if ganz.ist_sicht() {
        return Err(Fehler::NurSpielleitung);
    }
    let (aufbau, medien) = (bereich.aufbau()?, bereich.medien_ordner());
    let einst = bereich.angaben.einstellungen.wiki.clone().bereinigt();
    let wiki = Wiki::neu(ganz, &aufbau, &medien).mit_einstellungen(&einst);
    let offen = ganz.fuer(&Betrachter::Zuschauer);
    let tippstand = if einst.raetsel {
        let lage = bereich.tipplage(ganz, &offen)?;
        let bestand = raetsel::bestand(ganz, &offen, &aufbau);
        bestand.values().flatten().filter(|(_, k)| k.geeignet).map(|(k, _)| (k.clone(), lage.wort(k))).collect()
    } else {
        HashMap::new()
    };
    let mut aus = BTreeMap::new();
    for e in ganz.eintraege() {
        let datei = ganz.datei(&e.kennung).ok_or_else(|| Fehler::ArtikelFehlt(e.kennung.als_str().to_string()))?;
        let Ok(rel) = datei.strip_prefix(ganz.ordner()) else { continue };
        let mut artikel = ganz.lies(&e.kennung)?;
        // Für die Angaben spielt der Text keine Rolle, und seine Listen kosten Zeit.
        let mut absaetze = std::mem::take(&mut artikel.absaetze);
        let k = &artikel.kopf;
        let mut inhalt = wiki.ki_kopf(&artikel, &einst)?;
        // Was die App Zuschauern verbirgt, gilt auch hier als geheim, etwa
        // eine Liste, die nach einem geheimen Artikel fragt.
        let sichtbar: Option<HashSet<_>> = offen.lies(&e.kennung).ok().map(|a| a.absaetze.into_iter().filter_map(|x| x.id).collect());
        for a in &mut absaetze {
            let Some(id) = &a.id else { continue };
            let sicht = k.absaetze.get(id).and_then(|x| x.sicht.as_ref());
            if sicht.is_some_and(|s| *s != Sicht::Alle) || sichtbar.as_ref().is_some_and(|s| !s.contains(id)) {
                // Eine Marke im Text selbst darf das Ende nicht vortäuschen.
                let innen = text::schliesse_zaun(&a.text).replace("[GEHEIM", "[Geheim");
                a.text = format!("{ANFANG}\n\n{innen}\n\n{ENDE}");
            }
        }
        let haupt = text::fuege_zusammen(&absaetze);
        if !haupt.trim().is_empty() {
            inhalt.push_str(&format!("\n## Text\n\n{haupt}\n"));
        }
        let geheim = if k.sicht != Sicht::Alle {
            "ja"
        } else if inhalt.contains("[GEHEIM") {
            "teilweise"
        } else {
            "nein"
        };
        let als_wert = |s: &str| serde_json::Value::from(s).to_string();
        let mut kopf = format!("---\nkennung: {}\ntitel: {}\ntyp: {}\ngeheim: {geheim}\ngeaendert: {}\n", als_wert(e.kennung.als_str()), als_wert(&k.titel), als_wert(&k.typ), k.geaendert);
        if let Some(wort) = tippstand.get(e.kennung.als_str()) {
            kopf.push_str(&format!("kaiserle_tipps: {wort}\n"));
        }
        aus.insert(format!("{}/{}", bereich.ordnername(), rel.to_string_lossy().replace('\\', "/")), format!("{kopf}---\n\n{inhalt}"));
    }
    Ok(aus)
}

// ---------- Der Ordner ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Liste {
    datenordner: PathBuf,
    dateien: BTreeSet<String>,
}

/// Was ein Durchgang getan hat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Durchgang {
    pub artikel: usize,
    pub geschrieben: usize,
    pub entfernt: usize,
}

/// Nur Pfade, die wirklich im Ordner bleiben.
fn pfad_in(ordner: &Path, rel: &str) -> Option<PathBuf> {
    let p = Path::new(rel);
    (!rel.is_empty() && !rel.contains(':') && p.components().all(|c| matches!(c, Component::Normal(_)))).then(|| ordner.join(p))
}

fn lies_liste(ordner: &Path) -> Ergebnis<Option<Liste>> {
    match std::fs::read(ordner.join(LISTE)) {
        Ok(b) => serde_json::from_slice(&b).map(Some).map_err(|_| Fehler::Wikitexte { grund: format!("Die Liste der App im Ordner „{}“ ist beschädigt. Bitte benenne den Ordner um, dann legt die App einen neuen an.", ordner.display()) }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(geht_nicht("Der Ordner lässt sich nicht lesen")(e)),
    }
}

/// Erst daneben, dann in einem Zug an seinen Platz: nie halb geschrieben.
fn schreibe(pfad: &Path, inhalt: &[u8]) -> Ergebnis<()> {
    let nicht = geht_nicht("Eine Datei im Ordner „Wiki-Texte“ lässt sich nicht schreiben");
    if let Some(o) = pfad.parent() {
        platte::create_dir_all(o).map_err(&nicht)?;
    }
    let hilfe = pfad.with_file_name(format!(".{}.tmp", crate::kennung::AbsatzId::neu()));
    platte::write(&hilfe, inhalt).and_then(|_| platte::rename(&hilfe, pfad)).map_err(|e| {
        let _ = platte::remove_file(&hilfe);
        nicht(e)
    })
}

fn entferne_datei(pfad: &Path) -> Ergebnis<()> {
    match platte::remove_file(pfad) {
        Err(e) if !matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => Err(geht_nicht("Eine Datei im Ordner „Wiki-Texte“ lässt sich nicht entfernen")(e)),
        _ => Ok(()),
    }
}

/// Nimmt leere Ordner von hier bis unter `ordner` weg. Was nicht leer ist, bleibt.
fn raeume_ordner(ordner: &Path, dateien: impl Iterator<Item = PathBuf>) {
    let mut eltern: BTreeSet<PathBuf> = BTreeSet::new();
    for d in dateien {
        eltern.extend(d.ancestors().skip(1).take_while(|p| *p != ordner).map(Path::to_path_buf));
    }
    // Rückwärts: die tieferen zuerst.
    for p in eltern.iter().rev() {
        let _ = platte::remove_dir(p);
    }
}

fn summe(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// Hält den Ordner auf dem Stand des Wikis. Merkt sich, was dort steht; beim
/// ersten Durchgang nach dem Start vergleicht er die Dateien selbst.
#[derive(Debug)]
pub struct Schreiber {
    ordner: PathBuf,
    datenordner: PathBuf,
    bekannt: Option<HashMap<String, u64>>,
    beigaben: &'static [(&'static str, &'static str)],
}

impl Schreiber {
    pub fn neu(ordner: &Path, datenordner: &Path) -> Self {
        Self { ordner: ordner.to_path_buf(), datenordner: datenordner.to_path_buf(), bekannt: None, beigaben: &BEIGABEN }
    }

    /// Für einen anderen Ordner nach derselben Art, mit eigenen Beigaben.
    pub fn mit(self, beigaben: &'static [(&'static str, &'static str)]) -> Self {
        Self { beigaben, ..self }
    }

    pub fn ordner(&self) -> &Path {
        &self.ordner
    }

    /// Hat die App hier schon etwas für diesen Datenordner angelegt?
    pub fn angelegt(&self) -> bool {
        self.ordner.join(LISTE).is_file() && self.liste().is_ok()
    }

    /// Darf die App diesen Ordner benutzen? Einen fremden fasst sie nicht an.
    fn liste(&self) -> Ergebnis<Liste> {
        match lies_liste(&self.ordner)? {
            Some(l) if l.datenordner == self.datenordner => Ok(l),
            Some(l) => Err(Fehler::Wikitexte { grund: format!("Der Ordner „{}“ gehört zu einem anderen Datenordner: {}", self.ordner.display(), l.datenordner.display()) }),
            None if std::fs::read_dir(&self.ordner).is_ok_and(|mut i| i.next().is_some()) => {
                Err(Fehler::Wikitexte { grund: format!("Den Ordner „{}“ gibt es schon, und er ist nicht von der App. Bitte benenne ihn um.", self.ordner.display()) })
            }
            None => Ok(Liste { datenordner: self.datenordner.clone(), dateien: BTreeSet::new() }),
        }
    }

    /// Bringt den Ordner auf `soll`. Was zu einem Arbeitsbereich aus
    /// `unberuehrt` gehört (Name seines Ordners), bleibt, wie es ist: Er war
    /// gerade nicht lesbar.
    pub fn gleiche_ab(&mut self, soll: &BTreeMap<String, String>, unberuehrt: &HashSet<String>) -> Ergebnis<Durchgang> {
        let alt = self.liste()?;
        let bekannt = self.bekannt.take();
        let bleibt = |rel: &str| rel.split('/').next().is_some_and(|b| unberuehrt.contains(b));
        // Windows unterscheidet Groß und Klein nicht: Eine Datei, die nur
        // anders geschrieben wird, darf nicht als überzählig gelten.
        let gleich: HashSet<String> = soll.keys().map(|k| k.to_lowercase()).collect();
        let weg: Vec<&String> = alt.dateien.iter().filter(|d| !soll.contains_key(*d) && !bleibt(d)).collect();
        let mut stand: HashMap<String, u64> = HashMap::new();
        let mut neu: Vec<(&String, PathBuf, &String)> = Vec::new();
        for (rel, inhalt) in soll {
            let Some(pfad) = pfad_in(&self.ordner, rel) else { continue };
            let s = summe(inhalt);
            let steht = match &bekannt {
                Some(b) => b.get(rel) == Some(&s),
                None => std::fs::read(&pfad).is_ok_and(|b| b == inhalt.as_bytes()),
            };
            if !steht {
                neu.push((rel, pfad, inhalt));
            }
            stand.insert(rel.clone(), s);
        }
        let liste = Liste { datenordner: self.datenordner.clone(), dateien: soll.keys().chain(alt.dateien.iter().filter(|d| bleibt(d))).cloned().collect() };
        let durchgang = Durchgang { artikel: liste.dateien.len(), geschrieben: neu.len(), entfernt: weg.len() };
        let als_text = |l: &Liste| serde_json::to_vec_pretty(l).expect("immer schreibbar");
        if liste != alt || !self.ordner.join(LISTE).is_file() {
            // Erst merken, dann schreiben: Endet die App mittendrin, weiß der
            // nächste Durchgang trotzdem von jeder Datei.
            let beide = Liste { datenordner: self.datenordner.clone(), dateien: liste.dateien.union(&alt.dateien).cloned().collect() };
            schreibe(&self.ordner.join(LISTE), &als_text(&beide))?;
        }
        for d in &weg {
            if let Some(p) = pfad_in(&self.ordner, d).filter(|_| !gleich.contains(&d.to_lowercase())) {
                entferne_datei(&p)?;
            }
        }
        for (_, pfad, inhalt) in &neu {
            schreibe(pfad, inhalt.as_bytes())?;
        }
        raeume_ordner(&self.ordner, weg.iter().filter_map(|d| pfad_in(&self.ordner, d)));
        if bekannt.is_none() {
            for (name, inhalt) in self.beigaben {
                let pfad = self.ordner.join(name);
                if std::fs::read(&pfad).ok().as_deref() != Some(inhalt.as_bytes()) {
                    schreibe(&pfad, inhalt.as_bytes())?;
                }
            }
        }
        if liste != alt {
            schreibe(&self.ordner.join(LISTE), &als_text(&liste))?;
        }
        self.bekannt = Some(stand);
        Ok(durchgang)
    }

    /// Entfernt alles, was die App hier angelegt hat. `true`, wenn danach
    /// noch eigene Dateien darin liegen und der Ordner deshalb bleibt.
    pub fn entferne(&mut self) -> Ergebnis<bool> {
        self.bekannt = None;
        if !self.ordner.exists() {
            return Ok(false);
        }
        let liste = self.liste()?;
        let pfade: Vec<PathBuf> = liste.dateien.iter().filter_map(|d| pfad_in(&self.ordner, d)).collect();
        for p in &pfade {
            entferne_datei(p)?;
        }
        raeume_ordner(&self.ordner, pfade.into_iter());
        for (name, inhalt) in self.beigaben {
            let pfad = self.ordner.join(name);
            if std::fs::read(&pfad).is_ok_and(|b| b == inhalt.as_bytes()) {
                entferne_datei(&pfad)?;
            }
        }
        // Die Liste zuletzt: Bricht es vorher ab, geht es beim nächsten Mal weiter.
        entferne_datei(&self.ordner.join(LISTE))?;
        let _ = platte::remove_dir(&self.ordner);
        Ok(self.ordner.exists())
    }
}

#[cfg(test)]
#[path = "wikitexte_tests.rs"]
mod tests;
