//! Der Papierkorb. Was gelöscht wird, landet hier und lässt sich zurückholen.
//! Er leert sich nie von selbst.
//!
//! Es gibt einen Papierkorb im Datenordner (für gelöschte Arbeitsbereiche
//! und Dateien, die zu keinem Bereich gehören) und einen in jedem
//! Arbeitsbereich. So reist Gelöschtes mit seinem Bereich mit.
//!
//! ```text
//! <Grundordner>/papierkorb/
//!   <Kennung>/
//!     eintrag.toml     was es war, woher es kam, wann es gelöscht wurde
//!     inhalt/<Name>    die Datei oder der Ordner selbst
//! ```

use std::fs;
use std::path::{Component, Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::artikel::kopf::jetzt;
use crate::dateiname::{freier_pfad, vergleichsform};
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::FORMATVERSION;
use crate::kennung::Kennung;

pub const ORDNER: &str = "papierkorb";
const EINTRAG_DATEI: &str = "eintrag.toml";
const INHALT: &str = "inhalt";

/// Was im Papierkorb liegt. Mit dem Wiki kommen Artikel dazu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Art {
    Arbeitsbereich,
    /// Ein Hintergrund des Hauptmenüs.
    Hintergrund,
    /// Ein eigenes Bild für den Bildschirmschoner.
    Schonerbild,
    Artikel,
    Praesentation,
    /// Der frühere Text eines Artikels („Artikel leeren“). Zurückgeholt
    /// wird er in seinen Artikel, nicht als eigene Datei.
    Text,
    /// Mehrere Bilder des Medienordners in einem Eintrag (0.4.3). Jedes
    /// kommt beim Zurückholen an seinen alten Platz.
    Bilder,
    /// Etwas, das erst eine neuere App-Version kennt.
    #[serde(other)]
    Unbekannt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Zettel {
    formatversion: u32,
    id: Kennung,
    art: Art,
    /// Name, wie ihn die Liste zeigt.
    name: String,
    /// Pfad ab dem Grundordner, an dem das Gelöschte lag, mit `/` getrennt.
    herkunft: String,
    geloescht: Timestamp,
    /// Bei Artikeln und früheren Texten: die Kennung des Artikels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    artikel: Option<String>,
    #[serde(flatten)]
    weitere: toml::Table,
}

/// Ein Eintrag, wie ihn die Oberfläche zeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Eintrag {
    pub id: String,
    pub art: Art,
    pub name: String,
    pub herkunft: String,
    pub geloescht: Option<Timestamp>,
    /// Bei Artikeln und früheren Texten: die Kennung des Artikels.
    pub artikel: Option<String>,
    /// Name des Arbeitsbereichs, aus dem der Eintrag stammt. Fehlt bei
    /// gelöschten Arbeitsbereichen und Dateien des Datenordners.
    pub bereich: Option<String>,
    /// Gesetzt, wenn der Eintrag beschädigt ist.
    pub problem: Option<String>,
}

/// Der Papierkorb eines Grundordners (Datenordner oder Arbeitsbereich).
#[derive(Debug, Clone)]
pub struct Papierkorb {
    basis: PathBuf,
}

/// Ein Pfad ohne Sprünge nach oben oder an einen ganz anderen Ort.
fn ist_harmlos(rel: &str) -> bool {
    !rel.is_empty() && Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)))
}

impl Papierkorb {
    pub fn neu(basis: impl Into<PathBuf>) -> Self {
        Self { basis: basis.into() }
    }

    fn ordner(&self) -> PathBuf {
        self.basis.join(ORDNER)
    }

    /// Verschiebt eine Datei oder einen Ordner aus dem Grundordner in den
    /// Papierkorb. Liefert die Kennung des Eintrags.
    pub fn wirf_weg(&self, pfad: &Path, art: Art, name: &str) -> Ergebnis<String> {
        self.wirf_weg_mit(pfad, art, name, None)
    }

    /// Wie [`Self::wirf_weg`], für einen Artikel mit seiner Kennung. So
    /// wissen Verweise und Stammbäume, dass er im Papierkorb liegt.
    pub fn wirf_artikel_weg(&self, pfad: &Path, name: &str, kennung: &str) -> Ergebnis<String> {
        self.wirf_weg_mit(pfad, Art::Artikel, name, Some(kennung))
    }

    fn wirf_weg_mit(&self, pfad: &Path, art: Art, name: &str, artikel: Option<&str>) -> Ergebnis<String> {
        let rel = pfad.strip_prefix(&self.basis).map_err(|_| Fehler::NichtLoeschbar)?;
        let herkunft = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
        let innen = herkunft == ORDNER || herkunft.starts_with(&format!("{ORDNER}/"));
        if !ist_harmlos(&herkunft) || innen || !pfad.exists() {
            return Err(Fehler::NichtLoeschbar);
        }
        let id = Kennung::neu();
        let fach = self.ordner().join(id.als_str());
        let inhalt = fach.join(INHALT);
        crate::platte::create_dir_all(&inhalt).map_err(Fehler::datei(&inhalt))?;
        let zettel =
            Zettel { formatversion: FORMATVERSION, id: id.clone(), art, name: name.to_string(), herkunft, geloescht: jetzt(), artikel: artikel.map(str::to_string), weitere: toml::Table::new() };
        let text = toml::to_string(&zettel).expect("Ein Zettel ist immer schreibbar");
        let ziel = inhalt.join(pfad.file_name().unwrap_or_default());
        ablage::schreibe_atomar(&fach.join(EINTRAG_DATEI), text.as_bytes())
            .and_then(|()| crate::ablage::benenne_um(pfad, &ziel).map_err(Fehler::datei(pfad)))
            .inspect_err(|_| {
                // Ließ sich nichts verschieben, bleibt auch kein leeres Fach zurück.
                let _ = crate::platte::remove_dir_all(&fach);
            })?;
        Ok(id.to_string())
    }

    /// Verschiebt mehrere Bilder aus dem Medienordner in einen gemeinsamen
    /// Eintrag. Klappt eines nicht, liegen alle wieder am alten Platz.
    pub fn wirf_bilder_weg(&self, medien: &Path, bilder: &[String], name: &str) -> Ergebnis<String> {
        let herkunft = medien.strip_prefix(&self.basis).map_err(|_| Fehler::NichtLoeschbar)?.to_string_lossy().replace('\\', "/");
        if !ist_harmlos(&herkunft) || bilder.is_empty() || !bilder.iter().all(|b| ist_harmlos(b)) {
            return Err(Fehler::NichtLoeschbar);
        }
        let id = Kennung::neu();
        let fach = self.ordner().join(id.als_str());
        let inhalt = fach.join(INHALT).join("bilder");
        crate::platte::create_dir_all(&inhalt).map_err(Fehler::datei(&inhalt))?;
        let zettel = Zettel { formatversion: FORMATVERSION, id: id.clone(), art: Art::Bilder, name: name.to_string(), herkunft, geloescht: jetzt(), artikel: None, weitere: toml::Table::new() };
        let text = toml::to_string(&zettel).expect("Ein Zettel ist immer schreibbar");
        ablage::schreibe_atomar(&fach.join(EINTRAG_DATEI), text.as_bytes())?;
        let mut verschoben: Vec<(PathBuf, PathBuf)> = Vec::new();
        for bild in bilder {
            let (von, nach) = (medien.join(bild), inhalt.join(bild));
            let eltern = nach.parent().unwrap_or(&inhalt);
            let ergebnis = crate::platte::create_dir_all(eltern).and_then(|()| ablage::benenne_um(&von, &nach));
            if let Err(quelle) = ergebnis {
                // Nur wenn alles zurück ist, darf das Fach verschwinden.
                let mut alle_zurueck = true;
                for (von, nach) in &verschoben {
                    alle_zurueck &= ablage::benenne_um(nach, von).is_ok();
                }
                if alle_zurueck {
                    let _ = crate::platte::remove_dir_all(&fach);
                }
                return Err(Fehler::Datei { pfad: von, quelle });
            }
            verschoben.push((von, nach));
        }
        Ok(id.to_string())
    }

    /// Legt die Bilder eines Bündels an ihre alten Plätze. Ist einer
    /// inzwischen belegt, bekommt das Bild dort einen freien Namen.
    fn hole_bilder_zurueck(&self, id: &str, quelle: &Path, herkunft: &str) -> Ergebnis<PathBuf> {
        let medien = self.basis.join(herkunft);
        for d in crate::archiv::sammle(quelle, &|_| false)? {
            let wunsch = medien.join(&d.rel);
            let eltern = wunsch.parent().unwrap_or(&medien).to_path_buf();
            crate::platte::create_dir_all(&eltern).map_err(Fehler::datei(&eltern))?;
            let teil = |t: Option<&std::ffi::OsStr>| t.unwrap_or_default().to_string_lossy().into_owned();
            let ziel = if wunsch.exists() { freier_pfad(&eltern, &teil(wunsch.file_stem()), &teil(wunsch.extension())) } else { wunsch };
            ablage::benenne_um(&d.pfad, &ziel).map_err(Fehler::datei(&d.pfad))?;
        }
        let _ = crate::platte::remove_dir_all(self.ordner().join(id));
        Ok(medien)
    }

    /// Legt einen Text als neuen Eintrag ab, ohne dass dafür eine Datei
    /// wandert: den früheren Text eines Artikels. Liefert die Kennung.
    pub fn lege_text_ab(&self, name: &str, dateiname: &str, inhalt: &str, kennung: &str) -> Ergebnis<String> {
        let id = Kennung::neu();
        let fach = self.ordner().join(id.als_str());
        let ordner = fach.join(INHALT);
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let zettel = Zettel {
            formatversion: FORMATVERSION,
            id: id.clone(),
            art: Art::Text,
            name: name.to_string(),
            herkunft: format!("texte/{dateiname}"),
            geloescht: jetzt(),
            artikel: Some(kennung.to_string()),
            weitere: toml::Table::new(),
        };
        let text = toml::to_string(&zettel).expect("Ein Zettel ist immer schreibbar");
        ablage::schreibe_atomar(&ordner.join(dateiname), inhalt.as_bytes())
            .and_then(|()| ablage::schreibe_atomar(&fach.join(EINTRAG_DATEI), text.as_bytes()))
            .inspect_err(|_| {
                let _ = crate::platte::remove_dir_all(&fach);
            })?;
        Ok(id.to_string())
    }

    /// Was zu einem Eintrag bekannt ist: seine Art und, bei Artikeln und
    /// früheren Texten, die Kennung des Artikels.
    pub fn art_von(&self, id: &str) -> Ergebnis<(Art, Option<String>)> {
        let z = self.lies_zettel(id)?;
        Ok((z.art, z.artikel))
    }

    /// Der Inhalt eines Eintrags, der eine einzelne Datei ist, als Text.
    pub fn text_von(&self, id: &str) -> Ergebnis<String> {
        let pfad = self.inhalt_von(id).filter(|p| p.is_file()).ok_or(Fehler::PapierkorbFehlt)?;
        ablage::lies_text(&pfad)
    }

    /// Die Artikel im Papierkorb: Kennung des Eintrags, Kennung des Artikels,
    /// Name und Datei. Ältere Einträge ohne vermerkte Kennung haben hier keine.
    pub fn artikel(&self) -> Vec<(String, Option<String>, String, PathBuf)> {
        let Ok(liste) = fs::read_dir(self.ordner()) else { return Vec::new() };
        liste
            .flatten()
            .filter_map(|e| {
                let id = e.file_name().to_string_lossy().into_owned();
                let z = self.lies_zettel(&id).ok()?;
                if z.art != Art::Artikel {
                    return None;
                }
                let datei = self.inhalt_von(&id).filter(|p| p.is_file())?;
                Some((id, z.artikel, z.name, datei))
            })
            .collect()
    }

    fn lies_zettel(&self, id: &str) -> Ergebnis<Zettel> {
        if !ist_harmlos(id) || id.contains(['/', '\\']) {
            return Err(Fehler::PapierkorbFehlt);
        }
        let datei = self.ordner().join(id).join(EINTRAG_DATEI);
        if !datei.is_file() {
            return Err(Fehler::PapierkorbFehlt);
        }
        toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei, grund: e.to_string() })
    }

    /// Wo das Gelöschte im Papierkorb liegt.
    pub fn inhalt_von(&self, id: &str) -> Option<PathBuf> {
        fs::read_dir(self.ordner().join(id).join(INHALT)).ok()?.flatten().map(|e| e.path()).next()
    }

    /// Alle Einträge, der zuletzt gelöschte zuerst.
    pub fn eintraege(&self) -> Vec<Eintrag> {
        let mut liste: Vec<Eintrag> = fs::read_dir(self.ordner())
            .map(|e| e.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<String>>())
            .unwrap_or_default()
            .into_iter()
            .map(|id: String| match self.lies_zettel(&id) {
                Ok(z) => Eintrag { id, art: z.art, name: z.name, herkunft: z.herkunft, geloescht: Some(z.geloescht), artikel: z.artikel, bereich: None, problem: None },
                Err(fehler) => Eintrag {
                    name: self.inhalt_von(&id).and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_else(|| id.clone()),
                    id,
                    art: Art::Unbekannt,
                    herkunft: String::new(),
                    geloescht: None,
                    artikel: None,
                    bereich: None,
                    problem: Some(fehler.to_string()),
                },
            })
            .collect();
        liste.sort_by(|a, b| b.geloescht.cmp(&a.geloescht).then_with(|| vergleichsform(&a.name).cmp(&vergleichsform(&b.name))));
        liste
    }

    pub fn enthaelt(&self, id: &str) -> bool {
        ist_harmlos(id) && !id.contains(['/', '\\']) && self.ordner().join(id).is_dir()
    }

    /// Legt das Gelöschte an seinen alten Platz zurück. Ist der inzwischen
    /// belegt, bekommt es dort einen freien Namen. Liefert, wo es nun liegt.
    pub fn stelle_wieder_her(&self, id: &str) -> Ergebnis<PathBuf> {
        let zettel = self.lies_zettel(id)?;
        let quelle = self.inhalt_von(id).ok_or(Fehler::PapierkorbFehlt)?;
        if !ist_harmlos(&zettel.herkunft) {
            return Err(Fehler::PapierkorbFehlt);
        }
        if zettel.art == Art::Bilder {
            return self.hole_bilder_zurueck(id, &quelle, &zettel.herkunft);
        }
        let wunsch = self.basis.join(&zettel.herkunft);
        let eltern = wunsch.parent().unwrap_or(&self.basis).to_path_buf();
        crate::platte::create_dir_all(&eltern).map_err(Fehler::datei(&eltern))?;
        let ist_datei = quelle.is_file();
        let stamm = if ist_datei { wunsch.file_stem() } else { wunsch.file_name() }.unwrap_or_default().to_string_lossy().into_owned();
        let endung = if ist_datei { wunsch.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default() } else { String::new() };
        let ziel = freier_pfad(&eltern, &stamm, &endung);
        crate::ablage::benenne_um(&quelle, &ziel).map_err(Fehler::datei(&quelle))?;
        let _ = crate::platte::remove_dir_all(self.ordner().join(id));
        Ok(ziel)
    }

    /// Löscht einen Eintrag endgültig. Das lässt sich nicht zurücknehmen.
    pub fn loesche_endgueltig(&self, id: &str) -> Ergebnis<()> {
        if !self.enthaelt(id) {
            return Err(Fehler::PapierkorbFehlt);
        }
        let fach = self.ordner().join(id);
        crate::platte::remove_dir_all(&fach).map_err(Fehler::datei(&fach))
    }
}

impl Arbeitsbereich {
    pub fn papierkorb(&self) -> Papierkorb {
        Papierkorb::neu(&self.ordner)
    }
}

impl Datenordner {
    fn eigener_papierkorb(&self) -> Papierkorb {
        Papierkorb::neu(&self.wurzel)
    }

    pub fn bereiche(&self) -> Ergebnis<Vec<Arbeitsbereich>> {
        Ok(self.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()).collect())
    }

    /// Alles, was in den Papierkörben liegt: im Datenordner und in jedem
    /// Arbeitsbereich. Das zuletzt Gelöschte steht oben.
    pub fn papierkorb(&self) -> Ergebnis<Vec<Eintrag>> {
        let mut liste = self.eigener_papierkorb().eintraege();
        for bereich in self.bereiche()? {
            liste.extend(bereich.papierkorb().eintraege().into_iter().map(|e| Eintrag { bereich: Some(bereich.angaben.name.clone()), ..e }));
        }
        liste.sort_by(|a, b| b.geloescht.cmp(&a.geloescht));
        Ok(liste)
    }

    /// Der Papierkorb, in dem ein Eintrag liegt.
    fn korb_mit(&self, id: &str) -> Ergebnis<Papierkorb> {
        let eigener = self.eigener_papierkorb();
        if eigener.enthaelt(id) {
            return Ok(eigener);
        }
        self.bereiche()?.into_iter().map(|b| b.papierkorb()).find(|k| k.enthaelt(id)).ok_or(Fehler::PapierkorbFehlt)
    }

    /// Der Arbeitsbereich, in dessen Papierkorb ein Eintrag liegt.
    pub fn bereich_mit_eintrag(&self, id: &str) -> Option<Arbeitsbereich> {
        self.bereiche().ok()?.into_iter().find(|b| b.papierkorb().enthaelt(id))
    }

    /// Verschiebt einen Arbeitsbereich in den Papierkorb des Datenordners.
    pub fn loesche_arbeitsbereich(&self, id: &str) -> Ergebnis<String> {
        let bereich = self.arbeitsbereich(id)?;
        self.eigener_papierkorb().wirf_weg(&bereich.ordner, Art::Arbeitsbereich, &bereich.angaben.name)
    }

    /// Verschiebt einen Hintergrund des Hauptmenüs in den Papierkorb des
    /// Datenordners. Andere Dateien lassen sich hierüber nicht löschen. Seine
    /// Effektdatei bleibt liegen, damit er sie beim Zurückholen wieder hat.
    pub fn loesche_menue_hintergrund(&self, pfad: &Path) -> Ergebnis<String> {
        let bekannt = pfad.parent() == Some(self.menue_ordner().as_path()) && crate::hauptmenue::medienart(pfad).is_some();
        if !bekannt || !pfad.is_file() {
            return Err(Fehler::NichtLoeschbar);
        }
        self.wirf_weg(pfad, Art::Hintergrund)
    }

    /// Wirft eine Datei des Datenordners weg, die zu keinem Bereich gehört.
    pub(crate) fn wirf_weg(&self, pfad: &Path, art: Art) -> Ergebnis<String> {
        let name = pfad.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.eigener_papierkorb().wirf_weg(pfad, art, &name)
    }

    /// Holt einen Eintrag aus dem Papierkorb zurück. Ein Arbeitsbereich,
    /// dessen Name inzwischen vergeben ist, bekommt eine Nummer angehängt.
    pub fn stelle_wieder_her(&self, id: &str) -> Ergebnis<PathBuf> {
        let korb = self.korb_mit(id)?;
        let art = korb.lies_zettel(id)?.art;
        let ziel = korb.stelle_wieder_her(id)?;
        if art == Art::Arbeitsbereich {
            if let Ok(mut bereich) = Arbeitsbereich::lies(&ziel) {
                let andere: Vec<String> =
                    self.bereiche()?.iter().filter(|b| b.ordner != ziel).map(|b| vergleichsform(&b.angaben.name)).collect();
                let stamm = bereich.angaben.name.clone();
                let mut nummer = 2;
                while andere.contains(&vergleichsform(&bereich.angaben.name)) {
                    bereich.angaben.name = format!("{stamm} ({nummer})");
                    nummer += 1;
                }
                if bereich.angaben.name != stamm {
                    bereich.speichere()?;
                }
            }
        }
        Ok(ziel)
    }

    /// Löscht einen Eintrag endgültig.
    pub fn loesche_endgueltig(&self, id: &str) -> Ergebnis<()> {
        self.korb_mit(id)?.loesche_endgueltig(id)
    }

    /// Leert alle Papierkörbe. Liefert, wie viele Einträge es waren.
    pub fn leere_papierkorb(&self) -> Ergebnis<usize> {
        let eintraege = self.papierkorb()?;
        for eintrag in &eintraege {
            self.loesche_endgueltig(&eintrag.id)?;
        }
        Ok(eintraege.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art as Bereichsart;

    #[test]
    fn arbeitsbereich_loeschen_und_zurueckholen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("World of Empire", Bereichsart::Welt).unwrap();
        fs::write(welt.artikel_ordner().join("Kaiser.md"), "Text").unwrap();
        let id = welt.angaben.id.to_string();
        assert!(daten.papierkorb().unwrap().is_empty());

        let eintrag = daten.loesche_arbeitsbereich(&id).unwrap();
        assert!(daten.arbeitsbereiche().unwrap().is_empty(), "der Bereich ist aus der Liste verschwunden");
        assert!(!welt.ordner.exists());
        let liste = daten.papierkorb().unwrap();
        assert_eq!(liste.len(), 1);
        assert_eq!((liste[0].art, liste[0].name.as_str(), liste[0].herkunft.as_str()), (Art::Arbeitsbereich, "World of Empire", "World of Empire"));
        assert!(matches!(daten.loesche_arbeitsbereich(&id), Err(Fehler::BereichFehlt)));

        // Inzwischen gibt es einen neuen Bereich mit demselben Namen.
        let neu = daten.lege_arbeitsbereich_an("World of Empire", Bereichsart::Welt).unwrap();
        let zurueck = daten.stelle_wieder_her(&eintrag).unwrap();
        assert_eq!(zurueck.file_name().unwrap(), "World of Empire (2)");
        assert_eq!(fs::read_to_string(zurueck.join("artikel").join("Kaiser.md")).unwrap(), "Text");
        let wieder = daten.arbeitsbereich(&id).unwrap();
        assert_eq!(wieder.angaben.name, "World of Empire (2)", "zwei Bereiche heißen nie gleich");
        assert_eq!(daten.arbeitsbereich(&neu.angaben.id.to_string()).unwrap().angaben.name, "World of Empire");
        assert!(daten.papierkorb().unwrap().is_empty());
        assert!(matches!(daten.stelle_wieder_her(&eintrag), Err(Fehler::PapierkorbFehlt)));
    }

    #[test]
    fn hintergrund_loeschen_geht_in_den_papierkorb_des_datenordners() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Bereichsart::Welt).unwrap();
        let quelle = tmp.path().join("Burg.png");
        fs::write(&quelle, b"bild").unwrap();
        let bild = daten.uebernimm_menue_hintergrund(&quelle, "").unwrap();
        let fremd = welt.artikel_ordner().join("Kaiser.md");
        fs::write(&fremd, "x").unwrap();
        assert!(matches!(daten.loesche_menue_hintergrund(&fremd), Err(Fehler::NichtLoeschbar)));
        assert!(matches!(daten.loesche_menue_hintergrund(&tmp.path().join("gibt es nicht.png")), Err(Fehler::NichtLoeschbar)));
        assert!(matches!(daten.loesche_menue_hintergrund(&daten.menue_ordner().join("hintergruende.toml")), Err(Fehler::NichtLoeschbar)));

        let id = daten.loesche_menue_hintergrund(&bild).unwrap();
        assert!(!bild.exists());
        assert!(daten.alle_menue_hintergruende().is_empty());
        let liste = daten.papierkorb().unwrap();
        assert_eq!((liste[0].art, liste[0].bereich.as_deref(), liste[0].herkunft.as_str()), (Art::Hintergrund, None, "hauptmenue/Burg.png"));
        assert!(daten.wurzel.join(ORDNER).join(&id).is_dir());

        // Der Platz ist inzwischen wieder belegt.
        fs::write(&bild, b"neues bild").unwrap();
        let zurueck = daten.stelle_wieder_her(&id).unwrap();
        assert_eq!(zurueck.file_name().unwrap(), "Burg (2).png");
        assert_eq!(fs::read(&zurueck).unwrap(), b"bild");
        assert_eq!(fs::read(&bild).unwrap(), b"neues bild");
    }

    #[test]
    fn endgueltig_loeschen_leeren_und_schutz() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let a = daten.lege_arbeitsbereich_an("A", Bereichsart::Welt).unwrap();
        let b = daten.lege_arbeitsbereich_an("B", Bereichsart::Welt).unwrap();
        fs::write(tmp.path().join("x.png"), b"x").unwrap();
        let bild = daten.uebernimm_menue_hintergrund(&tmp.path().join("x.png"), "").unwrap();
        daten.loesche_menue_hintergrund(&bild).unwrap();
        let weg = daten.loesche_arbeitsbereich(&a.angaben.id.to_string()).unwrap();
        assert_eq!(daten.papierkorb().unwrap().len(), 2);

        for boese in ["..", "../B", "", "a/b", "gibtesnicht"] {
            assert!(matches!(daten.loesche_endgueltig(boese), Err(Fehler::PapierkorbFehlt)), "{boese}");
            assert!(matches!(daten.stelle_wieder_her(boese), Err(Fehler::PapierkorbFehlt)), "{boese}");
        }
        assert!(b.ordner.is_dir());

        // Ein Zettel, der nach draußen zeigt, holt nichts zurück.
        let zettel = tmp.path().join(ORDNER).join(&weg).join(EINTRAG_DATEI);
        let text = fs::read_to_string(&zettel).unwrap().replace("herkunft = \"A\"", "herkunft = \"../draussen\"");
        fs::write(&zettel, text).unwrap();
        assert!(matches!(daten.stelle_wieder_her(&weg), Err(Fehler::PapierkorbFehlt)));
        assert!(!tmp.path().parent().unwrap().join("draussen").exists());

        // Ein kaputter Zettel wird gemeldet und lässt sich trotzdem entfernen.
        fs::write(&zettel, "kein toml [").unwrap();
        let liste = daten.papierkorb().unwrap();
        let kaputt = liste.iter().find(|e| e.id == weg).unwrap();
        assert!(kaputt.problem.is_some());
        assert_eq!(kaputt.name, "A");

        assert_eq!(daten.leere_papierkorb().unwrap(), 2);
        assert!(daten.papierkorb().unwrap().is_empty());
        assert!(matches!(Papierkorb::neu(tmp.path()).wirf_weg(&tmp.path().join(ORDNER), Art::Unbekannt, "x"), Err(Fehler::NichtLoeschbar)));
    }
}
