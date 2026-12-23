//! Ein neuer Kontoschlüssel im Datenordner eines Spielers (0.4.9).
//!
//! Setzt die Spielleitung ein Konto zurück, bekommt es einen neuen
//! Kontoschlüssel. Was schon im Datenordner liegt, ist dann noch mit dem
//! alten verschlossen: Notizen, Favoriten, der Stand der Cloud. Hier wird
//! daraus wieder ein Ordner mit einem Schlüssel, ohne dass etwas verloren geht:
//!
//! - Vor dem Wechsel kommt die alte Kontodatei nach `alte-daten/`. Ihr Fach
//!   öffnet das alte Passwort, und darin steht der alte Schlüssel.
//! - Kennt die App den alten Schlüssel, bekommt jede Datei den neuen, die
//!   eigenen zuerst.
//! - Sonst wandert die Datei nach `alte-daten/`. Sie wird nie überschrieben
//!   und nie durch eine leere ersetzt. Fällt dem Spieler sein altes Passwort
//!   später ein, kommt alles von dort zurück und wird zusammengeführt.
//! - Reißt der Vorgang mittendrin ab, geht er bei der nächsten Anmeldung
//!   weiter. Dafür liegen die alten Schlüssel in `cloud/alte-schluessel.json`,
//!   wie alles dort verschlossen mit dem Schlüssel, der jetzt gilt.
//!
//! ```text
//! alte-daten/<Schlüsselkennung>/spielerkonto.toml   die alte Kontodatei
//! alte-daten/<Schlüsselkennung>/<Pfad wie vorher>   verschlossen wie vorher
//! alte-daten/cloud/<Fassung>.json                   ein Fach aus der Cloud, das niemand öffnen konnte
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::archiv;
use crate::cloud::{self, Cloudschluessel, Privatfach, Privatteil, Wer};
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::konten::{self, SPIELERKONTO};
use crate::krypto::{self, Schluessel, SchluesselId};
use crate::leseecke::{self, LeseEcke};
use crate::schutz::{aus_hex, hex};
use crate::spielerpaket::{self, schluessel_id};

pub const ORDNER: &str = "alte-daten";
const CLOUD: &str = "cloud";
const MERKER: &str = "cloud/alte-schluessel.json";

/// Was der letzte Stand der Spielleitung mitbrachte.
const STAENDE: [&str; 3] = [spielerpaket::STAND, spielerpaket::NEU_FUER_DICH, crate::spielerarchiv::STAND];

/// Die alten Schlüssel, solange noch etwas mit ihnen verschlossen sein kann.
#[derive(Default, Serialize, Deserialize)]
struct Merker {
    /// Wahr, solange das Umschlüsseln läuft oder abgebrochen ist.
    #[serde(default)]
    offen: bool,
    /// Kennung des Schlüssels → Schlüssel, beides hex.
    #[serde(default)]
    schluessel: BTreeMap<String, String>,
}

impl Drop for Merker {
    fn drop(&mut self) {
        for s in self.schluessel.values_mut() {
            zeroize::Zeroize::zeroize(s);
        }
    }
}

/// Ein Fach aus der Cloud, das sich nicht öffnen ließ, wie es dort lag.
#[derive(Serialize, Deserialize)]
struct Fachkopie {
    konto: Kennung,
    daten: String,
}

/// Was beim Wechsel des Schlüssels geschah.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Schluesselwechsel {
    /// So viele Dateien haben jetzt den neuen Schlüssel.
    pub umgeschluesselt: usize,
    /// So viele liegen jetzt in `alte-daten/`.
    pub beiseite: usize,
    /// So viele kamen von dort zurück.
    pub zurueck: usize,
}

/// Eigenes, das noch mit einem alten Schlüssel verschlossen beiseiteliegt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AlteDaten {
    pub dateien: usize,
    /// Ob das alte Passwort sie noch öffnen kann.
    pub oeffenbar: bool,
}

type Bund = BTreeMap<SchluesselId, Schluessel>;

fn kennung_aus(ordner: &str) -> Option<SchluesselId> {
    let vorn = ordner.split('-').next()?;
    aus_hex(vorn)?.try_into().ok()
}

fn ist_kontodatei(rel: &str) -> bool {
    !rel.contains('/') && rel.starts_with("spielerkonto") && rel.ends_with(".toml")
}

fn ist_leseecke(rel: &str) -> bool {
    rel.split('/').nth(1) == Some(leseecke::ORDNER)
}

/// Entfernt leere Ordner unterhalb von `ordner` und ihn selbst.
fn entferne_leere(ordner: &Path) {
    if let Ok(eintraege) = fs::read_dir(ordner) {
        for e in eintraege.flatten().filter(|e| e.path().is_dir()) {
            entferne_leere(&e.path());
        }
    }
    let _ = crate::platte::remove_dir(ordner);
}

impl Datenordner {
    fn alte(&self) -> PathBuf {
        self.wurzel.join(ORDNER)
    }

    /// Die Ordner mit beiseitegelegten Dateien und der Schlüssel dazu.
    fn alte_ordner(&self) -> Vec<(SchluesselId, PathBuf)> {
        let mut liste: Vec<(SchluesselId, PathBuf)> = fs::read_dir(self.alte())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| Some((kennung_aus(&e.file_name().to_string_lossy())?, e.path())))
            .filter(|(_, p)| p.is_dir())
            .collect();
        liste.sort_by(|a, b| a.1.cmp(&b.1));
        liste
    }

    fn alte_kontodateien(&self) -> Vec<String> {
        self.alte_ordner()
            .iter()
            .flat_map(|(_, p)| archiv::sammle(p, &|rel| rel.contains('/')).unwrap_or_default())
            .filter(|d| ist_kontodatei(&d.rel))
            .filter_map(|d| ablage::lies_text(&d.pfad).ok())
            .collect()
    }

    /// Ersetzt die eigene Kontodatei. Gehört die neue zu einem anderen
    /// Schlüssel, liegt die alte danach in `alte-daten/`.
    pub fn uebernimm_spielerakte(&self, neue: &str) -> Ergebnis<()> {
        if let (Some(neu), Some((k, g)), Ok(alt)) = (konten::akte_angaben(neue), self.eigenes_spielerkonto(), self.spielerakte())
            && neu != (k.clone(), g)
        {
            let ordner = self.alte().join(hex(&schluessel_id(&k, g)));
            // Mit jedem Passwort, das einmal galt, soll der Schlüssel zu finden sein.
            for nr in 1.. {
                let ziel = ordner.join(if nr == 1 { SPIELERKONTO.to_string() } else { format!("spielerkonto-{nr}.toml") });
                match fs::read_to_string(&ziel) {
                    Ok(t) if t == alt => break,
                    Ok(_) => continue,
                    Err(_) => {
                        ablage::schreibe_offen(&ziel, alt.as_bytes())?;
                        break;
                    }
                }
            }
        }
        self.lege_spielerkonto_ab(neue)
    }

    /// Ob dieses alte Passwort etwas öffnet, das zu diesem Konto gehört:
    /// die jetzige Kontodatei oder eine in `alte-daten/`.
    pub fn pruefe_altes_passwort(&self, passwort: &str) -> Ergebnis<()> {
        let eigene = self.eigenes_spielerkonto().map(|(k, _)| k);
        let offen = self
            .spielerakte()
            .into_iter()
            .chain(self.alte_kontodateien())
            .any(|t| konten::schluessel_aus_akte(&t, passwort).is_some_and(|(k, _, _)| Some(&k) == eigene.as_ref()));
        if offen { Ok(()) } else { Err(Fehler::FalschesPasswort) }
    }

    fn lies_merker(&self, datei: &Path) -> Option<Merker> {
        // Nur verschlossen geschrieben, darum auch nur so gelesen.
        if !krypto::datei_ist_verschluesselt(datei) {
            return None;
        }
        serde_json::from_str(&ablage::lies_text(datei).ok()?).ok()
    }

    /// Alle alten Schlüssel dieses Kontos, die sich finden lassen. Sie
    /// liegen danach im Schlüsselbund.
    fn alte_schluessel(&self, konto: &Kennung, jetzige: SchluesselId, passwort: Option<&str>, bekannte: &[(SchluesselId, Schluessel)]) -> Bund {
        let mut bund: Bund = bekannte.iter().cloned().collect();
        if let Some(p) = passwort {
            for text in self.alte_kontodateien() {
                if let Some((k, g, s)) = konten::schluessel_aus_akte(&text, p)
                    && &k == konto
                {
                    bund.insert(schluessel_id(&k, g), s);
                }
            }
        }
        bund.remove(&jetzige);
        // Wer zweimal zurückgesetzt wurde: Der eine Merker öffnet den nächsten.
        loop {
            for (id, s) in &bund {
                krypto::merke_schluessel(*id, s.clone());
            }
            let vorher = bund.len();
            let orte = std::iter::once(self.wurzel.join(MERKER)).chain(self.alte_ordner().into_iter().map(|(_, p)| p.join(MERKER)));
            for m in orte.filter_map(|o| self.lies_merker(&o)) {
                for (id, s) in &m.schluessel {
                    if let (Some(id), Some(s)) = (kennung_aus(id), aus_hex(s).and_then(|b| Schluessel::aus(&b)))
                        && id != jetzige
                    {
                        bund.entry(id).or_insert(s);
                    }
                }
            }
            if bund.len() == vorher {
                return bund;
            }
        }
    }

    /// Legt eine Datei nach `alte-daten/`. Dort liegt sie wie vorher.
    fn lege_altes_beiseite(&self, id: SchluesselId, rel: &str, pfad: &Path) -> Ergebnis<()> {
        let name = hex(&id);
        let ziel = (1..)
            .map(|nr| self.alte().join(if nr == 1 { name.clone() } else { format!("{name}-{nr}") }).join(rel))
            .find(|z| !z.exists())
            .expect("irgendwo ist Platz");
        if let Some(o) = ziel.parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        ablage::benenne_um(pfad, &ziel).map_err(Fehler::datei(pfad))
    }

    /// Ein kurzer Blick: Ist hier etwas mit einem anderen Schlüssel verschlossen?
    fn hat_fremdes(&self, jetzige: SchluesselId) -> bool {
        let fremd = |p: &Path| krypto::dateischluessel(p).is_some_and(|i| i != jetzige);
        let in_ordner = |o: &Path| fs::read_dir(o).into_iter().flatten().flatten().any(|e| fremd(&e.path()));
        if in_ordner(&self.wurzel) || in_ordner(&self.wurzel.join(cloud::ORDNER)) {
            return true;
        }
        fs::read_dir(&self.wurzel)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() && !p.ends_with(ORDNER))
            .any(|p| fremd(&p.join(crate::datenordner::ARBEITSBEREICH_DATEI)) || in_ordner(&p.join(leseecke::ORDNER)))
    }

    /// Bringt alles im Ordner auf den Schlüssel, der jetzt gilt. Der Ordner
    /// muss schon mit ihm aufgeschlossen sein. `altes` ist das Passwort von
    /// vor dem Wechsel, `bekannte` sind Schlüssel, die die App noch hat.
    pub fn gleiche_schluessel_an(&self, altes: Option<&str>, bekannte: &[(SchluesselId, Schluessel)]) -> Ergebnis<Schluesselwechsel> {
        let Some((konto, generation)) = self.eigenes_spielerkonto() else {
            return Ok(Schluesselwechsel::default());
        };
        let jetzige = schluessel_id(&konto, generation);
        let merkdatei = self.wurzel.join(MERKER);
        if krypto::schreibschluessel(&merkdatei).map(|(i, _)| i) != Some(jetzige) {
            return Err(Fehler::Gesperrt);
        }
        let offen = self.lies_merker(&merkdatei).is_some_and(|m| m.offen);
        let altes = altes.filter(|p| !p.trim().is_empty());
        // Mit einem alten Schlüssel lohnt ein ganzer Durchgang immer.
        let fremdes = offen || altes.is_some() || !bekannte.is_empty() || self.hat_fremdes(jetzige);
        if !fremdes && !self.alte().is_dir() {
            return Ok(Schluesselwechsel::default());
        }
        let bund = self.alte_schluessel(&konto, jetzige, altes, bekannte);
        let ergebnis = self.wechsle(&konto, jetzige, &bund, altes, fremdes);
        for id in bund.keys() {
            krypto::vergiss_schluessel(*id);
        }
        ergebnis
    }

    fn wechsle(&self, konto: &Kennung, jetzige: SchluesselId, bund: &Bund, altes: Option<&str>, fremdes: bool) -> Ergebnis<Schluesselwechsel> {
        let mut aus = Schluesselwechsel::default();
        let merkdatei = self.wurzel.join(MERKER);
        // Erst die Schlüssel sichern, dann umschlüsseln: So geht es nach
        // einem Abbruch ohne das alte Passwort weiter.
        let schreibe_merker = |offen: bool| -> Ergebnis<()> {
            let m = Merker { offen, schluessel: bund.iter().map(|(i, s)| (hex(i), hex(s.bytes()))).collect() };
            ablage::schreibe_atomar(&merkdatei, &serde_json::to_vec(&m).unwrap_or_default())
        };
        if let Some(id) = krypto::dateischluessel(&merkdatei)
            && id != jetzige
            && !bund.contains_key(&id)
        {
            self.lege_altes_beiseite(id, MERKER, &merkdatei)?;
            aus.beiseite += 1;
        }
        if fremdes || !bund.is_empty() {
            schreibe_merker(true)?;
        }
        if fremdes {
            let mut dateien = archiv::sammle(&self.wurzel, &|rel| {
                krypto::ist_ausgenommen(Path::new(rel)) || rel == ORDNER || rel == spielerpaket::GESPERRT || rel == MERKER
            })?;
            // Das Eigene zuerst: Alles andere kommt zur Not neu vom Server.
            dateien.sort_by_key(|d| !(ist_leseecke(&d.rel) || d.rel.starts_with("cloud/")));
            for d in dateien {
                let Some(id) = krypto::dateischluessel(&d.pfad).filter(|i| *i != jetzige) else {
                    continue;
                };
                // Lesen öffnet mit dem alten, Schreiben schließt mit dem neuen.
                match ablage::lies_bytes(&d.pfad) {
                    Ok(inhalt) => {
                        ablage::schreibe_atomar(&d.pfad, &inhalt)?;
                        aus.umgeschluesselt += 1;
                    }
                    // Medien der Welten bleiben: Sie gehören nicht dem
                    // Spieler, und der nächste Stand ersetzt sie am selben Platz.
                    Err(_) if d.rel.split('/').nth(1) == Some("medien") => {}
                    Err(_) => {
                        self.lege_altes_beiseite(id, &d.rel, &d.pfad)?;
                        aus.beiseite += 1;
                    }
                }
            }
        }
        for (id, ordner) in self.alte_ordner() {
            if id == jetzige || bund.contains_key(&id) {
                aus.zurueck += self.hole_zurueck(&ordner, id == jetzige)?;
            }
        }
        aus.zurueck += self.oeffne_fachkopien(konto, bund, altes)?;
        entferne_leere(&self.alte());
        if fremdes || !bund.is_empty() {
            schreibe_merker(false)?;
        }
        Ok(aus)
    }

    /// Holt aus einem Ordner in `alte-daten/`, was dort lag. Sein Schlüssel
    /// liegt im Bund. Was hier inzwischen Neues steht, bleibt.
    fn hole_zurueck(&self, ordner: &Path, selbes_konto: bool) -> Ergebnis<usize> {
        let dateien = archiv::sammle(ordner, &|_| false)?;
        // Kam seither ein Stand der Spielleitung an, gilt der: Eine alte Welt
        // enthielte womöglich, was der Spieler nicht mehr sehen soll.
        let neuer_stand = [spielerpaket::STAND, crate::spielerarchiv::STAND].iter().any(|n| self.wurzel.join(n).is_file());
        let ist_welt = |rel: &str| rel.split_once('/').is_some_and(|(w, _)| ordner.join(w).join(crate::datenordner::ARBEITSBEREICH_DATEI).is_file());
        // Wo jede alte Welt heute liegt.
        let hier: Vec<Arbeitsbereich> = self.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()).collect();
        let mut orte: BTreeMap<String, Option<PathBuf>> = BTreeMap::new();
        for d in dateien.iter().filter(|d| d.rel.contains('/')) {
            let welt = d.rel.split('/').next().unwrap_or_default().to_string();
            orte.entry(welt.clone()).or_insert_with(|| match Arbeitsbereich::lies(&ordner.join(&welt)) {
                Ok(b) => match hier.iter().find(|h| h.angaben.id == b.angaben.id) {
                    Some(h) => Some(h.ordner.clone()),
                    None => (!neuer_stand).then(|| self.wurzel.join(&welt)),
                },
                Err(_) => Some(self.wurzel.join(&welt)),
            });
        }
        let mut zurueck = 0;
        // `arbeitsbereich.toml` und die Stände zuletzt: An ihnen hängt, was
        // als Welt zählt und ob sie neu ist, auch nach einem Abbruch.
        let mut dateien = dateien;
        dateien.sort_by_key(|d| if d.rel.ends_with(crate::datenordner::ARBEITSBEREICH_DATEI) { 1 } else { 2 * usize::from(STAENDE.contains(&d.rel.as_str())) });
        for d in dateien {
            if ist_kontodatei(&d.rel) {
                continue;
            }
            let Ok(inhalt) = ablage::lies_bytes(&d.pfad) else { continue };
            let ziel = match d.rel.split_once('/') {
                None => self.wurzel.join(&d.rel),
                Some((welt, rest)) => match orte.get(welt).cloned().flatten() {
                    Some(ort) => ort.join(rest),
                    None => continue,
                },
            };
            let fertig = if d.rel == MERKER {
                // Seine Schlüssel stehen schon im neuen Merker.
                true
            } else if ist_leseecke(&d.rel) {
                self.vereine_leseecke(&ziel, &inhalt)?
            } else if ziel.is_file() {
                let vom_server = ist_welt(&d.rel) || STAENDE.contains(&d.rel.as_str());
                vom_server || d.rel.starts_with("cloud/") || ablage::lies_bytes(&ziel).is_ok_and(|b| b == inhalt)
            } else if d.rel == "cloud/basis.json" && !selbes_konto {
                // Ein alter gemeinsamer Stand ließe Neues als gelöscht erscheinen.
                true
            } else if ist_welt(&d.rel) && neuer_stand {
                true
            } else {
                ablage::schreibe_atomar(&ziel, &inhalt)?;
                zurueck += 1;
                true
            };
            if fertig {
                if ist_leseecke(&d.rel) {
                    zurueck += 1;
                }
                ablage::entferne(&d.pfad).map_err(Fehler::datei(&d.pfad))?;
            }
        }
        // Liegt nur noch die Kontodatei da, ist alles zurück.
        if archiv::sammle(ordner, &|_| false)?.iter().all(|d| ist_kontodatei(&d.rel)) {
            crate::platte::remove_dir_all(ordner).map_err(Fehler::datei(ordner))?;
        }
        Ok(zurueck)
    }

    /// Führt eine alte Lese-Ecke mit der heutigen zusammen. Nichts fällt weg;
    /// bei derselben Notiz gilt die neuere. Falsch, wenn eine der beiden
    /// unlesbar ist: Dann bleibt die alte liegen.
    fn vereine_leseecke(&self, ziel: &Path, alt: &[u8]) -> Ergebnis<bool> {
        let lies = |b: &[u8]| std::str::from_utf8(b).ok().and_then(|t| toml::from_str::<LeseEcke>(t).ok());
        let Some(alte) = lies(alt) else { return Ok(false) };
        let neue = if ziel.is_file() {
            match ablage::lies_bytes(ziel).ok().and_then(|b| lies(&b)) {
                Some(hier) => cloud::vereine_ecken(&hier, &alte),
                None => return Ok(false),
            }
        } else {
            alte
        };
        let text = toml::to_string(&neue).map_err(|e| Fehler::EinstellungUnlesbar { pfad: ziel.to_path_buf(), grund: e.to_string() })?;
        ablage::schreibe_atomar(ziel, text.as_bytes())?;
        Ok(true)
    }

    /// Hebt ein Fach aus der Cloud auf, bevor ein neues an seine Stelle
    /// tritt. Es ist verschlossen und bleibt es.
    pub fn hebe_cloudfach_auf(&self, konto: &Kennung, fassung: u64, daten: &str) -> Ergebnis<()> {
        let ordner = self.alte().join(CLOUD);
        for nr in 1.. {
            let ziel = ordner.join(if nr == 1 { format!("{fassung}.json") } else { format!("{fassung}-{nr}.json") });
            match self.lies_fachkopie(&ziel) {
                Some(k) if k.daten == daten => return Ok(()),
                _ if ziel.exists() => continue,
                _ => {
                    let kopie = Fachkopie { konto: konto.clone(), daten: daten.to_string() };
                    return ablage::schreibe_offen(&ziel, &serde_json::to_vec(&kopie).unwrap_or_default());
                }
            }
        }
        Ok(())
    }

    /// Ob „Nur für mich“ aus diesem Teil schon in einer Kopie liegen.
    pub fn hat_kopie_von(&self, bund: &Cloudschluessel, konto: &Kennung, teil: &Privatteil) -> bool {
        self.fachkopien(konto)
            .iter()
            .filter_map(|(_, k)| bund.entpacke(true, &k.daten)?.privatteil)
            .any(|t| t.notizen == teil.notizen && t.fach == teil.fach)
    }

    fn lies_fachkopie(&self, pfad: &Path) -> Option<Fachkopie> {
        serde_json::from_slice(&fs::read(pfad).ok()?).ok()
    }

    fn fachkopien(&self, konto: &Kennung) -> Vec<(PathBuf, Fachkopie)> {
        archiv::sammle(&self.alte().join(CLOUD), &|_| false)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|d| self.lies_fachkopie(&d.pfad).map(|k| (d.pfad, k)))
            .filter(|(_, k)| &k.konto == konto)
            .collect()
    }

    /// Die Fächer für „Nur für mich“ in den aufgehobenen Kopien, soweit sich
    /// die Kopie selbst öffnen lässt. Nach „Passwort vergessen“ bleibt der
    /// Kontoschlüssel gleich; dann führt nur dieses Fach zum alten Passwort.
    fn faecher_der_kopien(&self, konto: &Kennung, jetzige: SchluesselId) -> Vec<Privatfach> {
        let merker = self.lies_merker(&self.wurzel.join(MERKER));
        let alte = merker.iter().flat_map(|m| m.schluessel.values()).filter_map(|s| Schluessel::aus(&aus_hex(s)?));
        let bunde: Vec<Cloudschluessel> = krypto::bekannter_schluessel(&jetzige)
            .into_iter()
            .chain(alte)
            .map(|haupt| Cloudschluessel { wer: Wer::Spieler(konto.clone()), haupt: Some(haupt), privat: None })
            .collect();
        self.fachkopien(konto).iter().filter_map(|(_, k)| bunde.iter().find_map(|b| b.entpacke(true, &k.daten))?.fach).collect()
    }

    /// Versucht aufgehobene Fächer aus der Cloud mit den alten Schlüsseln und
    /// übernimmt Notizen und Favoriten daraus.
    fn oeffne_fachkopien(&self, konto: &Kennung, bund: &Bund, altes: Option<&str>) -> Ergebnis<usize> {
        let mut geoeffnet = 0;
        let wer = Wer::Spieler(konto.clone());
        let jetzige = self.eigenes_spielerkonto().and_then(|(k, g)| krypto::bekannter_schluessel(&schluessel_id(&k, g)));
        for (pfad, kopie) in self.fachkopien(konto) {
            for haupt in bund.values().cloned().chain(jetzige.clone()) {
                let mut mit = Cloudschluessel { wer: wer.clone(), haupt: Some(haupt), privat: self.privatschluessel().and_then(|(p, f)| f.map(|f| (p, f))) };
                let Some(mut inhalt) = mit.entpacke(true, &kopie.daten) else { continue };
                if inhalt.private.is_none()
                    && let Some(f) = inhalt.fach.clone()
                    && let Some(p) = altes.and_then(|a| f.oeffne(a))
                {
                    mit.privat = Some((p, f));
                    if let Some(neu) = mit.entpacke(true, &kopie.daten) {
                        inhalt = neu;
                    }
                }
                let zu = inhalt.private.is_none() && inhalt.fach.is_some();
                let stand = mit.wie_hochgeladen(&inhalt);
                let mut alle = true;
                for (bereich, alte) in &stand.ecken {
                    let Ok(b) = self.arbeitsbereich(bereich) else {
                        alle = false;
                        continue;
                    };
                    let hier = b.lese_ecke(&wer.nutzer())?;
                    let neue = cloud::vereine_ecken(&hier, alte);
                    if neue != hier {
                        b.schreibe_lese_ecke(&wer.nutzer(), &neue)?;
                    }
                }
                if alle && !zu {
                    ablage::entferne(&pfad).map_err(Fehler::datei(&pfad))?;
                    geoeffnet += 1;
                }
                break;
            }
        }
        Ok(geoeffnet)
    }

    /// Was von diesem Konto noch verschlossen beiseiteliegt: Lese-Ecken und
    /// Fächer aus der Cloud. `None`, wenn nichts da ist.
    pub fn alte_daten(&self) -> Option<AlteDaten> {
        let (konto, generation) = self.eigenes_spielerkonto()?;
        let jetzige = schluessel_id(&konto, generation);
        let nutzer = format!("{}.toml", Wer::Spieler(konto.clone()).nutzer());
        let mut aus = AlteDaten { dateien: self.fachkopien(&konto).len(), oeffenbar: false };
        for (_, ordner) in self.alte_ordner().into_iter().filter(|(id, _)| *id != jetzige) {
            let ecken = archiv::sammle(&ordner, &|_| false).unwrap_or_default().iter().filter(|d| ist_leseecke(&d.rel) && d.rel.ends_with(&nutzer)).count();
            aus.dateien += ecken;
        }
        aus.oeffenbar = self.alte_kontodateien().iter().any(|t| konten::akte_angaben(t).is_some_and(|(k, _)| k == konto))
            || !self.faecher_der_kopien(&konto, jetzige).is_empty();
        (aus.dateien > 0).then_some(aus)
    }

    /// Öffnet später mit dem alten Passwort, was beiseiteliegt.
    pub fn oeffne_alte_daten(&self, altes: &str) -> Ergebnis<Schluesselwechsel> {
        let (konto, generation) = self.eigenes_spielerkonto().ok_or_else(|| Fehler::KeinSpielerordner(self.wurzel.clone()))?;
        let passt = self.alte_kontodateien().iter().any(|t| konten::schluessel_aus_akte(t, altes).is_some_and(|(k, _, _)| k == konto))
            || self.faecher_der_kopien(&konto, schluessel_id(&konto, generation)).iter().any(|f| f.oeffne(altes).is_some());
        if !passt {
            return Err(Fehler::FalschesPasswort);
        }
        self.gleiche_schluessel_an(Some(altes), &[])
    }
}

#[cfg(test)]
#[path = "kontowechsel_tests.rs"]
mod tests;
