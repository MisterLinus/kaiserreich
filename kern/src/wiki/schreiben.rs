//! Artikel schreiben: anlegen, als Entwurf zum Bearbeiten lesen, speichern,
//! umbenennen und in eine andere Kategorie schieben.
//!
//! Der Editor bekommt einen [`Entwurf`]: die Angaben des Kopfes in einfacher
//! Form und den Text als Absätze mit ihren festen IDs. Beim Speichern wird
//! der Entwurf in die Datei zurückgeschrieben. Alles, was der Entwurf nicht
//! kennt (Herkunft, Beziehungen, unbekannte Angaben), bleibt unverändert.
//! Hat sich die Datei seit dem Lesen geändert, wird nicht überschrieben.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::verzeichnis::Verzeichnis;
use super::suche::Filterwert;
use super::{Wiki, wert_texte, zufallszahl};
use crate::artikel::kopf::{Angabe, Feld, Wert};
use crate::artikel::text::{self, Absatz};
use crate::artikel::Artikel;
use crate::aufbau::{Aufbau, Feldart};
use crate::dateiname::{dateiname, freier_pfad};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::sicht::{Freigabe, Sicht};
use crate::zeit::{Weltdatum, Zeitraum};

/// Schlüssel im Kopf für die Karten, die unter einem Artikel stehen. Fehlt
/// er, gelten die Karten aus Kanka.
pub use crate::artikel::KARTEN;

// ---------- Der Entwurf ----------

/// Ein Wert eines Feldes, wie ihn das Formular zeigt.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Werteingabe {
    pub wert: String,
    pub rolle: Option<String>,
    pub von: Option<String>,
    pub bis: Option<String>,
    /// Eine Mitgliedschaft, die vorbei ist (0.4.8).
    pub ehemalig: bool,
    pub nur_spielleitung: bool,
    /// Spieler und Gruppen, die den geheimen Wert trotzdem sehen (Schritt 9).
    pub freigabe: Option<Freigabe>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Feldeingabe {
    pub kennung: String,
    pub werte: Vec<Werteingabe>,
}

/// Ein Absatz im Editor. Neue Absätze haben noch keine ID.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Absatzeingabe {
    pub id: Option<String>,
    pub text: String,
    pub nur_spielleitung: bool,
    /// Spieler und Gruppen, die den geheimen Absatz trotzdem sehen.
    pub freigabe: Option<Freigabe>,
    /// Hier beginnt ein Beitrag.
    pub beitrag: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entwurf {
    pub kennung: String,
    /// Fingerabdruck des Dateiinhalts, als der Entwurf gelesen wurde.
    /// Hat sich die Datei seither geändert, passt er nicht mehr.
    pub basis: String,
    pub titel: String,
    pub typ: String,
    #[serde(default)]
    pub unter: Option<String>,
    #[serde(default)]
    pub uebergeordnet: Option<String>,
    #[serde(default)]
    pub nur_spielleitung: bool,
    /// Spieler und Gruppen, die den geheimen Artikel trotzdem sehen.
    #[serde(default)]
    pub freigabe: Option<Freigabe>,
    #[serde(default)]
    pub stand: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Weitere Namen (Beiname, Kurzform).
    #[serde(default)]
    pub weitere_namen: Vec<String>,
    /// Die Schlagworte; nur festgeschriebene werden so gespeichert, sonst
    /// schlägt das Skript beim Speichern neue vor.
    #[serde(default)]
    pub schlagworte: Vec<String>,
    #[serde(default)]
    pub schlagworte_fest: bool,
    /// Ein durchgehender Block statt einzelner Absätze (0.6.5).
    #[serde(default)]
    pub fliesstext: bool,
    /// Familien und Organisationen: die Mitglieder unten nicht zeigen.
    #[serde(default)]
    pub mitglieder_verbergen: bool,
    /// Gilt in jedem Weltjahr.
    #[serde(default)]
    pub zeitlos: bool,
    #[serde(default)]
    pub bild: Option<String>,
    /// Der Bildausschnitt. Er gilt beim Speichern nur mit `bildmitte_neu`:
    /// Ein älterer Entwurf ohne diese Angabe löscht ihn sonst.
    #[serde(default)]
    pub bildmitte: Option<super::verzeichnis::Bildmitte>,
    #[serde(default)]
    pub bildmitte_neu: bool,
    /// Beginn und Ende, wie sie eingegeben werden, etwa „3.7.200 v.d.g.K“.
    #[serde(default)]
    pub von: Option<String>,
    #[serde(default)]
    pub bis: Option<String>,
    #[serde(default)]
    pub kalender: Option<String>,
    #[serde(default)]
    pub felder: Vec<Feldeingabe>,
    #[serde(default)]
    pub absaetze: Vec<Absatzeingabe>,
    /// Der ganze Text als Markdown aus der Quelltext-Ansicht. Ist er gesetzt,
    /// ersetzt er `absaetze`; die IDs werden den Absätzen zugeordnet, die
    /// gleich geblieben sind oder an ihrer Stelle stehen.
    #[serde(default)]
    pub quelltext: Option<String>,
    /// Texte, die seit dem Öffnen des Editors geheim waren, auch wenn sie
    /// gerade nicht im Artikel stehen. Nur zusammen mit `quelltext`: Taucht
    /// einer davon wieder auf, bleibt er geheim.
    #[serde(default)]
    pub geheime_texte: Vec<String>,
    /// Die Absätze, aus denen der Quelltext entstand (0.6.10). Der Entwurf
    /// kann neue Schlösser und Beiträge haben, die noch nicht in der Datei
    /// stehen. Nur zusammen mit `quelltext`; ohne sie gilt die Datei.
    #[serde(default)]
    pub vor_quelltext: Option<Vec<Absatzeingabe>>,
    /// Kennungen der Karten unter dem Artikel.
    #[serde(default)]
    pub karten: Vec<String>,
    /// Titel der Artikel, auf die der Entwurf zeigt (Oberartikel, Karten,
    /// Kalender, Verweis-Felder), damit das Formular Namen statt Kennungen
    /// zeigt. Nur zur Anzeige, beim Speichern ohne Bedeutung.
    #[serde(default)]
    pub namen: BTreeMap<String, String>,
}

/// Ein Feld im Kopf-Formular, mit den Werten, die es schon gibt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Formularfeld {
    pub kennung: String,
    pub name: String,
    pub art: Feldart,
    pub optionen: Vec<String>,
    /// Bei Verweisen die Kategorien, auf die das Feld zeigen darf.
    pub ziel: Vec<String>,
    pub mehrfach: bool,
    pub mit_zeit: bool,
    pub mit_rolle: bool,
    /// Neue Werte sind zuerst nur für die Spielleitung.
    pub geheim: bool,
    /// Vorhandene Werte zum Vorschlagen, die häufigsten zuerst.
    pub vorschlaege: Vec<Filterwert>,
}

/// Was nach dem Speichern gilt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gespeichert {
    pub kennung: String,
    /// Neue Basis für das nächste Speichern.
    pub basis: String,
    /// Die Datei hat einen neuen Namen oder Ordner bekommen.
    pub verschoben: bool,
    /// Je Absatz des Entwurfs die ID, die er jetzt hat (in der
    /// Quelltext-Ansicht leer). So behält ein neuer Absatz beim nächsten
    /// Speichern seine ID.
    pub ids: Vec<Option<String>>,
    /// Die Texte der Absätze, die nur für die Spielleitung sind. Die
    /// Quelltext-Ansicht zeigt sie an, denn dort gibt es kein Schloss.
    pub geheime_texte: Vec<String>,
    /// Die Schlagworte nach dem Speichern.
    pub schlagworte: Vec<String>,
}

/// Was das Kopf-Formular zu einer Kategorie braucht.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Formular {
    pub felder: Vec<Formularfeld>,
    /// Die Bearbeitungsstände aus dem Aufbau, der neueste zuletzt.
    pub staende: Vec<String>,
}

/// Ein Datum so, wie man es eintippt: „34.7.1215“ oder „200 v.d.g.K“.
pub fn datum_als_eingabe(d: &Weltdatum) -> String {
    let jahr = match (d.jahr < 0, d.epoche) {
        (true, _) => format!("{} v.d.g.K", d.jahr.unsigned_abs()),
        (false, Some(e)) => format!("{} {e}E", d.jahr),
        (false, None) => d.jahr.to_string(),
    };
    match (d.tag, d.monat) {
        (Some(t), Some(m)) => format!("{t}.{m}.{jahr}"),
        (None, Some(m)) => format!("{m}.{jahr}"),
        _ => jahr,
    }
}

/// Fingerabdruck des Inhalts einer Artikeldatei, entschlüsselt.
pub(crate) fn basis_von(datei: &Path) -> Ergebnis<String> {
    Ok(format!("{:016x}", crate::archiv::pruefwert(&crate::ablage::lies_bytes(datei)?)))
}

/// Der Fingerabdruck der Datei eines Artikels, wie er gerade ist. `None`,
/// wenn es ihn nicht mehr gibt. Damit merkt der Editor, dass ein anderes
/// Gerät inzwischen eine neue Fassung gebracht hat (0.4.3).
pub fn aktuelle_basis(verzeichnis: &Verzeichnis, kennung: &str) -> Ergebnis<Option<String>> {
    match verzeichnis.datei(&Kennung::parse(kennung)?) {
        Some(datei) if datei.is_file() => basis_von(&datei).map(Some),
        _ => Ok(None),
    }
}

/// Titel, Absätze und wo Beiträge beginnen: was „Kürzlich geändert“ zählt.
fn inhalt_von(a: &Artikel) -> (String, Vec<String>, Vec<bool>) {
    let beitrag = |x: &Absatz| x.id.as_ref().and_then(|i| a.kopf.absaetze.get(i)).is_some_and(|g| g.beitrag);
    (a.kopf.titel.clone(), a.absaetze.iter().map(|x| x.text.trim().to_string()).collect(), a.absaetze.iter().map(beitrag).collect())
}

/// Ein Wert so, wie er im Editor als Text erscheint.
fn wert_text(w: &Wert) -> String {
    super::wert_texte(w).join(", ")
}

fn ist_geheim(sicht: Option<&Sicht>) -> bool {
    sicht.is_some_and(|s| *s != Sicht::Alle)
}

impl Wiki<'_> {
    /// Liest einen Artikel als Entwurf für den Editor.
    pub fn entwurf(&self, kennung: &str) -> Ergebnis<Entwurf> {
        let kennung = Kennung::parse(kennung)?;
        let artikel = self.verzeichnis.lies(&kennung)?;
        let basis = basis_von(&self.verzeichnis.datei(&kennung).ok_or_else(|| Fehler::ArtikelFehlt(kennung.to_string()))?)?;
        self.als_entwurf(&artikel, basis)
    }

    fn als_entwurf(&self, artikel: &Artikel, basis: String) -> Ergebnis<Entwurf> {
        let k = &artikel.kopf;
        let defs = self.aufbau.kategorie(&k.typ).map(|c| c.felder.as_slice()).unwrap_or(&[]);
        let mut felder: Vec<Feldeingabe> = defs.iter().map(|d| Feldeingabe { kennung: d.kennung.clone(), werte: Vec::new() }).collect();
        for (name, feld) in &k.felder {
            let werte: Vec<Werteingabe> = match feld {
                Feld::Einfach(w) => wert_texte(w).into_iter().map(|wert| Werteingabe { wert, ..Default::default() }).collect(),
                Feld::Angaben(liste) => liste
                    .iter()
                    .flat_map(|a| {
                        wert_texte(&a.wert).into_iter().map(move |wert| Werteingabe {
                            wert,
                            rolle: a.rolle.clone(),
                            von: a.zeit.as_ref().and_then(|z| z.von.as_ref()).map(datum_als_eingabe),
                            bis: a.zeit.as_ref().and_then(|z| z.bis.as_ref()).map(datum_als_eingabe),
                            ehemalig: a.ehemalig,
                            nur_spielleitung: ist_geheim(a.sicht.as_ref()),
                            freigabe: a.sicht.as_ref().and_then(Sicht::freigabe),
                        })
                    })
                    .collect(),
            };
            match felder.iter_mut().find(|f| f.kennung == *name) {
                Some(f) => f.werte = werte,
                None => felder.push(Feldeingabe { kennung: name.clone(), werte }),
            }
        }
        let absaetze = artikel
            .absaetze
            .iter()
            .map(|a| Absatzeingabe {
                id: a.id.as_ref().map(|i| i.to_string()),
                text: a.text.clone(),
                nur_spielleitung: ist_geheim(a.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.sicht.as_ref())),
                freigabe: a.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).and_then(Sicht::freigabe),
                beitrag: a.id.as_ref().and_then(|id| k.absaetze.get(id)).is_some_and(|x| x.beitrag),
            })
            .collect();
        let mut namen = BTreeMap::new();
        let karten: Vec<String> = self.karten(artikel).into_iter().map(|k| k.kennung).collect();
        let verweise = defs.iter().filter(|d| d.art == Feldart::Verweis).flat_map(|d| felder.iter().filter(move |f| f.kennung == d.kennung)).flat_map(|f| f.werte.iter().map(|w| w.wert.clone()));
        let kalender = k.zeit.as_ref().and_then(|z| z.kalender.as_ref()).map(|z| z.als_str().to_string());
        for kennung in k.uebergeordnet.iter().map(|u| u.als_str().to_string()).chain(karten.iter().cloned()).chain(kalender).chain(verweise.collect::<Vec<_>>()) {
            if let Some(e) = self.verzeichnis.finde_str(&kennung) {
                namen.insert(kennung, e.titel.clone());
            }
        }
        Ok(Entwurf {
            kennung: k.id.als_str().to_string(),
            basis,
            titel: k.titel.clone(),
            typ: k.typ.clone(),
            unter: k.unter.clone(),
            uebergeordnet: k.uebergeordnet.as_ref().map(|u| u.als_str().to_string()),
            nur_spielleitung: k.sicht != Sicht::Alle,
            freigabe: k.sicht.freigabe(),
            stand: k.stand.clone(),
            tags: k.tags.clone(),
            weitere_namen: k.namen.clone(),
            schlagworte: k.schlagworte.clone(),
            schlagworte_fest: k.schlagworte_fest,
            fliesstext: k.fliesstext,
            mitglieder_verbergen: k.mitglieder_verbergen,
            zeitlos: k.zeitlos,
            bild: k.bild.clone(),
            bildmitte: super::verzeichnis::bildmitte(&artikel),
            bildmitte_neu: false,
            von: k.zeit.as_ref().and_then(|z| z.von.as_ref()).map(datum_als_eingabe),
            bis: k.zeit.as_ref().and_then(|z| z.bis.as_ref()).map(datum_als_eingabe),
            kalender: k.zeit.as_ref().and_then(|z| z.kalender.as_ref()).map(|z| z.als_str().to_string()),
            felder,
            absaetze,
            quelltext: None,
            geheime_texte: Vec::new(),
            vor_quelltext: None,
            karten,
            namen,
        })
    }

    /// Die Felder einer Kategorie für das Kopf-Formular.
    pub fn formular(&self, typ: &str) -> Formular {
        Formular { felder: self.formularfelder(typ), staende: self.aufbau.staende.clone() }
    }

    fn formularfelder(&self, typ: &str) -> Vec<Formularfeld> {
        let Some(kat) = self.aufbau.kategorie(typ) else {
            return Vec::new();
        };
        let mut vorhanden = self.suchfilter(Some(typ)).felder;
        kat.felder
            .iter()
            .map(|d| {
                let mut vorschlaege = vorhanden.iter_mut().find(|f| f.kennung == d.kennung).map(|f| std::mem::take(&mut f.werte)).unwrap_or_default();
                vorschlaege.sort_by_key(|v| std::cmp::Reverse(v.anzahl));
                Formularfeld {
                    kennung: d.kennung.clone(),
                    name: d.name.clone(),
                    art: d.art,
                    optionen: d.optionen.clone(),
                    ziel: d.ziel.clone(),
                    mehrfach: d.mehrfach,
                    mit_zeit: d.mit_zeit,
                    mit_rolle: d.mit_rolle,
                    geheim: d.geheim,
                    vorschlaege,
                }
            })
            .collect()
    }

    /// Ein zufälliger Tag im Jahr `jahr` nach den Monaten des Kalenders.
    /// Mit `nicht_vor` liegt er nie davor (für den Tod nach der Geburt), mit
    /// `nicht_nach` nie danach (für die Geburt vor einem bekannten Tod).
    pub fn zufallsdatum(&self, kalender: &str, jahr: Weltdatum, nicht_vor: Option<Weltdatum>, nicht_nach: Option<Weltdatum>) -> Ergebnis<Weltdatum> {
        let kennung = Kennung::parse(kalender)?;
        let kal = self.kalender_von(Some(&kennung), None).ok_or_else(|| Fehler::Kalender("Dieser Artikel ist kein Kalender.".into()))?;
        let nicht_vor = nicht_vor.and_then(|d| kal.spanne(&d).ok()).map(|(a, _)| a);
        let nicht_nach = nicht_nach.and_then(|d| kal.spanne(&d).ok()).map(|(_, e)| e);
        kal.zufallstag(&jahr, nicht_vor, nicht_nach, zufallszahl()).map_err(Fehler::Kalender)
    }
}

// ---------- Speichern ----------

/// Wo ein Artikel seiner Kategorie, Unter-Kategorie und seinem Titel nach liegt.
fn ordner_fuer(artikel_ordner: &Path, aufbau: &Aufbau, typ: &str, unter: Option<&str>) -> PathBuf {
    let name = aufbau.kategorie(typ).map_or_else(|| typ.to_string(), |k| k.name.clone());
    let mut ordner = artikel_ordner.join(dateiname(&name));
    if let Some(u) = unter.filter(|u| !u.trim().is_empty()) {
        ordner.push(dateiname(u));
    }
    ordner
}

fn text_oder_zahl(art: Option<Feldart>, wert: &str) -> Wert {
    let wert = wert.trim();
    if art == Some(Feldart::Zahl) {
        if let Ok(z) = wert.parse::<i64>() {
            return Wert::Ganzzahl(z);
        }
        if let Ok(z) = wert.replace(',', ".").parse::<f64>() {
            return Wert::Zahl(z);
        }
    }
    Wert::Text(wert.to_string())
}

/// Die Wortpaare eines Textes; ein einzelnes Wort zählt für sich.
pub(crate) fn wortpaare(text: &str) -> BTreeSet<String> {
    let worte: Vec<String> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    if worte.len() == 1 { worte.into_iter().collect() } else { worte.windows(2).map(|p| p.join(" ")).collect() }
}

/// Welcher Teil von `a` auch in `b` steckt, von 0 bis 1.
fn anteil(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    if a.is_empty() { 0.0 } else { a.intersection(b).count() as f64 / a.len() as f64 }
}

/// Steckt der eine Text wenigstens zur Hälfte im anderen?
pub(crate) fn verwandt(a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
    anteil(a, b) >= 0.5 || anteil(b, a) >= 0.5
}

/// Welche Texte aus der Quelltext-Ansicht geheim bleiben müssen: alles, was
/// einem geheimen Text gleicht, ein Stück davon ist oder ihn enthält. Was
/// vorher schon offen dastand, bleibt offen.
pub(crate) fn bleibt_geheim(teile: &[String], offene: &[&str], geheime: &[&str]) -> Vec<bool> {
    let offene_paare: Vec<_> = offene.iter().map(|t| wortpaare(t)).collect();
    let geheime_paare: Vec<_> = geheime.iter().map(|t| wortpaare(t)).filter(|p| !offene_paare.iter().any(|o| verwandt(p, o))).collect();
    teile
        .iter()
        .map(|t| {
            let t = t.trim();
            if offene.iter().any(|o| o.trim() == t) {
                return false;
            }
            if geheime.iter().any(|g| g.trim() == t) {
                return true;
            }
            let p = wortpaare(t);
            geheime_paare.iter().any(|g| verwandt(&p, g))
        })
        .collect()
}

/// Ordnet neuen Absätzen die IDs alter zu: Gleicher Text behält seine ID,
/// auch wenn er an anderer Stelle steht, ein ähnlicher die des ähnlichsten,
/// und sonst ein geänderter Absatz die ID des alten an derselben Stelle.
pub fn ordne_ids(alt: &[Absatz], neu: &[String]) -> Vec<Option<AbsatzId>> {
    let (n, m) = (alt.len(), neu.len());
    // Längste gemeinsame Folge gleicher Texte.
    let mut l = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            l[i][j] = if alt[i].text.trim() == neu[j].trim() { l[i + 1][j + 1] + 1 } else { l[i + 1][j].max(l[i][j + 1]) };
        }
    }
    // Je neuem Absatz der alte, zu dem er gehört.
    let mut zu: Vec<Option<usize>> = vec![None; m];
    let (mut i, mut j) = (0, 0);
    // Die Lücken zwischen den gleich gebliebenen Absätzen.
    let mut luecken: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    let (mut frei_alt, mut frei_neu) = (Vec::new(), Vec::new());
    while i < n && j < m {
        if alt[i].text.trim() == neu[j].trim() {
            luecken.push((std::mem::take(&mut frei_alt), std::mem::take(&mut frei_neu)));
            zu[j] = Some(i);
            i += 1;
            j += 1;
        } else if l[i + 1][j] >= l[i][j + 1] {
            frei_alt.push(i);
            i += 1;
        } else {
            frei_neu.push(j);
            j += 1;
        }
    }
    frei_alt.extend(i..n);
    frei_neu.extend(j..m);
    luecken.push((frei_alt, frei_neu));
    let mut vergeben: BTreeSet<usize> = zu.iter().flatten().copied().collect();
    // Verschoben: derselbe Text an anderer Stelle.
    for b in 0..m {
        if zu[b].is_none()
            && let Some(a) = (0..n).find(|a| !vergeben.contains(a) && alt[*a].text.trim() == neu[b].trim())
        {
            zu[b] = Some(a);
            vergeben.insert(a);
        }
    }
    // Verschoben und geändert: das ähnlichste Paar zuerst.
    let mut paare: Vec<(f64, usize, usize)> = Vec::new();
    for b in (0..m).filter(|b| zu[*b].is_none()) {
        let p = wortpaare(&neu[b]);
        for a in (0..n).filter(|a| !vergeben.contains(a)) {
            let q = wortpaare(&alt[a].text);
            let naehe = anteil(&p, &q).min(anteil(&q, &p));
            if naehe >= 0.5 {
                paare.push((naehe, a, b));
            }
        }
    }
    paare.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    for (_, a, b) in paare {
        if zu[b].is_none() && vergeben.insert(a) {
            zu[b] = Some(a);
        }
    }
    // Der Rest nach der Stelle.
    for (alte, neue) in luecken {
        let frei: Vec<usize> = alte.into_iter().filter(|a| !vergeben.contains(a)).collect();
        for (a, b) in frei.into_iter().zip(neue.into_iter().filter(|b| zu[*b].is_none()).collect::<Vec<_>>()) {
            zu[b] = Some(a);
            vergeben.insert(a);
        }
    }
    zu.into_iter().map(|a| a.and_then(|a| alt[a].id.clone())).collect()
}

impl Wiki<'_> {
    /// Schreibt einen Entwurf in seine Datei. Ändern sich Titel, Kategorie oder
    /// Unter-Kategorie, zieht die Datei an ihren neuen Platz um.
    pub fn speichere(&self, entwurf: &Entwurf, erzwingen: bool) -> Ergebnis<Gespeichert> {
        speichere(self, entwurf, erzwingen)
    }

    /// Rechnet einen Entwurf durch wie beim Speichern, schreibt aber nichts
    /// (0.6.10). So wechselt der Editor zwischen Absätzen und Quelltext,
    /// ohne dass etwas vor „Fertig“ im Artikel steht.
    pub fn probiere(&self, entwurf: &Entwurf) -> Ergebnis<Entwurf> {
        let gebaut = baue(self, entwurf)?;
        self.als_entwurf(&gebaut.artikel, entwurf.basis.clone())
    }
}

/// Ein Artikel, wie ihn ein Entwurf ergibt, noch nicht geschrieben.
struct Gebaut {
    artikel: Artikel,
    datei: PathBuf,
    verschoben: bool,
    /// Je Block des Entwurfs: an welcher Stelle sein erster Absatz steht.
    erste: Vec<(usize, usize)>,
}

fn speichere(wiki: &Wiki, entwurf: &Entwurf, erzwingen: bool) -> Ergebnis<Gespeichert> {
    let (verzeichnis, aufbau) = (wiki.verzeichnis, wiki.aufbau);
    let kennung = Kennung::parse(&entwurf.kennung)?;
    let datei = verzeichnis.datei(&kennung).ok_or_else(|| Fehler::ArtikelFehlt(entwurf.kennung.clone()))?;
    // Verglichen wird der Inhalt, nicht die Uhrzeit: Zwei Änderungen in
    // derselben Sekunde oder eine von außen mit alter Zeit fallen so auf.
    if !erzwingen && basis_von(&datei)? != entwurf.basis {
        let titel = Artikel::lies_datei(&datei).map(|a| a.kopf.titel).unwrap_or_else(|_| entwurf.titel.clone());
        return Err(Fehler::ArtikelGeaendert(titel));
    }
    let Gebaut { mut artikel, datei, verschoben, erste } = baue(wiki, entwurf)?;
    let neue_datei = speichere_am_platz(verzeichnis.ordner(), aufbau, &mut artikel, &datei, verschoben)?;
    let mut ids = vec![None; if entwurf.quelltext.is_some() { 0 } else { entwurf.absaetze.len() }];
    for (block, stelle) in erste {
        ids[block] = artikel.absaetze[stelle].id.as_ref().map(|i| i.to_string());
    }
    let geheime_texte = artikel
        .absaetze
        .iter()
        .filter(|a| a.id.as_ref().and_then(|i| artikel.kopf.absaetze.get(i)).is_some_and(|x| ist_geheim(x.sicht.as_ref())))
        .map(|a| a.text.clone())
        .collect();
    Ok(Gespeichert { kennung: entwurf.kennung.clone(), basis: basis_von(&neue_datei)?, verschoben, ids, geheime_texte, schlagworte: artikel.kopf.schlagworte.clone() })
}

fn baue(wiki: &Wiki, entwurf: &Entwurf) -> Ergebnis<Gebaut> {
    let (verzeichnis, aufbau) = (wiki.verzeichnis, wiki.aufbau);
    let kennung = Kennung::parse(&entwurf.kennung)?;
    let datei = verzeichnis.datei(&kennung).ok_or_else(|| Fehler::ArtikelFehlt(entwurf.kennung.clone()))?;
    let mut artikel = Artikel::lies_datei(&datei)?;
    let bisherige_karten: Vec<String> = wiki.karten(&artikel).into_iter().map(|k| k.kennung).collect();
    // Was als Inhalt zählt: Titel, Text und Beiträge.
    let inhalt_vorher = inhalt_von(&artikel);
    let titel = entwurf.titel.split_whitespace().collect::<Vec<_>>().join(" ");
    if titel.is_empty() {
        return Err(Fehler::NameLeer);
    }
    let k = &mut artikel.kopf;
    let alter_ort = (k.titel.clone(), k.typ.clone(), k.unter.clone());
    k.titel = titel;
    k.typ = entwurf.typ.clone();
    k.unter = entwurf.unter.clone().filter(|u| !u.trim().is_empty());
    k.uebergeordnet = match entwurf.uebergeordnet.as_deref().filter(|u| !u.trim().is_empty()) {
        Some(u) => Some(Kennung::parse(u)?).filter(|u| *u != kennung),
        None => None,
    };
    k.sicht = Sicht::nach_wahl(Some(&k.sicht), entwurf.nur_spielleitung, entwurf.freigabe.as_ref()).unwrap_or(Sicht::Alle);
    k.stand = entwurf.stand.clone().filter(|s| !s.trim().is_empty());
    k.tags = entwurf.tags.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect::<BTreeSet<_>>().into_iter().collect();
    k.namen = super::verlinkung::sauber(&entwurf.weitere_namen);
    k.schlagworte_fest = entwurf.schlagworte_fest;
    k.fliesstext = entwurf.fliesstext;
    k.mitglieder_verbergen = entwurf.mitglieder_verbergen;
    k.zeitlos = entwurf.zeitlos;
    if k.schlagworte_fest {
        k.schlagworte = super::verlinkung::sauber(&entwurf.schlagworte);
    }
    k.bild = entwurf.bild.clone().filter(|b| !b.trim().is_empty());
    if entwurf.bildmitte_neu {
        super::verzeichnis::lege_bildmitte(k, entwurf.bildmitte);
    }

    let kalender = match entwurf.kalender.as_deref().filter(|k| !k.trim().is_empty()) {
        Some(kal) => Some(Kennung::parse(kal)?),
        None => None,
    };
    let (von, bis) = (wiki.lies_datum(&entwurf.von, kalender.as_ref())?, wiki.lies_datum(&entwurf.bis, kalender.as_ref())?);
    for d in [von, bis].iter().flatten() {
        wiki.pruefe_datum(d, kalender.as_ref())?;
    }
    if let (Some(v), Some(b), Some(kal)) = (von, bis, wiki.kalender_von(kalender.as_ref(), None))
        && let (Ok((anfang, _)), Ok((_, ende))) = (kal.spanne(&v), kal.spanne(&b))
        && ende < anfang
    {
        return Err(Fehler::Kalender("Das Ende liegt vor dem Beginn.".into()));
    }
    k.zeit = (von.is_some() || bis.is_some()).then_some(Zeitraum { von, bis, kalender });

    // Felder: einfache Werte bleiben einfach, mit Rolle, Zeit oder Geheimnis werden sie zu Angaben.
    let defs = aufbau.kategorie(&k.typ).map(|c| c.felder.clone()).unwrap_or_default();
    let mut felder: BTreeMap<String, Feld> = BTreeMap::new();
    for f in &entwurf.felder {
        let def = defs.iter().find(|d| d.kennung == f.kennung);
        let art = def.map(|d| d.art);
        let werte: Vec<&Werteingabe> = f.werte.iter().filter(|w| !w.wert.trim().is_empty()).collect();
        if art == Some(Feldart::Datum) {
            for w in &werte {
                Weltdatum::parse(&w.wert)?;
            }
        }
        if werte.is_empty() || f.kennung.trim().is_empty() {
            continue;
        }
        let alt: Vec<Angabe> = match k.felder.get(&f.kennung) {
            Some(Feld::Angaben(l)) => l.clone(),
            _ => Vec::new(),
        };
        // Jeder Zeitraum wird erst gelesen und geprüft. Ein unlesbarer fällt nie
        // still weg (B-29): Dann wird gar nicht gespeichert, und die Meldung
        // nennt Feld und Zeile.
        let feldname = def.map(|d| d.name.clone()).unwrap_or_else(|| f.kennung.clone());
        let mut zeiten: Vec<(Option<Weltdatum>, Option<Weltdatum>)> = Vec::new();
        for w in &werte {
            let kal = alt.iter().find(|a| wert_text(&a.wert) == w.wert.trim()).and_then(|a| a.zeit.as_ref()).and_then(|z| z.kalender.clone());
            let lies = |t: &Option<String>| -> Ergebnis<Option<Weltdatum>> {
                let d = wiki.lies_datum(t, kal.as_ref())?;
                if let Some(d) = &d {
                    wiki.pruefe_datum(d, kal.as_ref())?;
                }
                Ok(d)
            };
            let zeit = lies(&w.von).and_then(|v| Ok((v, lies(&w.bis)?))).map_err(|f| {
                let grund = match f {
                    Fehler::Kalender(t) => t,
                    anders => anders.to_string(),
                };
                // Bei Verweisen steht der Name des Ziels da, nicht seine Kennung.
                let zeile = match art {
                    Some(Feldart::Verweis) => wiki.verzeichnis.finde_str(w.wert.trim()).map_or_else(|| w.wert.trim().to_string(), |z| z.titel.clone()),
                    _ => w.wert.trim().to_string(),
                };
                Fehler::Kalender(format!("Im Feld „{feldname}“ ist die Zeit bei „{zeile}“ nicht lesbar: {grund}"))
            })?;
            zeiten.push(zeit);
        }
        let schlicht = werte.iter().zip(&zeiten).all(|(w, z)| w.rolle.as_deref().is_none_or(|r| r.trim().is_empty()) && z.0.is_none() && z.1.is_none() && !w.nur_spielleitung && !w.ehemalig);
        let feld = if schlicht && werte.len() == 1 && !def.is_some_and(|d| d.mehrfach) {
            Feld::Einfach(text_oder_zahl(art, &werte[0].wert))
        } else if schlicht && art != Some(Feldart::Zahl) {
            Feld::Einfach(Wert::Liste(werte.iter().map(|w| w.wert.trim().to_string()).collect()))
        } else {
            let mut angaben = Vec::new();
            // Jede Zeile findet ihre frühere Angabe über den Wert, nicht über
            // die Stelle: Fällt eine Zeile weg, rutscht ihre Freigabe sonst
            // auf die nächste.
            let mut frei: Vec<Option<&Angabe>> = alt.iter().map(Some).collect();
            for (w, &(von, bis)) in werte.iter().zip(&zeiten) {
                let frueher = frei.iter_mut().find(|a| a.is_some_and(|a| wert_text(&a.wert) == w.wert.trim())).and_then(Option::take);
                let alte_sicht = frueher.and_then(|a| a.sicht.as_ref());
                angaben.push(Angabe {
                    wert: text_oder_zahl(art, &w.wert),
                    zeit: (von.is_some() || bis.is_some()).then(|| Zeitraum { von, bis, kalender: frueher.and_then(|a| a.zeit.as_ref()).and_then(|z| z.kalender.clone()) }),
                    sicht: Sicht::nach_wahl(alte_sicht, w.nur_spielleitung, w.freigabe.as_ref()),
                    rolle: w.rolle.as_ref().map(|r| r.trim().to_string()).filter(|r| !r.is_empty()),
                    ehemalig: w.ehemalig,
                });
            }
            Feld::Angaben(angaben)
        };
        felder.insert(f.kennung.clone(), feld);
    }
    k.felder = felder;

    // Karten: Nur wenn die Liste von der bisherigen abweicht, steht sie fortan im Kopf.
    let karten: Vec<String> = entwurf.karten.iter().filter_map(|k| Kennung::parse(k).ok()).map(|k| k.als_str().to_string()).collect();
    if karten != bisherige_karten {
        k.weitere.insert(KARTEN.into(), serde_json::json!(karten));
    }

    // Text: Absätze mit ihren IDs, das Geheimnis je Absatz im Kopf.
    let (alte_absaetze, alte_angaben) = match (&entwurf.quelltext, &entwurf.vor_quelltext) {
        (Some(_), Some(vor)) => {
            let davor = baue(wiki, &Entwurf { quelltext: None, vor_quelltext: None, absaetze: vor.clone(), ..entwurf.clone() })?.artikel;
            (davor.absaetze, davor.kopf.absaetze)
        }
        _ => (artikel.absaetze.clone(), artikel.kopf.absaetze.clone()),
    };
    // Je Absatz: geheim, und ob dort ein Beitrag beginnt (None: wie bisher).
    let mut neue: Vec<(Absatz, bool, Option<bool>, Option<Freigabe>)> = Vec::new();
    // Je Block des Entwurfs: an welcher Stelle sein erster Absatz steht.
    let mut erste: Vec<(usize, usize)> = Vec::new();
    match &entwurf.quelltext {
        Some(q) => {
            let teile: Vec<String> = text::zerlege(q).into_iter().map(|a| a.text).collect();
            let ids = ordne_ids(&alte_absaetze, &teile);
            let war_geheim = |i: &AbsatzId| alte_angaben.get(i).is_some_and(|a| ist_geheim(a.sicht.as_ref()));
            let (alt_geheim, alt_offen): (Vec<&Absatz>, Vec<&Absatz>) = alte_absaetze.iter().partition(|a| a.id.as_ref().is_some_and(war_geheim));
            let geheime: Vec<&str> = alt_geheim.iter().map(|a| a.text.as_str()).chain(entwurf.geheime_texte.iter().map(String::as_str)).collect();
            let offene: Vec<&str> = alt_offen.iter().map(|a| a.text.as_str()).collect();
            // Das Geheimnis hängt am Text, nicht nur am Platz.
            let mut am_text = bleibt_geheim(&teile, &offene, &geheime);
            // Ist ein geheimer Absatz ganz verschwunden, kann jeder Text, der
            // keinem offenen ähnelt, seine umgeschriebene Fassung sein.
            let teilpaare: Vec<_> = teile.iter().map(|t| wortpaare(t)).collect();
            let verschwunden = alt_geheim.iter().any(|a| {
                let p = wortpaare(&a.text);
                !teile.iter().any(|t| t.trim() == a.text.trim()) && !teilpaare.iter().any(|t| verwandt(t, &p))
            });
            if verschwunden {
                let offene_paare: Vec<_> = offene.iter().map(|t| wortpaare(t)).collect();
                for (i, t) in teile.iter().enumerate() {
                    let bekannt = offene.iter().any(|o| o.trim() == t.trim()) || offene_paare.iter().any(|o| verwandt(o, &teilpaare[i]));
                    am_text[i] |= !bekannt;
                }
            }
            let mut geheim_je: Vec<Option<bool>> = Vec::new();
            for ((t, id), am_text) in teile.into_iter().zip(ids).zip(am_text) {
                let geheim = if am_text { Some(true) } else { id.as_ref().map(war_geheim) };
                geheim_je.push(geheim);
                neue.push((Absatz { id, text: t }, geheim.unwrap_or(false), None, None));
            }
            // Ein neuer Absatz ohne frühere ID entsteht meist, weil ein Absatz
            // geteilt wurde; die alte ID bleibt dann bei einem der Teile. Steht
            // er neben einem geheimen Absatz, bleibt er auf der sicheren Seite
            // geheim. Verglichen wird mit den Nachbarn, die schon eine ID hatten.
            for i in 0..neue.len() {
                if geheim_je[i].is_none() {
                    let davor = (0..i).rev().find_map(|j| geheim_je[j]).unwrap_or(false);
                    let danach = geheim_je[i + 1..].iter().find_map(|g| *g).unwrap_or(false);
                    neue[i].1 = davor || danach;
                }
            }
        }
        None => {
            let mut vergeben = BTreeSet::new();
            for (block, e) in entwurf.absaetze.iter().enumerate() {
                // Ein Block mit Leerzeilen darin wird zu mehreren Absätzen; die ID bleibt beim ersten.
                for (i, teil) in text::zerlege(&e.text).into_iter().enumerate() {
                    let id = if i == 0 { e.id.as_deref().and_then(|x| AbsatzId::parse(x).ok()).filter(|x| vergeben.insert(x.clone())) } else { None };
                    neue.push((Absatz { id, text: teil.text }, e.nur_spielleitung, Some(i == 0 && e.beitrag), e.freigabe.clone()));
                    if i == 0 {
                        erste.push((block, neue.len() - 1));
                    }
                }
            }
        }
    }
    artikel.absaetze = neue.iter().map(|(a, _, _, _)| a.clone()).collect();
    text::vergib_ids(&mut artikel.absaetze);
    let mut angaben = BTreeMap::new();
    for (a, (_, geheim, beitrag, freigabe)) in artikel.absaetze.iter().zip(&neue) {
        let id = a.id.clone().expect("Jeder Absatz hat jetzt eine ID");
        let mut x = alte_angaben.get(&id).cloned().unwrap_or_default();
        x.sicht = Sicht::nach_wahl(x.sicht.as_ref(), *geheim, freigabe.as_ref());
        if let Some(b) = beitrag {
            x.beitrag = *b;
        }
        if !x.ist_leer() {
            angaben.insert(id, x);
        }
    }
    artikel.kopf.absaetze = angaben;

    // Nicht festgeschriebene Schlagworte schlägt das Skript neu vor.
    if !artikel.kopf.schlagworte_fest {
        artikel.kopf.schlagworte = wiki.schlagworte(&artikel);
    }

    if inhalt_von(&artikel) != inhalt_vorher {
        artikel.kopf.inhalt_geaendert = Some(crate::artikel::kopf::jetzt());
    }

    // Neuer Platz, wenn sich Titel oder Kategorie geändert haben.
    let k = &artikel.kopf;
    let verschoben = alter_ort != (k.titel.clone(), k.typ.clone(), k.unter.clone());
    Ok(Gebaut { artikel, datei, verschoben, erste })
}

/// Speichert einen Artikel. Mit `umziehen` an den Platz, der zu Titel,
/// Kategorie und Unter-Kategorie passt; die alte Datei verschwindet dann.
/// Lässt sie sich nicht entfernen, bleibt alles wie vorher.
pub(crate) fn speichere_am_platz(artikel_ordner: &Path, aufbau: &Aufbau, artikel: &mut Artikel, datei: &Path, umziehen: bool) -> Ergebnis<PathBuf> {
    let k = &artikel.kopf;
    let ziel = if umziehen {
        let ordner = ordner_fuer(artikel_ordner, aufbau, &k.typ, k.unter.as_deref());
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        freier_pfad(&ordner, &dateiname(&k.titel), "md")
    } else {
        datei.to_path_buf()
    };
    artikel.speichere_datei(&ziel)?;
    if ziel != datei
        && let Err(f) = crate::ablage::entferne(datei)
    {
        // Nur solange die alte Datei noch da ist: Eine Fassung bleibt immer.
        if datei.exists() {
            let _ = crate::ablage::entferne(&ziel);
        }
        return Err(Fehler::datei(datei)(f));
    }
    Ok(ziel)
}

/// Legt einen neuen, leeren Artikel an. Er ist zuerst nur für die Spielleitung
/// sichtbar und hat den neuesten Stand des Aufbaus.
pub fn lege_an(verzeichnis: &Verzeichnis, aufbau: &Aufbau, titel: &str, typ: &str, unter: Option<&str>, uebergeordnet: Option<&str>) -> Ergebnis<Kennung> {
    lege_an_mit(verzeichnis, aufbau, titel, typ, unter, uebergeordnet, |_| {})
}

/// Wie [`lege_an`], mit weiteren Angaben im Kopf vor dem ersten Speichern.
pub fn lege_an_mit(
    verzeichnis: &Verzeichnis,
    aufbau: &Aufbau,
    titel: &str,
    typ: &str,
    unter: Option<&str>,
    uebergeordnet: Option<&str>,
    dazu: impl FnOnce(&mut crate::artikel::kopf::Kopf),
) -> Ergebnis<Kennung> {
    let titel = titel.split_whitespace().collect::<Vec<_>>().join(" ");
    if titel.is_empty() {
        return Err(Fehler::NameLeer);
    }
    let mut artikel = Artikel::neu(&titel, typ);
    let k = &mut artikel.kopf;
    k.unter = unter.map(str::trim).filter(|u| !u.is_empty()).map(str::to_string);
    k.sicht = Sicht::Spielleiter;
    k.stand = aufbau.staende.last().cloned();
    k.uebergeordnet = match uebergeordnet.filter(|u| !u.trim().is_empty()) {
        Some(u) => Some(Kennung::parse(u)?),
        None => None,
    };
    let ordner = ordner_fuer(verzeichnis.ordner(), aufbau, typ, artikel.kopf.unter.as_deref());
    crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
    let pfad = freier_pfad(&ordner, &dateiname(&titel), "md");
    dazu(&mut artikel.kopf);
    let kennung = artikel.kopf.id.clone();
    artikel.speichere_datei(&pfad)?;
    Ok(kennung)
}

// ---------- Bilder ----------

/// Dateiendungen, die als Bild in den Text dürfen.
pub const BILDENDUNGEN: &[&str] = &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"];
/// Größer darf ein eingefügtes Bild nicht sein.
const BILD_HOECHSTENS: usize = 50 * 1024 * 1024;
/// Ordner im Medienordner für Bilder aus dem Editor.
const BILDORDNER: &str = "bilder";

/// Legt ein Bild im Medienordner ab und liefert den Pfad darin, wie er in
/// den Text kommt: `![Name](bilder/name.png)`. Ist der Admin-Schutz an,
/// wird es dabei verschlüsselt.
pub fn lege_bild_ab(medien: &Path, name: &str, daten: &[u8]) -> Ergebnis<String> {
    let pfad = Path::new(name);
    let endung = pfad.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if !BILDENDUNGEN.contains(&endung.as_str()) || daten.is_empty() || daten.len() > BILD_HOECHSTENS {
        return Err(Fehler::KeinBild(PathBuf::from(name)));
    }
    let stamm = pfad.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ordner = medien.join(BILDORDNER);
    crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
    // Ohne Leerzeichen, damit der Pfad im Markdown-Verweis heil bleibt.
    let stamm: String = dateiname(&stamm).split_whitespace().collect::<Vec<_>>().join("-");
    let ziel = (1..)
        .map(|n| if n == 1 { ordner.join(format!("{stamm}.{endung}")) } else { ordner.join(format!("{stamm}-{n}.{endung}")) })
        .find(|p| !p.exists())
        .expect("Irgendein Name ist frei");
    crate::ablage::schreibe_atomar(&ziel, daten)?;
    Ok(format!("{BILDORDNER}/{}", ziel.file_name().unwrap_or_default().to_string_lossy()))
}
