//! Wo die Arbeitsbereiche liegen (0.5.2).
//!
//! Dateien gleicht der Abgleich über ihren Pfad ab. Wird ein Arbeitsbereich
//! umbenannt, gelöscht oder zurückgeholt, ändern sich aber alle seine Pfade
//! auf einmal. Damit Änderungen anderer Geräte ihm folgen, steht vor jedem
//! Abgleich fest, welcher Ordner zu welcher Kennung gehört: hier, im letzten
//! gemeinsamen Stand und auf dem Server ([`Bund::bereiche`]). Daraus ergibt
//! sich für jeden Arbeitsbereich ein Ort. Liegt er hier noch woanders, zieht
//! sein Ordner um; die beiden Listen bekommen die Pfade dieses Orts. Danach
//! vergleicht der Abgleich Datei für Datei wie immer.
//!
//! - Nur eine Seite hat den Ort geändert: Ihrer gilt.
//! - Beide verschieden: Löschen gilt vor Umbenennen, sonst der zuletzt
//!   vergebene Name.
//! - Endgültig gelöscht: Der Arbeitsbereich bleibt fort. Was ein anderes Gerät
//!   seither darin änderte, kommt zu den ersetzten Fassungen. Hat es ihn aus
//!   dem Papierkorb zurückgeholt, bleibt er.
//! - Zwei verschiedene Arbeitsbereiche wollen denselben Ordner: Der vom Server
//!   behält ihn, der andere bekommt eine Nummer.
//!
//! Eine App bis 0.5.1 nennt die Kennungen nicht. Lässt sich ein Ordner dann
//! nicht zuordnen, gilt für ihn allein der Pfad, wie bisher.

use super::*;

const PAPIERKORB: &str = crate::papierkorb::ORDNER;
/// So heißt ein Ordner nur, während zwei Arbeitsbereiche ihre Namen tauschen.
const ZWISCHENNAME: &str = "~umzug-";

/// Ordner ab dem Datenordner → Kennung des Arbeitsbereichs darin.
pub type Orte = BTreeMap<String, String>;
/// Von hier nach dort: `(alt, neu)`.
pub(super) type Umzuege = Vec<(String, String)>;

/// Der Ordner des Arbeitsbereichs, dessen Angaben in dieser Datei stehen.
pub(super) fn ort_der_angaben(rel: &str) -> Option<&str> {
    let ort = rel.strip_suffix(ARBEITSBEREICH_DATEI)?.strip_suffix('/')?;
    match ort.split('/').collect::<Vec<_>>()[..] {
        [name] => (name != PAPIERKORB).then_some(ort),
        [PAPIERKORB, _, "inhalt", _] => Some(ort),
        _ => None,
    }
}

pub(super) fn im_papierkorb(rel: &str) -> bool {
    rel.split('/').next() == Some(PAPIERKORB)
}

pub(super) fn liegt_in(rel: &str, ort: &str) -> bool {
    rel.strip_prefix(ort).is_some_and(|r| r.is_empty() || r.starts_with('/'))
}

/// Was mit einem Arbeitsbereich verschwindet: im Papierkorb das ganze Fach.
pub(super) fn mit_fach(ort: &str) -> &str {
    if im_papierkorb(ort) { ort.strip_suffix(name_von(ort)).and_then(|o| o.strip_suffix("/inhalt/")).unwrap_or(ort) } else { ort }
}

pub(super) fn name_von(ort: &str) -> &str {
    ort.rsplit('/').next().unwrap_or(ort)
}

fn gleich(a: &str, b: &str) -> bool {
    a == b || a.to_lowercase() == b.to_lowercase()
}

/// Der Pfad nach den Umzügen. Alle gelten gleichzeitig, auch bei einem Tausch.
pub(super) fn verlegt(rel: &str, umzuege: &Umzuege) -> String {
    for (alt, neu) in umzuege {
        if liegt_in(rel, alt) {
            return format!("{neu}{}", &rel[alt.len()..]);
        }
        // Der Zettel gehört zum Fach.
        if im_papierkorb(alt) && im_papierkorb(neu) && liegt_in(rel, mit_fach(alt)) {
            return format!("{}{}", mit_fach(neu), &rel[mit_fach(alt).len()..]);
        }
    }
    rel.to_string()
}

pub(super) fn verlege<T>(dateien: BTreeMap<String, T>, umzuege: &Umzuege) -> BTreeMap<String, T> {
    if umzuege.is_empty() {
        return dateien;
    }
    dateien.into_iter().map(|(rel, w)| (verlegt(&rel, umzuege), w)).collect()
}

pub(super) fn umgekehrt(umzuege: &Umzuege) -> Umzuege {
    umzuege.iter().map(|(a, b)| (b.clone(), a.clone())).collect()
}

/// Was vor dem Vergleich der Dateien feststeht.
#[derive(Debug, Clone, Default)]
pub(super) struct Ortsplan {
    /// Ordner, die hier umziehen.
    pub hier: Umzuege,
    /// Umbenennungen in der Liste des Servers und im gemeinsamen Stand.
    pub fern: Umzuege,
    pub basis: Umzuege,
    /// Wo jeder bekannte Arbeitsbereich danach liegt.
    pub orte: Orte,
    /// Dort endgültig gelöscht, hier noch da.
    pub dort_fort: Vec<String>,
    /// Hier endgültig gelöscht, dort noch da.
    pub hier_fort: Vec<String>,
}

/// Eine der drei Seiten: Kennung → Ort. Kommt eine Kennung doppelt vor, sagt
/// sie nichts über den Ort und fehlt.
fn nach_kennung(orte: &Orte, doppelte: &mut BTreeSet<String>) -> BTreeMap<String, String> {
    let mut aus: BTreeMap<String, String> = BTreeMap::new();
    for (ort, id) in orte {
        if aus.insert(id.clone(), ort.clone()).is_some() {
            doppelte.insert(id.clone());
        }
    }
    aus
}

pub(super) struct Seiten<'a> {
    pub hier: &'a Orte,
    /// Alle Ordner hier, auch solche ohne Arbeitsbereich.
    pub ordner_hier: &'a BTreeSet<String>,
    /// Hier ließen sich alle Angaben lesen.
    pub hier_klar: bool,
    pub basis: &'a Orte,
    pub fern: &'a Orte,
    /// Zu jedem Arbeitsbereich auf dem Server ist die Kennung bekannt.
    pub fern_klar: bool,
    pub zurueckgespielt: bool,
}

/// Legt für jeden Arbeitsbereich fest, wo er liegt. `neuer_dort` sagt, ob die
/// Angaben auf dem Server neuer sind als die hier.
pub(super) fn plane_orte(s: &Seiten, neuer_dort: &dyn Fn(&str, &str) -> bool) -> Ortsplan {
    let mut doppelte = BTreeSet::new();
    let [hier, basis, fern] = [s.hier, s.basis, s.fern].map(|o| nach_kennung(o, &mut doppelte));
    let mut p = Ortsplan::default();
    let alle: BTreeSet<&String> = hier.keys().chain(fern.keys()).filter(|id| !doppelte.contains(*id)).collect();
    // Kennung, Ziel, und ob es der Ort des Servers ist.
    let mut ziele: Vec<(&String, String, bool)> = Vec::new();
    for id in alle {
        let (b, l, f) = (basis.get(id), hier.get(id), fern.get(id));
        let ziel = match (l, f) {
            (Some(l), None) => (l, false),
            (None, Some(f)) => (f, true),
            (Some(l), Some(f)) if gleich(l, f) => (l, true),
            (Some(l), Some(f)) => {
                // Während eines Tauschs unterbrochen: Der Zwischenname zählt nicht.
                let nimm_fern = if l.starts_with(ZWISCHENNAME) {
                    true
                } else if s.zurueckgespielt || b.is_some_and(|b| gleich(b, f)) {
                    false
                } else if b.is_some_and(|b| gleich(b, l)) {
                    true
                } else {
                    match (im_papierkorb(l), im_papierkorb(f)) {
                        (true, true) => true,
                        // Ohne gemeinsamen Stand hat niemand nachweislich gelöscht.
                        (hier_weg, dort_weg) if hier_weg != dort_weg => dort_weg == b.is_some(),
                        _ => neuer_dort(l, f),
                    }
                };
                if nimm_fern { (f, true) } else { (l, false) }
            }
            (None, None) => continue,
        };
        ziele.push((id, ziel.0.clone(), ziel.1));
    }
    // Der Ort des Servers hat Vorrang vor einem gleichnamigen Ordner hier.
    let mut belegt: BTreeSet<String> = ziele.iter().filter(|z| z.2).map(|z| z.1.to_lowercase()).collect();
    belegt.extend(s.fern.iter().filter(|(_, id)| doppelte.contains(*id)).map(|(o, _)| o.to_lowercase()));
    for (id, ziel, vom_server) in &mut ziele {
        let von_selbst = ziel.starts_with(ZWISCHENNAME);
        if *vom_server || !von_selbst && belegt.insert(ziel.to_lowercase()) {
            continue;
        }
        let stamm = if von_selbst { basis.get(*id).map_or("Arbeitsbereich", |b| name_von(b)).to_string() } else { ziel.clone() };
        let frei = |o: &str| {
            let klein = o.to_lowercase();
            !belegt.contains(&klein) && !s.fern.keys().any(|f| f.to_lowercase() == klein) && !s.ordner_hier.iter().any(|h| h.to_lowercase() == klein)
        };
        let neu = std::iter::once(stamm.clone()).chain((2..).map(|n| format!("{stamm} ({n})"))).find(|o| frei(o)).unwrap_or(stamm);
        belegt.insert(neu.to_lowercase());
        *ziel = neu;
    }
    for (id, ziel, _) in ziele {
        let (b, l, f) = (basis.get(id), hier.get(id), fern.get(id));
        let mut haenge_basis_um = b.is_some();
        match (l, f, b) {
            (None, Some(f), Some(b)) => {
                if im_papierkorb(b) && !im_papierkorb(f) || !s.hier_klar {
                    // Dort aus dem Papierkorb geholt: Er kommt wieder.
                    haenge_basis_um = false;
                } else {
                    p.hier_fort.push(ziel.clone());
                }
            }
            (Some(l), None, Some(b)) => {
                if im_papierkorb(b) && !im_papierkorb(l) || !s.fern_klar || s.zurueckgespielt {
                    haenge_basis_um = false;
                } else {
                    p.dort_fort.push(ziel.clone());
                }
            }
            _ => {}
        }
        let merke = |von: Option<&String>, liste: &mut Umzuege| {
            if let Some(von) = von.filter(|v| **v != ziel) {
                liste.push((von.clone(), ziel.clone()));
            }
        };
        // Nur anders geschrieben ist kein Umzug; das gleicht `Ordnernamen` an.
        merke(l.filter(|l| !gleich(l, &ziel)), &mut p.hier);
        merke(f.filter(|f| !gleich(f, &ziel)), &mut p.fern);
        merke(b.filter(|b| haenge_basis_um && !gleich(b, &ziel)), &mut p.basis);
        p.orte.insert(ziel, id.clone());
    }
    p
}

impl Datenordner {
    /// Welcher Ordner hier zu welchem Arbeitsbereich gehört, auch im
    /// Papierkorb. Dazu alle Ordner, und ob sich alle Angaben lesen ließen.
    pub(super) fn orte_hier(&self) -> Ergebnis<(Orte, BTreeSet<String>, bool)> {
        let unterordner = |o: &str| -> Ergebnis<Vec<String>> {
            let pfad = self.wurzel.join(o);
            if !pfad.is_dir() {
                return Ok(Vec::new());
            }
            let l = std::fs::read_dir(&pfad).map_err(Fehler::datei(&pfad))?;
            Ok(l.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).map(|n| if o.is_empty() { n } else { format!("{o}/{n}") }).collect())
        };
        let oben = unterordner("")?;
        let mut kandidaten: Vec<String> = oben.iter().filter(|o| *o != PAPIERKORB).cloned().collect();
        for fach in unterordner(PAPIERKORB)? {
            kandidaten.extend(unterordner(&format!("{fach}/inhalt"))?);
        }
        let (mut orte, mut klar) = (Orte::new(), true);
        for ort in kandidaten {
            let datei = self.wurzel.join(&ort).join(ARBEITSBEREICH_DATEI);
            if !datei.is_file() {
                continue;
            }
            let id = ablage::lies_text(&datei).ok().and_then(|t| toml::from_str::<toml::Table>(&t).ok()).and_then(|t| t.get("id")?.as_str().and_then(|i| Kennung::parse(i).ok()));
            match id {
                Some(id) => drop(orte.insert(ort, id.to_string())),
                None => klar = false,
            }
        }
        Ok((orte, oben.into_iter().collect(), klar))
    }

    /// Lässt die Ordner hier umziehen. Tauschen zwei ihre Namen, geht einer
    /// über einen Zwischennamen; reißt es dabei ab, geht es beim nächsten
    /// Abgleich dort weiter.
    pub(super) fn ziehe_ordner_um(&self, umzuege: &Umzuege) -> Ergebnis<()> {
        let mut offen = umzuege.clone();
        while !offen.is_empty() {
            let frei = offen.iter().position(|(_, neu)| !offen.iter().any(|(alt, _)| gleich(alt, neu)));
            let (alt, neu) = match frei {
                Some(i) => offen.remove(i),
                None => {
                    let zwischen = format!("{ZWISCHENNAME}{}", crate::kennung::AbsatzId::neu());
                    let alt = std::mem::replace(&mut offen[0].0, zwischen.clone());
                    (alt, zwischen)
                }
            };
            let (von, nach) = (self.wurzel.join(&alt), self.wurzel.join(&neu));
            raeume_leeren_ordner(&nach);
            if nach.exists() {
                // Ein Ordner ohne Arbeitsbereich steht im Weg: Er behält alles, nur nicht den Namen.
                let platz = crate::dateiname::freier_pfad(nach.parent().unwrap_or(&self.wurzel), name_von(&neu), "");
                ablage::benenne_um(&nach, &platz).map_err(Fehler::datei(&nach))?;
            }
            if let Some(eltern) = nach.parent() {
                crate::platte::create_dir_all(eltern).map_err(Fehler::datei(eltern))?;
            }
            ablage::benenne_um(&von, &nach).map_err(Fehler::datei(&von))?;
            self.verlege_spuren(&alt, &neu);
            if im_papierkorb(&alt) {
                // Vom alten Fach bliebe nur der Zettel.
                let _ = crate::platte::remove_dir_all(self.wurzel.join(mit_fach(&alt)));
            }
        }
        Ok(())
    }

    /// Ein Arbeitsbereich ist umgezogen: Wartende und ersetzte Fassungen und
    /// die Liste der bekannten Dateien ziehen mit. Es geht um Bequemlichkeit,
    /// nicht um Inhalte; ein Fehler hält deshalb nichts auf.
    pub(crate) fn verlege_spuren(&self, alt: &str, neu: &str) {
        if alt == neu || !self.wurzel.join(ORDNER).is_dir() {
            return;
        }
        let u = vec![(alt.to_string(), neu.to_string())];
        if let Ok(mut l) = self.lies_geraete_sicher::<Vec<Konflikt>>(KONFLIKTE)
            && l.iter().any(|k| liegt_in(&k.pfad, alt))
        {
            l.iter_mut().for_each(|k| k.pfad = verlegt(&k.pfad, &u));
            let _ = self.schreibe_geraete(KONFLIKTE, &l);
        }
        if let Ok(mut l) = self.lies_geraete_sicher::<Vec<Ersetzt>>(ERSETZT_LISTE)
            && l.iter().any(|e| liegt_in(&e.pfad, alt))
        {
            l.iter_mut().for_each(|e| e.pfad = verlegt(&e.pfad, &u));
            let _ = self.schreibe_geraete(ERSETZT_LISTE, &l);
        }
        let index: Index = self.lies_geraete(INDEX);
        if !index.dateien.is_empty() {
            let _ = self.schreibe_geraete(INDEX, &Index { dateien: verlege(index.dateien, &u) });
        }
    }

    /// Ein Arbeitsbereich verschwindet endgültig: Fassungen, die in ihm noch
    /// auf eine Wahl warteten, kommen zu den ersetzten.
    pub(crate) fn sichere_wartende(&self, ort: &str, zeit: u64) -> Ergebnis<usize> {
        if !self.wurzel.join(ORDNER).is_dir() {
            return Ok(0);
        }
        let alle: Vec<Konflikt> = self.lies_geraete_sicher(KONFLIKTE)?;
        let (fort, bleiben): (Vec<Konflikt>, Vec<Konflikt>) = alle.into_iter().partition(|k| liegt_in(&k.pfad, ort));
        if fort.is_empty() {
            return Ok(0);
        }
        for k in &fort {
            self.lege_beiseite(format!("{}-w", k.id), &k.pfad, k.fern.as_bytes(), zeit, false)?;
        }
        self.schreibe_geraete(KONFLIKTE, &bleiben)?;
        Ok(fort.len())
    }

    /// Dort endgültig gelöscht: Der Ordner verschwindet auch hier. Was hier
    /// seit dem letzten Abgleich entstand oder anders ist, wird vorher
    /// beiseitegelegt. In einem Zug, damit nichts dazwischenkommt.
    pub(super) fn raeume_bereich(&self, r: &Raeumung, zeit: u64, a: &mut Angewandt, neue_id: &mut dyn FnMut() -> String) -> Ergebnis<()> {
        let fach = mit_fach(&r.ort);
        let ordner = self.wurzel.join(fach);
        a.ersetzt += self.sichere_wartende(fach, zeit)?;
        for d in archiv::sammle(&ordner, &|_| false)? {
            let rel = format!("{fach}/{}", d.rel);
            if gehoert_dazu(&rel) && !r.bekannt.get(&rel).is_some_and(|s| *s == (d.groesse, zeit_ns(d.geaendert))) && !gehoert_zum_fach(&rel) {
                self.lege_beiseite(neue_id(), &rel, &ablage::lies_bytes(&d.pfad)?, zeit, true)?;
                a.ersetzt += 1;
            }
            a.geloescht.push(rel);
        }
        ablage::vermerke_aenderung();
        if ordner.is_dir() {
            crate::platte::remove_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        }
        Ok(())
    }

    /// Nach dem Löschen einer Datei: Ein leeres Fach im Papierkorb soll dort
    /// nicht als beschädigter Eintrag stehen.
    pub(super) fn raeume_leeres_fach(&self, rel: &str) {
        let teile: Vec<&str> = rel.split('/').collect();
        if let Some(i) = teile.iter().position(|t| *t == PAPIERKORB).filter(|i| i + 2 < teile.len()) {
            raeume_leeren_ordner(&self.wurzel.join(teile[..i + 2].join("/")));
        }
    }
}

/// Zettel und Angaben sagen ohne ihren Arbeitsbereich nichts mehr.
pub(super) fn gehoert_zum_fach(rel: &str) -> bool {
    ort_der_angaben(rel).is_some() || im_papierkorb(rel) && rel.split('/').count() == 3
}

/// Ein Arbeitsbereich, den ein anderes Gerät endgültig gelöscht hat.
#[derive(Debug, Clone, Default)]
pub(super) struct Raeumung {
    pub ort: String,
    /// Dateien, die der gemeinsame Stand genauso kennt.
    pub bekannt: BTreeMap<String, Dateistand>,
}

/// Entfernt einen Ordner, in dem keine einzige Datei liegt.
pub(crate) fn raeume_leeren_ordner(pfad: &Path) {
    fn leer(o: &Path) -> bool {
        std::fs::read_dir(o).is_ok_and(|mut l| l.all(|e| e.is_ok_and(|e| e.file_type().is_ok_and(|t| t.is_dir()) && leer(&e.path()))))
    }
    if pfad.is_dir() && leer(pfad) {
        let _ = crate::platte::remove_dir_all(pfad);
    }
}
