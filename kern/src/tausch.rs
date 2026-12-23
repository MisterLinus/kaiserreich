//! Viele Dateien eines Datenordners in einem Zug austauschen, etwa beim
//! Zurückspielen einer Sicherung.
//!
//! Erst wird alles Neue vollständig in einen Nebenordner geschrieben. Geht
//! dabei etwas schief, etwa weil der Stick voll ist, bleibt der
//! Datenordner unberührt. Erst danach wird getauscht: Was weichen muss,
//! wandert in einen zweiten Nebenordner, das Neue an seinen Platz. Beides
//! sind nur Umbenennungen auf demselben Datenträger. Scheitert eine davon,
//! wird alles Getauschte zurückgestellt. Gemischte Stände gibt es so nicht.
//!
//! Die Nebenordner liegen unter `.app` im Datenordner. Dieser Ordner kommt
//! in keine Sicherung und keinen Export.
//!
//! Ist ein Tausch fertig, bekommt sein Ordner zuerst in einem Schritt einen
//! anderen Namen (`erledigt-…`) und wird erst dann gelöscht. So gilt ein
//! Tausch, bei dem nur das Aufräumen hängt, nie als halb.
//!
//! Auch das Auflösen eines halben Tauschs verschiebt nur und löscht nichts:
//! Was seinen Platz verlässt, liegt danach im anderen Nebenordner. Scheitert
//! es unterwegs, lässt es sich beliebig oft neu versuchen, in beide Richtungen.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::archiv;
use crate::fehler::{Ergebnis, Fehler};

const VORSATZ: &str = "tausch-";
/// Was ein Tausch vorhat, bevor er die erste Datei bewegt. Bricht die App
/// mittendrin ab, lässt sich damit jeder Schritt zurück- oder zu Ende führen.
const PLAN: &str = "plan.json";
/// So beginnt der Ordner eines fertigen Tauschs, bis er gelöscht ist.
const ERLEDIGT: &str = "erledigt-";
/// Ließ sich der Ordner nicht umbenennen, sagt diese Datei darin dasselbe.
const FERTIG: &str = "fertig";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Plan {
    neu: Vec<String>,
    entfernen: Vec<String>,
    /// Was aus `neu` vor dem Tausch schon da war. Pläne von früher nennen es
    /// nicht; dann bleibt im Zweifel jede Datei stehen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vorher: Option<Vec<String>>,
}

/// Ein Tausch, der nicht zu Ende kam, etwa wegen eines Stromausfalls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OffenerTausch {
    pub id: String,
    /// Wie viele Dateien des vorigen Stands zur Seite gelegt sind.
    pub verdraengt: usize,
    /// Wie viele neue Dateien noch nicht an ihrem Platz sind.
    pub ausstehend: usize,
    /// Lässt er sich zu Ende führen? Dafür braucht es seinen Plan.
    pub fortsetzbar: bool,
}

fn lies_plan(ordner: &Path) -> Option<Plan> {
    serde_json::from_slice(&fs::read(ordner.join(PLAN)).ok()?).ok()
}

fn dateien(ordner: &Path) -> Vec<archiv::Datei> {
    archiv::sammle(ordner, &|_| false).unwrap_or_default()
}

/// Ob ein Tausch-Ordner einen halben Stand hinterlassen hat: Es liegt
/// Verdrängtes da, oder sein Plan zeigt, dass schon Neues an seinem Platz ist.
fn ist_offen(ordner: &Path) -> bool {
    if ordner.join(FERTIG).is_file() {
        return false;
    }
    if !dateien(&ordner.join("alt")).is_empty() {
        return true;
    }
    lies_plan(ordner).is_some_and(|p| {
        p.neu
            .iter()
            .any(|rel| !ordner.join("neu").join(rel).is_file())
    })
}

/// Alle Tausche im Datenordner, die nicht zu Ende kamen.
pub fn offene(wurzel: &Path) -> Vec<OffenerTausch> {
    let mut liste = Vec::new();
    for e in fs::read_dir(wurzel.join(".app"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = e.file_name().to_string_lossy().into_owned();
        let ordner = e.path();
        if !name.starts_with(VORSATZ) || !ist_offen(&ordner) {
            continue;
        }
        liste.push(OffenerTausch {
            id: name,
            verdraengt: dateien(&ordner.join("alt")).len(),
            ausstehend: dateien(&ordner.join("neu")).len(),
            fortsetzbar: ordner.join(PLAN).is_file(),
        });
    }
    liste.sort_by(|a, b| a.id.cmp(&b.id));
    liste
}

/// Ersetzt eine Datei durch eine andere, auch wenn das Ziel schon da ist.
fn setze(von: &Path, nach: &Path) -> Ergebnis<()> {
    if let Some(o) = nach.parent() {
        crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
    }
    if nach.is_file() {
        crate::platte::remove_file(nach).map_err(Fehler::datei(nach))?;
    }
    crate::platte::rename(von, nach).map_err(Fehler::datei(nach))
}

/// Verschiebt `hier` nach `ablage`, dann `ersatz` an den freien Platz. Geht
/// das Zweite nicht, kommt das Erste zurück.
fn wechsle(hier: &Path, ablage: &Path, ersatz: &Path) -> Ergebnis<()> {
    setze(hier, ablage)?;
    setze(ersatz, hier).inspect_err(|_| {
        let _ = crate::platte::rename(ablage, hier);
    })
}

/// Erklärt einen Tausch für fertig und räumt seinen Ordner weg. Gelöscht wird
/// erst, wenn er nicht mehr als offen gelten kann.
fn raeume_fertigen_weg(ordner: &Path) {
    let name = ordner.file_name().unwrap_or_default().to_string_lossy();
    let erledigt = ordner.with_file_name(format!("{ERLEDIGT}{name}"));
    // Hält gerade ein anderes Programm eine Datei darin offen, lässt Windows
    // das Umbenennen nicht zu. Meist ist das nach einem Augenblick vorbei.
    for versuch in 0..5 {
        if versuch > 0 {
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        if crate::platte::rename(ordner, &erledigt).is_ok() {
            let _ = crate::platte::remove_dir_all(&erledigt);
            return;
        }
    }
    if crate::platte::write(ordner.join(FERTIG), b"").is_ok() {
        loesche_markierten(ordner);
    }
}

/// Löscht einen Ordner mit der Datei [`FERTIG`]; sie selbst geht zuletzt.
fn loesche_markierten(ordner: &Path) {
    let _ = crate::platte::remove_dir_all(ordner.join("alt"));
    let _ = crate::platte::remove_dir_all(ordner.join("neu"));
    if !ordner.join("alt").exists() && !ordner.join("neu").exists() {
        let _ = crate::platte::remove_file(ordner.join(PLAN));
        let _ = crate::platte::remove_dir_all(ordner);
    }
}

/// Räumt weg, was von fertigen Tauschen noch daliegt. Offene bleiben.
pub fn raeume_reste(wurzel: &Path) {
    let app = wurzel.join(".app");
    let mut etwas = false;
    for e in fs::read_dir(&app).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with(ERLEDIGT) {
            etwas = true;
            let _ = crate::platte::remove_dir_all(e.path());
        } else if name.starts_with(VORSATZ) && e.path().join(FERTIG).is_file() {
            etwas = true;
            loesche_markierten(&e.path());
        }
    }
    if etwas {
        let _ = crate::platte::remove_dir(app);
    }
}

/// Löst einen offenen Tausch auf. `zurueck`: Der vorige Stand kommt
/// vollständig zurück, und was laut Plan vorher nicht da war, verschwindet.
/// Sagt ein Plan von früher das nicht, bleibt eine Datei ohne Gegenstück in
/// `alt` stehen: Es könnte die alte sein. Sonst wird der Tausch zu
/// Ende geführt (nur mit Plan). Danach ist der Datenordner wieder in einem
/// ganzen Stand.
pub fn loese(wurzel: &Path, id: &str, zurueck: bool) -> Ergebnis<()> {
    if !id.starts_with(VORSATZ) || id.contains(['/', '\\']) || id.contains("..") {
        return Err(Fehler::Tausch(format!("„{id}“ ist kein Tausch")));
    }
    let ordner = wurzel.join(".app").join(id);
    let plan = lies_plan(&ordner);
    let (neu, alt) = (ordner.join("neu"), ordner.join("alt"));
    if zurueck {
        if let Some(p) = &plan {
            for rel in &p.neu {
                let hier = wurzel.join(rel);
                if neu.join(rel).is_file() || !hier.is_file() {
                    continue;
                }
                ablage::probe_scheitern().map_err(Fehler::datei(&hier))?;
                let a = alt.join(rel);
                if a.is_file() {
                    wechsle(&hier, &neu.join(rel), &a)?;
                } else if p.vorher.as_ref().is_some_and(|v| !v.contains(rel)) {
                    setze(&hier, &neu.join(rel))?;
                }
            }
        }
        for d in dateien(&alt) {
            setze(&d.pfad, &wurzel.join(&d.rel))?;
        }
    } else {
        let Some(p) = plan else {
            return Err(Fehler::Tausch(
                "Dieser Tausch hat keinen Plan und lässt sich nur zurücknehmen.".into(),
            ));
        };
        for d in dateien(&neu) {
            ablage::probe_scheitern().map_err(Fehler::datei(&d.pfad))?;
            let (hier, dort) = (wurzel.join(&d.rel), alt.join(&d.rel));
            // Liegt hier noch die alte Datei, kommt sie erst beiseite.
            if hier.is_file() && !dort.is_file() {
                wechsle(&hier, &dort, &d.pfad)?;
            } else {
                setze(&d.pfad, &hier)?;
            }
        }
        // Unterscheidet sich ein Name nur in Groß- und Kleinschreibung von
        // einem neuen, ist es unter Windows dieselbe Datei: Sie bleibt.
        let bleibt: std::collections::HashSet<String> =
            p.neu.iter().map(|rel| rel.to_lowercase()).collect();
        for rel in &p.entfernen {
            if bleibt.contains(&rel.to_lowercase()) {
                continue;
            }
            let hier = wurzel.join(rel);
            if hier.is_file() && !alt.join(rel).is_file() {
                let ziel = alt.join(rel);
                setze(&hier, &ziel)?;
            }
        }
    }
    ablage::vermerke_aenderung();
    raeume_fertigen_weg(&ordner);
    raeume_reste(wurzel);
    let _ = crate::platte::remove_dir(wurzel.join(".app"));
    Ok(())
}

pub(crate) struct Tausch {
    wurzel: PathBuf,
    ordner: PathBuf,
}

impl Tausch {
    /// Legt die Nebenordner an. Reste eines früheren, abgebrochenen
    /// Tauschs, in denen nichts Verdrängtes liegt, räumt er dabei weg.
    pub(crate) fn beginne(wurzel: &Path) -> Ergebnis<Self> {
        raeume_reste(wurzel);
        let app = wurzel.join(".app");
        for alt in fs::read_dir(&app).into_iter().flatten().flatten() {
            let name = alt.file_name().to_string_lossy().into_owned();
            let verdraengt = alt.path().join("alt");
            let leer = archiv::sammle(&verdraengt, &|_| false)
                .map(|d| d.is_empty())
                .unwrap_or(false);
            if name.starts_with(VORSATZ) && leer && !ist_offen(&alt.path()) {
                let _ = crate::platte::remove_dir_all(alt.path());
            }
        }
        let ordner = app.join(format!("{VORSATZ}{}", crate::kennung::AbsatzId::neu()));
        crate::platte::create_dir_all(ordner.join("neu")).map_err(Fehler::datei(&ordner))?;
        Ok(Self {
            wurzel: wurzel.to_path_buf(),
            ordner,
        })
    }

    /// Wohin das Neue geschrieben wird, bevor es an seinen Platz kommt.
    pub(crate) fn neu(&self) -> PathBuf {
        self.ordner.join("neu")
    }

    /// Wohin eine Datei mit diesem Pfad ab dem Datenordner vorher kommt.
    pub(crate) fn platz(&self, rel: &str) -> PathBuf {
        self.neu().join(rel)
    }

    /// Tauscht: Alles unter [`Tausch::neu`] kommt an seinen Platz im
    /// Datenordner, und die Dateien in `entfernen` verschwinden. Scheitert
    /// ein Schritt, ist danach alles wie vorher.
    pub(crate) fn vollziehe(self, entfernen: &[String]) -> Ergebnis<()> {
        let neu = archiv::sammle(&self.neu(), &|_| false)?;
        let plan = Plan {
            neu: neu.iter().map(|d| d.rel.clone()).collect(),
            entfernen: entfernen.to_vec(),
            vorher: Some(neu.iter().filter(|d| self.wurzel.join(&d.rel).is_file()).map(|d| d.rel.clone()).collect()),
        };
        ablage::schreibe_atomar(
            &self.ordner.join(PLAN),
            serde_json::to_string(&plan)
                .expect("immer schreibbar")
                .as_bytes(),
        )?;
        let alt_ordner = self.ordner.join("alt");
        let mut weg: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut her: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut tausche = || -> Ergebnis<()> {
            let raus = entfernen
                .iter()
                .map(String::as_str)
                .chain(neu.iter().map(|d| d.rel.as_str()));
            for rel in raus {
                let hier = self.wurzel.join(rel);
                let dort = alt_ordner.join(rel);
                if !hier.is_file() || dort.exists() {
                    continue;
                }
                if let Some(o) = dort.parent() {
                    crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
                }
                ablage::probe_scheitern()
                    .and_then(|_| crate::platte::rename(&hier, &dort))
                    .map_err(Fehler::datei(&hier))?;
                weg.push((hier, dort));
            }
            for d in &neu {
                let hier = self.wurzel.join(&d.rel);
                if let Some(o) = hier.parent() {
                    crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
                }
                ablage::probe_scheitern()
                    .and_then(|_| crate::platte::rename(&d.pfad, &hier))
                    .map_err(Fehler::datei(&hier))?;
                her.push((d.pfad.clone(), hier));
            }
            Ok(())
        };
        let ergebnis = tausche();
        ablage::vermerke_aenderung();
        if let Err(fehler) = ergebnis {
            // Zurück auf den Stand von vorher, in umgekehrter Reihenfolge.
            for (dort, hier) in her.iter().rev() {
                let _ = crate::platte::rename(hier, dort);
            }
            for (hier, dort) in weg.iter().rev() {
                let _ = crate::platte::rename(dort, hier);
            }
            return Err(fehler);
        }
        raeume_fertigen_weg(&self.ordner);
        // Hat erst der Tausch den Ordner .app angelegt, verschwindet er wieder.
        if let Some(app) = self.ordner.parent() {
            let _ = crate::platte::remove_dir(app);
        }
        Ok(())
    }
}

impl Drop for Tausch {
    /// Ein Tausch, der nicht vollzogen wurde, hinterlässt nichts. Nach einem
    /// gescheiterten bleibt das Verdrängte liegen, falls das Zurückstellen
    /// selbst nicht ganz gelang.
    fn drop(&mut self) {
        let alt = self.ordner.join("alt");
        let leer = archiv::sammle(&alt, &|_| false)
            .map(|d| d.is_empty())
            .unwrap_or(true);
        if leer {
            let _ = crate::platte::remove_dir_all(&self.ordner);
            // Hat erst der Tausch den Ordner .app angelegt, verschwindet er wieder.
            if let Some(app) = self.ordner.parent() {
                let _ = crate::platte::remove_dir(app);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lies(p: &Path) -> String {
        fs::read_to_string(p).unwrap()
    }

    #[test]
    fn tauscht_alles_oder_nichts() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        fs::create_dir_all(w.join("a")).unwrap();
        fs::write(w.join("a/eins.md"), "alt eins").unwrap();
        fs::write(w.join("a/zwei.md"), "alt zwei").unwrap();
        fs::write(w.join("weg.md"), "verschwindet").unwrap();

        // Scheitert der Tausch mittendrin, ist alles wie vorher.
        let t = Tausch::beginne(&w).unwrap();
        fs::create_dir_all(t.platz("a")).unwrap();
        fs::write(t.platz("a/eins.md"), "neu eins").unwrap();
        fs::write(t.platz("a/zwei.md"), "neu zwei").unwrap();
        fs::write(t.platz("drei.md"), "neu drei").unwrap();
        ablage::scheitere_nach(Some(4));
        assert!(t.vollziehe(&["weg.md".into()]).is_err());
        ablage::scheitere_nach(None);
        assert_eq!(lies(&w.join("a/eins.md")), "alt eins");
        assert_eq!(lies(&w.join("a/zwei.md")), "alt zwei");
        assert_eq!(lies(&w.join("weg.md")), "verschwindet");
        assert!(!w.join("drei.md").exists());

        // Gelingt er, liegt das Neue da und nichts bleibt zurück.
        let t = Tausch::beginne(&w).unwrap();
        fs::create_dir_all(t.platz("a")).unwrap();
        fs::write(t.platz("a/eins.md"), "neu eins").unwrap();
        fs::write(t.platz("drei.md"), "neu drei").unwrap();
        t.vollziehe(&["weg.md".into()]).unwrap();
        assert_eq!(lies(&w.join("a/eins.md")), "neu eins");
        assert_eq!(lies(&w.join("a/zwei.md")), "alt zwei");
        assert_eq!(lies(&w.join("drei.md")), "neu drei");
        assert!(!w.join("weg.md").exists());
        assert!(!w.join(".app").exists(), "keine Nebenordner bleiben zurück");
    }

    /// So sieht der Datenordner aus, wenn der Strom mitten im Tausch
    /// ausfällt: weg.md und das alte eins.md liegen beiseite, drei.md ist
    /// schon an seinem Platz, das neue eins.md noch nicht.
    fn halber_tausch(w: &Path, mit_plan: bool) -> String {
        let t = w.join(".app").join(format!("{VORSATZ}probe"));
        for (rel, text) in [
            ("alt/weg.md", "verschwindet"),
            ("alt/a/eins.md", "alt eins"),
            ("neu/a/eins.md", "neu eins"),
        ] {
            let p = t.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        fs::create_dir_all(w.join("a")).unwrap();
        fs::write(w.join("a/zwei.md"), "alt zwei").unwrap();
        fs::write(w.join("drei.md"), "neu drei").unwrap();
        if mit_plan {
            let plan = Plan {
                neu: vec!["a/eins.md".into(), "drei.md".into()],
                entfernen: vec!["weg.md".into()],
                vorher: Some(vec!["a/eins.md".into()]),
            };
            fs::write(t.join(PLAN), serde_json::to_string(&plan).unwrap()).unwrap();
        }
        format!("{VORSATZ}probe")
    }

    #[test]
    fn findet_den_halben_tausch_und_holt_den_vorigen_stand_zurueck() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = halber_tausch(&w, true);
        assert_eq!(
            offene(&w),
            [OffenerTausch {
                id: id.clone(),
                verdraengt: 2,
                ausstehend: 1,
                fortsetzbar: true
            }]
        );
        loese(&w, &id, true).unwrap();
        assert_eq!(lies(&w.join("a/eins.md")), "alt eins");
        assert_eq!(lies(&w.join("a/zwei.md")), "alt zwei");
        assert_eq!(lies(&w.join("weg.md")), "verschwindet");
        assert!(!w.join("drei.md").exists(), "was neu dazukam, verschwindet");
        assert!(!w.join(".app").exists());
        assert!(offene(&w).is_empty());
    }

    #[test]
    fn fuehrt_den_halben_tausch_zu_ende() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = halber_tausch(&w, true);
        loese(&w, &id, false).unwrap();
        assert_eq!(lies(&w.join("a/eins.md")), "neu eins");
        assert_eq!(lies(&w.join("a/zwei.md")), "alt zwei");
        assert_eq!(lies(&w.join("drei.md")), "neu drei");
        assert!(!w.join("weg.md").exists());
        assert!(!w.join(".app").exists());
    }

    #[test]
    fn zu_ende_fuehren_behaelt_eine_nur_anders_geschriebene_datei() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = format!("{VORSATZ}schreibweise");
        let t = w.join(".app").join(&id);
        fs::create_dir_all(t.join("neu")).unwrap();
        fs::write(t.join("neu/ähre.md"), "neu").unwrap();
        fs::write(w.join("Ähre.md"), "alt").unwrap();
        fs::create_dir_all(t.join("alt")).unwrap();
        fs::write(t.join("alt/weg.md"), "verschwindet").unwrap();
        let plan = Plan {
            neu: vec!["ähre.md".into()],
            entfernen: vec!["weg.md".into(), "Ähre.md".into()],
            vorher: None,
        };
        fs::write(t.join(PLAN), serde_json::to_string(&plan).unwrap()).unwrap();
        loese(&w, &id, false).unwrap();
        assert_eq!(lies(&w.join("ähre.md")), "neu");
        assert!(!w.join("weg.md").exists());
    }

    #[test]
    fn ohne_plan_nur_zurueck_und_nichts_von_selbst() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = halber_tausch(&w, false);
        // Ein neuer Tausch räumt den halben nicht weg.
        drop(Tausch::beginne(&w).unwrap());
        assert_eq!(offene(&w).len(), 1);
        assert!(!offene(&w)[0].fortsetzbar);
        assert!(matches!(loese(&w, &id, false), Err(Fehler::Tausch(_))));
        assert!(matches!(
            loese(&w, "../etwas", true),
            Err(Fehler::Tausch(_))
        ));
        assert_eq!(
            lies(&w.join("drei.md")),
            "neu drei",
            "eine abgelehnte Wahl ändert nichts"
        );
        loese(&w, &id, true).unwrap();
        assert_eq!(lies(&w.join("a/eins.md")), "alt eins");
        assert_eq!(lies(&w.join("weg.md")), "verschwindet");
    }

    #[test]
    fn scheitert_der_erste_schritt_bleibt_alles() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("eins.md"), "alt").unwrap();
        let t = Tausch::beginne(&w).unwrap();
        fs::write(t.platz("eins.md"), "neu").unwrap();
        let ordner = t.ordner.clone();
        // Scheitert schon der erste Schritt, nimmt der Tausch alles zurück;
        // bis dahin lag sein Plan bereits auf der Platte.
        ablage::scheitere_nach(Some(0));
        let r = t.vollziehe(&[]);
        ablage::scheitere_nach(None);
        assert!(r.is_err());
        assert_eq!(lies(&w.join("eins.md")), "alt");
        assert!(
            !ordner.join("alt").exists()
                || archiv::sammle(&ordner.join("alt"), &|_| false)
                    .unwrap()
                    .is_empty()
        );
    }

    #[test]
    fn halber_tausch_ohne_verdraengtes_bleibt_stehen() {
        // Nur Neues kam dazu, nichts lag beiseite: Der Plan zeigt trotzdem,
        // dass der Tausch halb ist. Ein neuer Tausch räumt ihn nicht weg.
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let t = w.join(".app").join(format!("{VORSATZ}nur-neu"));
        fs::create_dir_all(t.join("neu")).unwrap();
        fs::write(t.join("neu/zwei.md"), "neu zwei").unwrap();
        fs::write(w.join("eins.md"), "neu eins").unwrap();
        let plan = Plan {
            neu: vec!["eins.md".into(), "zwei.md".into()],
            entfernen: vec![],
            vorher: Some(vec![]),
        };
        fs::write(t.join(PLAN), serde_json::to_string(&plan).unwrap()).unwrap();
        drop(Tausch::beginne(&w).unwrap());
        assert_eq!(offene(&w).len(), 1);
        loese(&w, &format!("{VORSATZ}nur-neu"), true).unwrap();
        assert!(!w.join("eins.md").exists() && !w.join("zwei.md").exists());
    }

    /// Ein ganzer Tausch, bei dem nur das Aufräumen fehlt: a und b haben eine
    /// neue Fassung, c ist neu, weg ist verdrängt.
    fn getauscht_ohne_aufraeumen(w: &Path, vorher: Option<Vec<String>>) -> String {
        let t = w.join(".app").join(format!("{VORSATZ}ganz"));
        fs::create_dir_all(t.join("alt")).unwrap();
        fs::create_dir_all(t.join("neu")).unwrap();
        for (rel, text) in [("a.md", "alt a"), ("b.md", "alt b"), ("weg.md", "alt weg")] {
            fs::write(t.join("alt").join(rel), text).unwrap();
        }
        for rel in ["a.md", "b.md", "c.md"] {
            fs::write(w.join(rel), format!("neu {rel}")).unwrap();
        }
        let plan = Plan { neu: vec!["a.md".into(), "b.md".into(), "c.md".into()], entfernen: vec!["weg.md".into()], vorher };
        fs::write(t.join(PLAN), serde_json::to_string(&plan).unwrap()).unwrap();
        format!("{VORSATZ}ganz")
    }

    /// Zweimal zurückholen mit einem Fehler dazwischen, an jeder Stelle:
    /// Keine Datei geht verloren, und auch „zu Ende führen“ geht danach noch.
    #[test]
    fn zurueckholen_mit_fehler_dazwischen_verliert_nichts() {
        for nach in 0..3 {
            for dann_zurueck in [true, false] {
                let tmp = tempfile::tempdir().unwrap();
                let w = tmp.path().join("Daten");
                let id = getauscht_ohne_aufraeumen(&w, Some(vec!["a.md".into(), "b.md".into()]));
                ablage::scheitere_nach(Some(nach));
                let erster = loese(&w, &id, true);
                ablage::scheitere_nach(None);
                assert!(erster.is_err());
                assert_eq!(offene(&w).len(), 1);
                loese(&w, &id, dann_zurueck).unwrap();
                if dann_zurueck {
                    assert_eq!([lies(&w.join("a.md")), lies(&w.join("b.md")), lies(&w.join("weg.md"))], ["alt a", "alt b", "alt weg"]);
                    assert!(!w.join("c.md").exists(), "was vorher nicht da war, verschwindet");
                } else {
                    assert_eq!([lies(&w.join("a.md")), lies(&w.join("b.md")), lies(&w.join("c.md"))], ["neu a.md", "neu b.md", "neu c.md"]);
                    assert!(!w.join("weg.md").exists());
                }
                assert!(!w.join(".app").exists());
            }
        }
    }

    /// Zu Ende führen, Fehler, dann doch zurück: Auch das verliert nichts.
    #[test]
    fn zu_ende_fuehren_mit_fehler_dazwischen_laesst_sich_zuruecknehmen() {
        for nach in 0..2 {
            let tmp = tempfile::tempdir().unwrap();
            let w = tmp.path().join("Daten");
            let t = w.join(".app").join(format!("{VORSATZ}anfang"));
            fs::create_dir_all(t.join("neu")).unwrap();
            fs::create_dir_all(t.join("alt")).unwrap();
            fs::write(t.join("alt/weg.md"), "alt weg").unwrap();
            for rel in ["a.md", "b.md"] {
                fs::write(w.join(rel), format!("alt {rel}")).unwrap();
                fs::write(t.join("neu").join(rel), format!("neu {rel}")).unwrap();
            }
            let plan = Plan { neu: vec!["a.md".into(), "b.md".into()], entfernen: vec!["weg.md".into()], vorher: Some(vec!["a.md".into(), "b.md".into()]) };
            fs::write(t.join(PLAN), serde_json::to_string(&plan).unwrap()).unwrap();
            let id = format!("{VORSATZ}anfang");
            ablage::scheitere_nach(Some(nach));
            let erster = loese(&w, &id, false);
            ablage::scheitere_nach(None);
            assert!(erster.is_err());
            loese(&w, &id, true).unwrap();
            assert_eq!([lies(&w.join("a.md")), lies(&w.join("b.md")), lies(&w.join("weg.md"))], ["alt a.md", "alt b.md", "alt weg"]);
        }
    }

    /// Eine wirklich gesperrte Datei, wie von einem Virenscanner.
    #[cfg(windows)]
    #[test]
    fn eine_gesperrte_datei_haelt_das_zurueckholen_nur_auf() {
        use std::os::windows::fs::OpenOptionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = getauscht_ohne_aufraeumen(&w, Some(vec!["a.md".into(), "b.md".into()]));
        let gesperrt = fs::OpenOptions::new().read(true).share_mode(1).open(w.join("b.md")).unwrap();
        assert!(loese(&w, &id, true).is_err());
        assert_eq!(lies(&w.join("a.md")), "alt a");
        drop(gesperrt);
        loese(&w, &id, true).unwrap();
        assert_eq!([lies(&w.join("a.md")), lies(&w.join("b.md"))], ["alt a", "alt b"]);
    }

    /// Hängt nach einem gelungenen Tausch nur das Aufräumen, gilt er nicht
    /// als offen. Der Rest verschwindet beim nächsten Mal.
    #[cfg(windows)]
    #[test]
    fn haengt_nur_das_aufraeumen_gilt_der_tausch_als_fertig() {
        use std::os::windows::fs::OpenOptionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = getauscht_ohne_aufraeumen(&w, Some(vec!["a.md".into(), "b.md".into()]));
        let ordner = w.join(".app").join(&id);
        let gesperrt = fs::OpenOptions::new().read(true).share_mode(1).open(ordner.join("alt/b.md")).unwrap();
        raeume_fertigen_weg(&ordner);
        assert!(ordner.join("alt/b.md").exists(), "die gesperrte Datei liegt noch da");
        assert!(offene(&w).is_empty(), "trotzdem wird nichts zum Zurückholen angeboten");
        drop(gesperrt);
        raeume_reste(&w);
        assert!(!w.join(".app").exists());
        assert_eq!(lies(&w.join("a.md")), "neu a.md");
    }

    #[test]
    fn reste_fertiger_tausche_verschwinden_offene_bleiben() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = getauscht_ohne_aufraeumen(&w, None);
        let rest = w.join(".app").join(format!("{ERLEDIGT}{VORSATZ}frueher"));
        fs::create_dir_all(rest.join("alt")).unwrap();
        fs::write(rest.join("alt/x.md"), "x").unwrap();
        assert_eq!(offene(&w).len(), 1);
        drop(Tausch::beginne(&w).unwrap());
        assert!(!rest.exists());
        assert_eq!(offene(&w)[0].id, id);
    }

    /// Pläne von früher sagen nicht, was vorher da war. Eine Datei ohne
    /// Gegenstück könnte die alte sein und bleibt darum stehen.
    #[test]
    fn ein_plan_von_frueher_loescht_nichts_ohne_gegenstueck() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        let id = getauscht_ohne_aufraeumen(&w, None);
        // a ist schon beim ersten Versuch zurückgekommen.
        fs::rename(w.join(".app").join(&id).join("alt/a.md"), w.join("a.md")).unwrap();
        let text = fs::read_to_string(w.join(".app").join(&id).join(PLAN)).unwrap();
        assert!(!text.contains("vorher"));
        loese(&w, &id, true).unwrap();
        assert_eq!([lies(&w.join("a.md")), lies(&w.join("b.md")), lies(&w.join("c.md"))], ["alt a", "alt b", "neu c.md"]);
    }

    #[test]
    fn der_plan_nennt_was_vorher_da_war() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("eins.md"), "alt").unwrap();
        let t = Tausch::beginne(&w).unwrap();
        fs::write(t.platz("eins.md"), "neu").unwrap();
        fs::write(t.platz("zwei.md"), "neu").unwrap();
        let ordner = t.ordner.clone();
        // Der Plan liegt schon da, wenn der erste Schritt scheitert.
        ablage::scheitere_nach(Some(1));
        fs::create_dir_all(ordner.join("alt")).unwrap();
        fs::write(ordner.join("alt/halt.md"), "damit der Ordner liegen bleibt").unwrap();
        assert!(t.vollziehe(&[]).is_err());
        ablage::scheitere_nach(None);
        assert_eq!(lies_plan(&ordner).unwrap().vorher, Some(vec!["eins.md".to_string()]));
    }
}
