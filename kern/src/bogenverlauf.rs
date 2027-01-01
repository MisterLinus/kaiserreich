//! Was zu einem Charakterbogen außer seinen Zeilen gehört (0.6.2): der
//! Verlauf seiner Änderungen, sein Bild, Kopieren und Wegwerfen.
//!
//! **Verlauf.** Neben `bogen.json` führt jedes Gerät seine eigene Datei
//! `verlauf-<Gerät>.json`. So schreiben nie zwei Geräte in dieselbe, und der
//! Abgleich hat nichts zu vereinen. Gelesen werden alle zusammen. Sie sind
//! nur für die Spielleitung: Geht ein Bogen zu einem Spieler, bleiben sie da.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ablage;
use crate::bogen::{Anhang, Bogen, Bogenordner, Schreiber, Weitere, leer, schreibe_verschluesselt, zerlege};
use crate::fehler::{Ergebnis, Fehler};
use crate::kampagne;
use crate::kennung::Kennung;
use crate::papierkorb::{Art, Papierkorb};

const VERLAUFSFORMAT: u32 = 1;
/// So viele Änderungen hebt ein Gerät je Bogen auf.
const HOECHSTENS: usize = 2000;
/// Wer länger an derselben Stelle tippt, hat sie einmal geändert.
const ZUSAMMEN: i64 = 15 * 60 * 1000;
/// Diese Stellen ändern sich dauernd oder sagen niemandem etwas.
const STILL: [&str; 3] = ["vorraete/", "verbraucht/", "regeln/"];

/// Eine Änderung an einer Stelle des Bogens.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aenderung {
    pub am: i64,
    /// Kennung des Kontos oder `spielleitung`.
    pub wer: String,
    /// Die Stelle, wie im `buch`. Leer: Der Bogen wurde angelegt.
    pub ort: String,
    /// Fehlt, wenn es die Stelle vorher nicht gab.
    #[serde(skip_serializing_if = "leer")]
    pub alt: Option<Value>,
    /// Fehlt, wenn sie gelöscht wurde.
    #[serde(skip_serializing_if = "leer")]
    pub neu: Option<Value>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Verlaufsdatei {
    formatversion: u32,
    eintraege: Vec<Aenderung>,
    #[serde(flatten)]
    weitere: Weitere,
}

/// Alles, was zwischen zwei Fassungen anders ist.
fn unterschiede(alt: Option<&Bogen>, neu: &Bogen, wer: &str, am: i64) -> Vec<Aenderung> {
    let Some(alt) = alt else { return vec![Aenderung { am, wer: wer.into(), ..Default::default() }] };
    let (vorher, nachher) = (zerlege(alt), zerlege(neu));
    let mut orte: Vec<&String> = vorher.keys().chain(nachher.keys()).collect();
    orte.sort();
    orte.dedup();
    orte.into_iter()
        .filter(|o| !o.ends_with("/#") && !STILL.iter().any(|s| o.starts_with(s)))
        .map(|o| (o, vorher.get(o), nachher.get(o)))
        .filter(|(_, a, n)| a != n)
        .map(|(o, a, n)| Aenderung { am, wer: wer.into(), ort: o.clone(), alt: a.cloned(), neu: n.cloned(), ..Default::default() })
        .collect()
}

impl Bogenordner {
    fn ordner(&self, id: &Kennung) -> PathBuf {
        self.pfad(id).parent().expect("die Datei liegt in ihrem Ordner").to_path_buf()
    }

    fn lies_verlauf(pfad: &Path) -> Ergebnis<Verlaufsdatei> {
        let v: Verlaufsdatei = serde_json::from_slice(&ablage::lies_bytes(pfad)?)
            .map_err(|e| Fehler::EinstellungUnlesbar { pfad: pfad.to_path_buf(), grund: format!("Zeile {}, Spalte {}", e.line(), e.column()) })?;
        if v.formatversion > VERLAUFSFORMAT {
            return Err(Fehler::FormatZuNeu { gefunden: v.formatversion, bekannt: VERLAUFSFORMAT });
        }
        Ok(v)
    }

    /// Schreibt auf, was sich geändert hat. Ein unlesbarer Verlauf bleibt liegen.
    pub(crate) fn vermerke_verlauf(&self, alt: Option<&Bogen>, neu: &Bogen, s: Schreiber, jetzt: i64) -> Ergebnis<()> {
        // Beim Spieler entsteht kein Verlauf. Was er ändert, schreibt die App
        // der Spielleitung auf, wenn es dort ankommt.
        if self.daten.spielerzugang().is_some() {
            return Ok(());
        }
        let neue = unterschiede(alt, neu, s.wer, jetzt);
        if neue.is_empty() {
            return Ok(());
        }
        let pfad = self.ordner(&neu.id).join(format!("verlauf-{}.json", s.geraet));
        let mut datei = if pfad.is_file() { Self::lies_verlauf(&pfad)? } else { Verlaufsdatei::default() };
        datei.formatversion = VERLAUFSFORMAT;
        for n in neue {
            let vorige = datei.eintraege.iter().rposition(|e| e.ort == n.ort && !n.ort.is_empty());
            match vorige.filter(|i| datei.eintraege[*i].wer == n.wer && n.am - datei.eintraege[*i].am <= ZUSAMMEN && datei.eintraege[*i].neu == n.alt) {
                Some(i) if datei.eintraege[i].alt == n.neu => drop(datei.eintraege.remove(i)),
                Some(i) => {
                    let e = datei.eintraege.remove(i);
                    datei.eintraege.push(Aenderung { am: n.am, neu: n.neu, ..e });
                }
                None => datei.eintraege.push(n),
            }
        }
        let zuviel = datei.eintraege.len().saturating_sub(HOECHSTENS);
        datei.eintraege.drain(..zuviel);
        schreibe_verschluesselt(&self.daten, &pfad, &serde_json::to_string(&datei).expect("immer schreibbar"))
    }

    /// Der Verlauf aller Geräte, das Neueste zuerst.
    pub fn verlauf(&self, id: &Kennung) -> Vec<Aenderung> {
        let mut aus: Vec<Aenderung> = std::fs::read_dir(self.ordner(id))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.starts_with("verlauf-") && name.ends_with(".json")
            })
            .filter_map(|e| Self::lies_verlauf(&e.path()).ok())
            .flat_map(|v| v.eintraege)
            .collect();
        aus.sort_by(|a, b| b.am.cmp(&a.am).then_with(|| a.ort.cmp(&b.ort)));
        aus
    }

    /// Legt eine Kopie mit eigener Kennung an, samt Bild. Verlauf und Buch
    /// beginnen neu: Eine Änderung an der Kopie trifft nie das Original.
    pub fn kopiere(&self, id: &Kennung, name: &str, s: Schreiber) -> Ergebnis<Bogen> {
        self.kopiere_mit(id, name, s, |b| b)
    }

    /// Wie [`Self::kopiere`]. Was `mach` ändert, steht schon beim ersten
    /// Schreiben in der Kopie (0.6.19).
    pub fn kopiere_mit(&self, id: &Kennung, name: &str, s: Schreiber, mach: impl FnOnce(Bogen) -> Bogen) -> Ergebnis<Bogen> {
        let quelle = mach(self.lies(id)?);
        let mut kopie = Bogen { id: Kennung::neu(), name: name.into(), buch: Default::default(), ersetzt: Vec::new(), blog: Vec::new(), abgaben: Vec::new(), antraege: Vec::new(), blattnotizen: Vec::new(), lebenslauf: Vec::new(), ..quelle };
        if let Some(pfad) = self.bildpfad(id, &kopie.bild) {
            kopie.bild = self.lege_bild(&kopie.id, &ablage::lies_bytes(&pfad)?)?;
        } else {
            kopie.bild.clear();
        }
        for g in &mut kopie.gegenstaende {
            g.bild = match self.bildpfad(id, &g.bild) {
                Some(pfad) => self.lege_bild(&kopie.id, &ablage::lies_bytes(&pfad)?)?,
                None => String::new(),
            };
        }
        for x in &mut kopie.begleiter {
            x.bild = match self.bildpfad(id, &x.bild) {
                Some(pfad) => self.lege_bild(&kopie.id, &ablage::lies_bytes(&pfad)?)?,
                None => String::new(),
            };
        }
        // PDFs kommen unter neuem Namen mit, geteilt sind sie an der Kopie nicht (0.6.26).
        for a in std::mem::take(&mut kopie.anhaenge) {
            if let Some(pfad) = self.anhangpfad(id, &a.datei) {
                let neu = self.lege_anhang(&kopie.id, &ablage::lies_bytes(&pfad)?)?;
                kopie.anhaenge.push(Anhang { id: neu.id, datei: neu.datei, geteilt: false, ..a });
            }
        }
        self.speichere(None, &kopie, s)
    }

    /// Legt den ganzen Ordner des Charakters in den Papierkorb.
    pub fn wirf_weg(&self, id: &Kennung) -> Ergebnis<String> {
        // Auch ein unlesbarer Bogen muss sich wegräumen lassen.
        let name = self.lies(id).map(|b| b.name).unwrap_or_default();
        let name = if name.trim().is_empty() { "Charakter ohne Namen" } else { name.trim() };
        Papierkorb::neu(&self.daten.wurzel).wirf_weg(&self.ordner(id), Art::Charakterbogen, name)
    }

    /// Legt ein fertig verkleinertes Bild neben den Bogen. Liefert den Namen für `bild`.
    pub fn lege_bild(&self, id: &Kennung, jpeg: &[u8]) -> Ergebnis<String> {
        let name = format!("bild-{}.jpg", Kennung::neu().als_str());
        self.schreibe_bild(id, &name, jpeg)?;
        Ok(name)
    }

    /// Schreibt ein Bild unter seinem Namen, verschlüsselt wie der Bogen.
    pub(crate) fn schreibe_bild(&self, id: &Kennung, name: &str, jpeg: &[u8]) -> Ergebnis<()> {
        let pfad = self.ordner(id).join(name);
        let bytes = match crate::krypto::schreibschluessel(&pfad) {
            Some((kennung, schluessel)) => crate::krypto::verschluessle(&schluessel, kennung, jpeg),
            None if self.daten.schutzstand()?.verschluesselung => return Err(Fehler::Gesperrt),
            None => jpeg.to_vec(),
        };
        ablage::schreibe_atomar(&pfad, &bytes)
    }

    /// Legt eine PDF-Datei neben den Bogen (0.6.26). Den Namen gibt ihr der Aufrufer.
    pub fn lege_anhang(&self, id: &Kennung, pdf: &[u8]) -> Ergebnis<Anhang> {
        if pdf.len() > kampagne::GROESSTE_ABLAGE {
            return Err(Fehler::Regelwerk { grund: "Diese Datei ist größer als 10 MB.".into() });
        }
        if !pdf.starts_with(b"%PDF-") {
            return Err(Fehler::Regelwerk { grund: "Das ist keine PDF-Datei. An einen Charakter passen nur PDFs.".into() });
        }
        let kennung = Kennung::neu();
        let datei = format!("datei-{}.pdf", kennung.als_str());
        self.schreibe_bild(id, &datei, pdf)?;
        Ok(Anhang { id: kennung.to_string(), datei, groesse: pdf.len() as i64, am: jiff::Timestamp::now().as_millisecond(), ..Default::default() })
    }

    /// Wo eine PDF-Datei liegt. `None`, wenn es sie nicht gibt oder der Name nicht von hier stammt.
    pub fn anhangpfad(&self, id: &Kennung, name: &str) -> Option<PathBuf> {
        kampagne::ablagename(name).filter(|_| name.ends_with(".pdf"))?;
        Some(self.ordner(id).join(name)).filter(|p| p.is_file())
    }

    /// Räumt PDFs weg, die kein Bogen mehr nennt. Nur beim Start: Solange die
    /// App läuft, holt Strg+Z ein gelöschtes zurück.
    pub fn raeume_anhaenge(&self) {
        for b in self.alle().into_iter().filter_map(|g| g.ergebnis.ok()) {
            for e in std::fs::read_dir(self.ordner(&b.id)).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.ends_with(".pdf") && kampagne::ist_ablage(&name) && !b.anhaenge.iter().any(|a| a.datei == name) {
                    let _ = crate::platte::remove_file(e.path());
                }
            }
        }
    }

    /// Wo das Bild liegt. `None`, wenn es keines gibt oder der Name nicht von hier stammt.
    pub fn bildpfad(&self, id: &Kennung, name: &str) -> Option<PathBuf> {
        let kennung = name.strip_prefix("bild-")?.strip_suffix(".jpg")?;
        Kennung::parse(kennung).ok()?;
        Some(self.ordner(id).join(name)).filter(|p| p.is_file())
    }
}

#[cfg(test)]
#[path = "bogenverlauf_tests.rs"]
mod tests;
