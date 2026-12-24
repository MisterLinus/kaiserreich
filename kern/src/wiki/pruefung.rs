//! Die Datenprüfung des Debug-Menüs: Sie sucht im Wiki nach Fehlern, die
//! beim Lesen nicht auffallen, und meldet sie. Sie ändert nichts, weder
//! einen Artikel noch eine andere Datei; reparieren muss der Admin selbst.
//!
//! Gesucht wird nach
//! - Verweisen auf Artikel, die es nicht gibt (im Text, als übergeordneter
//!   Artikel, in Verweis-Feldern und in Beziehungen),
//! - Kennungen, die mehrere Dateien tragen,
//! - Artikeln ohne gültige Kategorie,
//! - Bildern im Kopf eines Artikels, deren Datei fehlt,
//! - Fehlern in Stammbäumen (Personen ohne Artikel, Linien ins Leere,
//!   doppelte Zeichen an einer Person wie im Fall Garvius),
//! - Dateien, die sich nicht lesen lassen,
//! - Platzhaltern in Stammbäumen, die Spieler sehen können (ein Hinweis zum
//!   Nachsehen, kein Fehler: Ob ihr Name etwas verrät, weiß nur die
//!   Spielleitung),
//! - sichtbaren Überschriften, unter denen alles geheim ist (ebenso nur ein
//!   Hinweis, 0.5.6).

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use serde::Serialize;

use super::Wiki;
use super::darstellung::ueberschrift;
use super::stammbaum::ist_platzhalter;
use super::verzeichnis::Eintrag;
use crate::artikel::Artikel;
use crate::artikel::text::Absatz;
use crate::aufbau::Feldart;
use crate::kennung::Kennung;
use crate::sicht::{Freigabe, Sicht};

/// Was für ein Fehler gefunden wurde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fundart {
    KaputterVerweis,
    DoppelteKennung,
    OhneKategorie,
    BildFehlt,
    Stammbaum,
    Unlesbar,
    /// Kein Fehler, nur zum Nachsehen.
    PlatzhalterSichtbar,
    /// Kein Fehler, nur zum Nachsehen.
    LeereUeberschrift,
}

/// Ein gefundener Fehler.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fund {
    pub art: Fundart,
    /// Der Artikel oder Baum, in dem der Fehler steckt. Ein Klick öffnet ihn.
    pub kennung: Option<String>,
    pub titel: String,
    /// Der Fund ist ein Stammbaum (öffnet den Baum statt des Artikels).
    pub stammbaum: bool,
    /// Was genau nicht stimmt.
    pub text: String,
    /// Die betroffene Datei, relativ zum Artikelordner.
    pub datei: Option<String>,
}

/// Das Ergebnis einer Prüfung.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pruefbericht {
    /// Wie viele Artikel geprüft wurden.
    pub artikel: usize,
    pub funde: Vec<Fund>,
}

fn dateiname(e: &Eintrag) -> Option<String> {
    Some(e.datei.to_string_lossy().replace('\\', "/"))
}

/// Sieht jemand aus `oben` nichts von dem, was `unten` sehen darf?
fn fehlt_jemand(oben: &Sicht, unten: &Freigabe) -> bool {
    match oben {
        Sicht::Alle => true,
        Sicht::Spielleiter => false,
        // Ob jemand über eine Gruppe dabei ist, steht hier nicht. Im Zweifel kein Fund.
        Sicht::Auswahl { spieler, gruppen } => gruppen.iter().any(|g| !unten.gruppen.contains(g)) || (unten.gruppen.is_empty() && spieler.iter().any(|s| !unten.spieler.contains(s))),
    }
}

/// Die Stellen der Überschriften, unter denen Spieler nichts sehen. Dieselbe
/// Regel gilt im Editor (`src/lib/leereUeberschriften.ts`).
pub(super) fn leere_ueberschriften(artikel: &Artikel) -> Vec<usize> {
    let angaben = |a: &Absatz| a.id.as_ref().and_then(|id| artikel.kopf.absaetze.get(id));
    let hoehe = |a: &Absatz| a.text.lines().next().and_then(ueberschrift).map(|(h, _)| h);
    let mut aus = Vec::new();
    'kopf: for (i, kopf) in artikel.absaetze.iter().enumerate() {
        let Some(h) = hoehe(kopf) else { continue };
        if kopf.text.lines().skip(1).any(|z| !z.trim().is_empty()) {
            continue;
        }
        let oben = angaben(kopf).and_then(|a| a.sicht.as_ref()).filter(|s| **s != Sicht::Alle).unwrap_or(&artikel.kopf.sicht);
        let mut unten = Freigabe::default();
        let mut geheimes = false;
        for a in &artikel.absaetze[i + 1..] {
            if angaben(a).is_some_and(|x| x.beitrag) || hoehe(a).is_some_and(|t| t <= h) {
                break;
            }
            match angaben(a).and_then(|x| x.sicht.as_ref()) {
                None | Some(Sicht::Alle) => continue 'kopf,
                Some(Sicht::Spielleiter) => {}
                Some(Sicht::Auswahl { spieler, gruppen }) => {
                    unten.spieler.extend(spieler.iter().cloned());
                    unten.gruppen.extend(gruppen.iter().cloned());
                }
            }
            geheimes = true;
        }
        if geheimes && fehlt_jemand(oben, &unten) {
            aus.push(i);
        }
    }
    aus
}

impl Wiki<'_> {
    fn fund(&self, art: Fundart, e: &Eintrag, text: String) -> Fund {
        Fund { art, kennung: Some(e.kennung.als_str().to_string()), titel: e.titel.clone(), stammbaum: e.such.stammbaum.is_some(), text, datei: dateiname(e) }
    }

    fn gibt_es(&self, kennung: &str) -> bool {
        self.verzeichnis.finde_str(kennung).is_some()
    }

    /// Prüft das ganze Wiki. Liest nur, schreibt nie.
    pub fn pruefe(&self) -> Pruefbericht {
        let mut funde = Vec::new();
        let mut eintraege: Vec<&Eintrag> = self.verzeichnis.eintraege().collect();
        eintraege.sort_by(|a, b| super::vergleich(&a.titel, &b.titel).then_with(|| a.kennung.cmp(&b.kennung)));

        for e in &eintraege {
            self.pruefe_verweise(e, &mut funde);
            self.pruefe_kategorie(e, &mut funde);
            self.pruefe_bild(e, &mut funde);
            if e.such.stammbaum.is_some() {
                self.pruefe_stammbaum(e, &mut funde);
            }
            self.pruefe_zeichen(e, &mut funde);
            self.pruefe_ueberschriften(e, &mut funde);
        }

        for (kennung, dateien) in self.verzeichnis.doppelte_kennungen() {
            let titel = self.verzeichnis.finde(&kennung).map_or_else(|| kennung.als_str().to_string(), |e| e.titel.clone());
            funde.push(Fund {
                art: Fundart::DoppelteKennung,
                kennung: Some(kennung.als_str().to_string()),
                stammbaum: false,
                text: format!("Die Kennung „{}“ steht in {} Dateien: {}. Die App zeigt nur eine davon.", kennung.als_str(), dateien.len(), dateien.join(", ")),
                titel,
                datei: dateien.first().cloned(),
            });
        }

        for u in self.verzeichnis.unlesbar() {
            funde.push(Fund {
                art: Fundart::Unlesbar,
                kennung: None,
                titel: u.datei.clone(),
                stammbaum: false,
                text: format!("Die Datei lässt sich nicht lesen: {}", u.grund),
                datei: Some(u.datei.clone()),
            });
        }

        funde.sort_by_key(|f| f.art);
        Pruefbericht { artikel: self.verzeichnis.anzahl(), funde }
    }

    fn pruefe_verweise(&self, e: &Eintrag, funde: &mut Vec<Fund>) {
        for v in &e.verweise {
            if !self.gibt_es(v.ziel.als_str()) {
                funde.push(self.fund(Fundart::KaputterVerweis, e, format!("Der Text verweist auf „{}“, diesen Artikel gibt es nicht.", v.ziel.als_str())));
            }
        }
        if let Some(oben) = &e.uebergeordnet
            && !self.gibt_es(oben.als_str())
        {
            funde.push(self.fund(Fundart::KaputterVerweis, e, format!("Der übergeordnete Artikel „{}“ fehlt.", oben.als_str())));
        }
        let mut gemeldet: HashSet<(String, String)> = HashSet::new();
        for a in &e.such.angaben {
            let Some(def) = self.felddef(&e.typ, &a.feld) else { continue };
            if def.art != Feldart::Verweis || a.wert.trim().is_empty() || self.gibt_es(&a.wert) {
                continue;
            }
            // Freier Text in einem Verweis-Feld ist kein Verweis; nur Kennungen zählen.
            if Kennung::parse(&a.wert).is_err() || !gemeldet.insert((a.feld.clone(), a.wert.clone())) {
                continue;
            }
            funde.push(self.fund(Fundart::KaputterVerweis, e, format!("Das Feld „{}“ verweist auf „{}“, diesen Artikel gibt es nicht.", def.name, a.wert)));
        }
        for b in &e.such.beziehungen {
            if !self.gibt_es(b.ziel.als_str()) {
                let art = self.aufbau.beziehungsarten.iter().find(|x| x.kennung == b.art).map_or_else(|| b.art.clone(), |x| x.name.clone());
                funde.push(self.fund(
                    Fundart::KaputterVerweis,
                    e,
                    format!("Die Beziehung „{art}“ zeigt auf „{}“, diesen Artikel gibt es nicht.", b.ziel.als_str()),
                ));
            }
        }
    }

    fn pruefe_kategorie(&self, e: &Eintrag, funde: &mut Vec<Fund>) {
        if e.typ.trim().is_empty() {
            funde.push(self.fund(Fundart::OhneKategorie, e, "Der Artikel hat keine Kategorie.".into()));
            return;
        }
        match self.aufbau.kategorie(&e.typ) {
            None => funde.push(self.fund(Fundart::OhneKategorie, e, format!("Die Kategorie „{}“ gibt es nicht.", e.typ))),
            Some(k) => {
                if let Some(unter) = &e.unter
                    && !k.unter.iter().any(|u| u == unter)
                {
                    funde.push(self.fund(Fundart::OhneKategorie, e, format!("Die Unter-Kategorie „{unter}“ gibt es in „{}“ nicht.", k.name)));
                }
            }
        }
    }

    fn pruefe_bild(&self, e: &Eintrag, funde: &mut Vec<Fund>) {
        let Some(bild) = e.bild.as_deref().map(str::trim).filter(|b| !b.is_empty()) else { return };
        let ungueltig = bild.split(['/', '\\']).any(|t| t == "..") || Path::new(bild).is_absolute();
        if ungueltig {
            funde.push(self.fund(Fundart::BildFehlt, e, format!("Der Bildpfad „{bild}“ zeigt aus dem Medienordner hinaus.")));
        } else if !self.medien.join(bild).is_file() {
            funde.push(self.fund(Fundart::BildFehlt, e, format!("Das Bild „{bild}“ fehlt im Medienordner.")));
        }
    }

    /// Zeichen, die eine Person im Stammbaum mehrfach trägt. Sie ließen
    /// bis 0.3.1 einen ganzen Baum leer erscheinen (Fall Garvius).
    fn pruefe_zeichen(&self, e: &Eintrag, funde: &mut Vec<Fund>) {
        let mut gesehen: BTreeMap<&str, usize> = BTreeMap::new();
        for a in &e.such.angaben {
            if self.felddef(&e.typ, &a.feld).is_some_and(|d| d.im_stammbaum) && self.gibt_es(&a.wert) {
                *gesehen.entry(a.wert.as_str()).or_default() += 1;
            }
        }
        for (kennung, mal) in gesehen.into_iter().filter(|(_, mal)| *mal > 1) {
            let titel = self.verzeichnis.finde_str(kennung).map_or(kennung, |z| z.titel.as_str());
            funde.push(self.fund(
                Fundart::Stammbaum,
                e,
                format!("„{titel}“ steht {mal} Mal unter den Zeichen im Stammbaum. Das kann die Anzeige eines Baums stören, in dem die Person steht."),
            ));
        }
    }

    /// Überschriften, die Spieler sehen, obwohl darunter alles geheim ist.
    fn pruefe_ueberschriften(&self, e: &Eintrag, funde: &mut Vec<Fund>) {
        // Was sich nicht lesen lässt, steht schon unter „Unlesbar“.
        let Ok(artikel) = self.verzeichnis.lies(&e.kennung) else { return };
        let namen: Vec<String> = leere_ueberschriften(&artikel)
            .into_iter()
            .filter_map(|i| ueberschrift(artikel.absaetze[i].text.lines().next()?).map(|(_, name)| format!("„{name}“")))
            .collect();
        if !namen.is_empty() {
            let was = if namen.len() == 1 { "der Überschrift" } else { "den Überschriften" };
            funde.push(self.fund(Fundart::LeereUeberschrift, e, format!("Unter {was} {} ist alles geheim oder nur für einzelne Spieler. Die übrigen sehen dort nichts. Im Editor lässt sich die Überschrift mit einem Klick anpassen.", namen.join(", "))));
        }
    }

    fn pruefe_stammbaum(&self, e: &Eintrag, funde: &mut Vec<Fund>) {
        let (sicht, baum) = match self.baum_lesen(e.kennung.als_str()) {
            Ok((_, artikel, baum)) => (artikel.kopf.sicht, baum),
            Err(f) => {
                funde.push(self.fund(Fundart::Stammbaum, e, format!("Der Baum lässt sich nicht lesen: {f}")));
                return;
            }
        };
        if let Some(familie) = &baum.familie
            && !self.gibt_es(familie.als_str())
        {
            funde.push(self.fund(Fundart::Stammbaum, e, format!("Die Familie „{}“ des Baums gibt es nicht.", familie.als_str())));
        }
        let fuer_spieler = |s: &Sicht| *s != Sicht::Spielleiter;
        if fuer_spieler(&sicht) {
            let namen: Vec<String> = baum
                .personen
                .iter()
                .filter(|p| ist_platzhalter(&p.id) && p.sicht.as_ref().is_none_or(fuer_spieler))
                .map(|p| format!("„{}“", p.name.as_deref().map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Unbekannt")))
                .collect();
            if !namen.is_empty() {
                let was = if namen.len() == 1 { "diesen Platzhalter" } else { "diese Platzhalter" };
                funde.push(self.fund(Fundart::PlatzhalterSichtbar, e, format!("Spieler können {was} sehen: {}. Bitte prüfen, ob das so sein soll.", namen.join(", "))));
            }
        }
        let mut ids: HashSet<&str> = HashSet::new();
        for p in &baum.personen {
            if !ids.insert(p.id.as_str()) {
                funde.push(self.fund(Fundart::Stammbaum, e, format!("„{}“ steht doppelt im Baum.", self.name_im_baum(&p.id, p.name.as_deref()))));
            }
            if !ist_platzhalter(&p.id) && !self.gibt_es(&p.id) {
                funde.push(self.fund(Fundart::Stammbaum, e, format!("Die Person „{}“ hat keinen Artikel mehr.", p.id)));
            }
        }
        for l in &baum.linien {
            for ende in [&l.von, &l.nach] {
                if !ids.contains(ende.as_str()) {
                    funde.push(self.fund(Fundart::Stammbaum, e, format!("Eine Linie führt zu „{ende}“, der nicht im Baum steht.")));
                }
            }
        }
    }

    fn name_im_baum(&self, id: &str, name: Option<&str>) -> String {
        name.map(str::to_string).or_else(|| self.verzeichnis.finde_str(id).map(|z| z.titel.clone())).unwrap_or_else(|| id.to_string())
    }
}
