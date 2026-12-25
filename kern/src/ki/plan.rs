//! Aus einem Wunsch wird ein Auftrag, dazu die Vorschau. Gesendet wird hier
//! nichts, auch nicht zum Zählen.

use std::collections::{BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use serde::Serialize;

use super::akte::{Akte, Aktenstand, Art, Ausgelassen, Auslassung, Blick, FORMAT, Grund, Mitgeschickt, Wunsch};
use super::auswertung::abdruck_entscheidung;
use super::entscheidungen::{Entscheidung, Status, passende, zu_artikeln};
use super::geraet::{self, Geraet};
use super::kosten::Limitgrund;
use super::material::{self, Gesendet, Verhaeltnis};
use super::preise::{self, Betrag};
use super::profile::Profil;
use super::schutz::{Geheimwissen, ist_offen};
use super::{Auftrag, Bild, Gruendlichkeit, Kifehler, abgewiesen, formen, verwandte};
use crate::archiv::pruefwert;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::sicht::Sicht;
use crate::wiki::verlinkung::{Namensindex, Verlinkung};
use crate::wiki::{Wiki, Wikieinstellungen};

const ANBIETER: &str = "Claude";
/// Kürzer plant die App keine Antwort, sonst bricht sie leicht mittendrin ab.
/// Zählt Claude mehr als geschätzt, kann `ablauf::zuschnitt` sie noch um bis zu
/// ein Viertel kürzen, hier also auf 6000.
const KUERZESTE_ANTWORT: u64 = 8000;
/// So viele Bilder gehen höchstens in einen Auftrag.
pub const BILDER: usize = 10;

/// Ein Arbeitsbereich in beiden Sichten.
pub struct Welt<'a> {
    pub bereich: Kennung,
    /// Alles, wie es die Spielleitung sieht.
    pub voll: &'a Wiki<'a>,
    /// Nur, was ein Zuschauer sieht.
    pub offen: &'a Wiki<'a>,
    pub einst: &'a Wikieinstellungen,
    pub verlinkung: &'a Verlinkung,
    /// Fehlt es, liest die App jedes Mal die ganze Welt.
    pub gemerkt: Option<&'a Weltworte>,
}

/// Die Wörter der ganzen Welt, wie sie zuletzt gelesen wurden, mit dem Stand
/// der Dateien davor. Sie zu lesen dauert, und zwischen Vorschau und Start
/// ändert sich meistens nichts. Steht nur im Speicher.
#[derive(Default)]
pub struct Weltworte(Mutex<Option<(u64, Arc<Geheimwissen>)>>);

impl Weltworte {
    pub fn vergiss(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub fn ist_leer(&self) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).is_none()
    }

    fn zu(&self, stand: u64) -> Option<Arc<Geheimwissen>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(s, _)| *s == stand).map(|(_, w)| w.clone())
    }
}

/// Woran die App erkennt, ob [`Weltworte`] noch gelten: jede Datei mit Größe und
/// Zeit, wie sie jetzt auf der Platte liegt, und was sonst in die Angaben
/// eines Artikels eingeht. `None`, wenn sich das nicht feststellen lässt.
pub fn stand_der_welt(welt: &Welt) -> Option<u64> {
    let v = welt.voll.verzeichnis;
    let mut dateien = Vec::with_capacity(v.anzahl());
    for e in v.eintraege() {
        let datei = v.datei(&e.kennung)?;
        let angaben = std::fs::metadata(&datei).ok()?;
        dateien.push((datei, angaben.len(), angaben.modified().ok()?));
    }
    dateien.sort_unstable();
    let mut h = DefaultHasher::new();
    (welt.bereich.als_str(), v.stand_nr(), welt.offen.verzeichnis.stand_nr(), dateien).hash(&mut h);
    serde_json::to_string(&(welt.einst, welt.voll.aufbau)).ok()?.hash(&mut h);
    Some(h.finish())
}

#[derive(Debug, Clone, Copy)]
pub struct Grenzen {
    /// Das Limit je Auftrag.
    pub auftrag: Betrag,
    /// Was im Monat noch frei ist.
    pub frei: Betrag,
}

/// Ein gleicher Auftrag auf einem anderen Gerät.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Anderswo {
    /// Der Name des Geräts.
    pub geraet: String,
    pub begonnen: Timestamp,
}

/// Was vor dem Start zu sehen ist.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vorschau {
    pub anbieter: String,
    pub modell: String,
    pub profil_name: String,
    pub blick: Blick,
    pub artikel: Vec<Mitgeschickt>,
    pub mit_geheimem: u32,
    pub bilder: u32,
    pub entscheidungen: u32,
    /// Themen öffentlicher Entscheidungen, die nicht mitgehen, weil darin etwas
    /// steht, das für eine offene Stelle geheim ist.
    pub zurueckgehalten: Vec<String>,
    /// So viele Einträge im Archiv ließen sich nicht lesen.
    pub unlesbar: u32,
    /// So viele Artikel der Welt sind mindestens beschädigt, nur bei einer
    /// offenen Stelle. Was darin geheim ist, kann die App nicht vergleichen,
    /// deshalb geht dann auch keine öffentliche Entscheidung mit.
    pub beschaedigt: u32,
    /// So viele Dateien tragen dieselbe Kennung wie eine andere. Die App zeigt
    /// von ihnen nur eine, für die übrigen gilt dasselbe wie für beschädigte.
    pub doppelt: u32,
    pub ausgelassen: Vec<Ausgelassen>,
    pub hoechstens: Betrag,
    /// Über alles, was gesendet würde.
    pub abdruck: String,
    /// Warum sich so nicht starten lässt.
    pub hindernis: Option<String>,
    /// Gleiche Aufträge, die auf einem anderen Gerät begonnen haben. Hier
    /// lässt sich nicht sagen, ob sie noch laufen.
    pub laeuft_anderswo: Vec<Anderswo>,
    /// Was danach die Sätze der Figur höchstens kosten, siehe
    /// [`super::reaktionen`]. Setzt die Hülle, der Auftrag weiß davon nichts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaktion: Option<Betrag>,
}

pub struct Plan {
    pub vorschau: Vorschau,
    pub auftrag: Auftrag,
    pub gesendet: Vec<Gesendet>,
    pub entscheidungen: Vec<Entscheidung>,
    pub geheim: Geheimwissen,
    pub akte: Akte,
}

impl Plan {
    /// Das Archiv liest die Hülle. Was darin unlesbar ist, fehlt im Auftrag und
    /// beim Prüfen des eigenen Texts, und die Spielleitung bestätigt das mit.
    pub fn nenne_unlesbare(&mut self, anzahl: usize) {
        self.vorschau.unlesbar = anzahl as u32;
        if anzahl > 0 {
            self.vorschau.abdruck += &format!("-{anzahl}");
        }
    }

    /// Warnt vor demselben Auftrag auf einem anderen Gerät. Kommt einer nach
    /// der Vorschau dazu, will er erst gesehen sein. `hier` ist dieses Gerät.
    pub fn nenne_anderswo(&mut self, akten: &[Akte], hier: Option<&Geraet>) {
        for a in akten.iter().filter(|a| geraet::laeuft_anderswo(a, hier) && gleicher_wunsch(&a.wunsch, &self.akte.wunsch)) {
            let name = a.geraet.as_ref().map(|g| g.name.clone()).unwrap_or_default();
            self.vorschau.laeuft_anderswo.push(Anderswo { geraet: name, begonnen: a.begonnen });
            self.vorschau.abdruck += &format!("-{}", a.id);
        }
    }
}

/// Ob zwei Aufträge dasselbe täten. Wie viele verwandte Artikel mitgehen,
/// ändert daran nichts.
fn gleicher_wunsch(a: &Wunsch, b: &Wunsch) -> bool {
    let bilder = |w: &Wunsch| w.bilder.iter().cloned().collect::<BTreeSet<_>>();
    let aus = |w: &Wunsch| w.aus.as_ref().map(|p| (p.akte.clone(), p.was, p.nr));
    let text = |w: &Wunsch| w.text.split_whitespace().collect::<Vec<_>>().join(" ");
    (a.art, &a.profil, &a.artikel, &a.absatz) == (b.art, &b.profil, &b.artikel, &b.absatz) && bilder(a) == bilder(b) && aus(a) == aus(b) && text(a) == text(b)
}

/// So lang soll die Antwort werden dürfen, samt Nachdenken.
fn wunschlaenge(modell: &str) -> u64 {
    if modell.contains("opus") { 24_000 } else { 32_000 }
}

/// Lässt sich eine Stelle ändern, die jemand außer der Spielleitung sieht,
/// sieht der ganze Auftrag nur Offenes.
pub fn blick_fuer(voll: &Wiki, wunsch: &Wunsch) -> Ergebnis<Blick> {
    let (Some(artikel), Some(absatz)) = (&wunsch.artikel, &wunsch.absatz) else { return Ok(Blick::Alles) };
    let ganz = lesbar(material::lies(voll, artikel))?.flatten().ok_or_else(artikel_fehlt)?;
    if !ganz.absaetze.iter().any(|a| a.id.as_ref() == Some(absatz)) {
        return Err(abgewiesen("Diese Stelle gibt es nicht mehr. Wähle sie noch einmal aus."));
    }
    Ok(if ist_offen(&ganz, absatz) { Blick::NurOffenes } else { Blick::Alles })
}

fn artikel_fehlt() -> Fehler {
    abgewiesen("Den Artikel gibt es nicht mehr, oder er lässt sich gerade nicht lesen.")
}

/// `None`, wenn sich etwas nicht lesen lässt. Der Fehler selbst nennt einen
/// Dateipfad und bleibt deshalb hier. Ist die App gesperrt, geht nichts weiter.
fn lesbar<T>(ergebnis: Ergebnis<T>) -> Ergebnis<Option<T>> {
    match ergebnis {
        Ok(wert) => Ok(Some(wert)),
        Err(Fehler::Gesperrt) => Err(Fehler::Gesperrt),
        Err(_) => Ok(None),
    }
}

/// Weist ab, was nicht zur Art passt. So wird aus keinem Prüfauftrag ein
/// eigener Auftrag.
fn pruefe_wunsch(welt: &Welt, wunsch: &Wunsch, profil: &Profil, bilder: usize) -> Ergebnis<()> {
    let art = wunsch.art;
    let hat_text = !wunsch.text.trim().is_empty();
    let verlange = |gilt: bool, grund: &str| if gilt { Ok(()) } else { Err(abgewiesen(grund)) };
    verlange(wunsch.bereich == welt.bereich, "Der Auftrag gehört zu einem anderen Arbeitsbereich.")?;
    verlange(wunsch.profil == profil.id && profil.funktionen.contains(&art), "Dieses Profil kann das nicht. Wähle ein anderes.")?;
    match art {
        Art::Widerspruch | Art::Bildbeschreibung => verlange(wunsch.artikel.is_some(), "Wähle zuerst einen Artikel.")?,
        Art::Korrektur | Art::Kreativ => verlange(wunsch.artikel.is_some() && wunsch.absatz.is_some(), "Wähle zuerst die Stelle im Artikel.")?,
        Art::Bauauftrag => {
            verlange(hat_text, "Schreibe zuerst, was dir aufgefallen ist.")?;
            verlange(wunsch.artikel.is_none() && wunsch.dazu.is_empty(), "Ein Bauauftrag nimmt keine Artikel mit.")?;
        }
        Art::Eigener => verlange(hat_text, "Schreibe zuerst, was Claude tun soll.")?,
    }
    let mit_absatz = matches!(art, Art::Korrektur | Art::Kreativ | Art::Eigener);
    verlange(wunsch.absatz.is_none() || mit_absatz && wunsch.artikel.is_some(), "Zu diesem Auftrag gehört keine einzelne Stelle.")?;
    verlange(!hat_text || mit_absatz || art == Art::Bauauftrag, "Dieser Auftrag nimmt keinen eigenen Text. Nimm dafür einen eigenen Auftrag.")?;
    let mit_bildern = art == Art::Bildbeschreibung || art == Art::Eigener && wunsch.absatz.is_none();
    verlange(wunsch.bilder.is_empty() || mit_bildern, "Zu diesem Auftrag gehören keine Bilder.")?;
    verlange(art != Art::Bildbeschreibung || !wunsch.bilder.is_empty(), "Wähle zuerst mindestens ein Bild.")?;
    verlange(wunsch.bilder.len() <= BILDER, "Mehr als 10 Bilder gehen nicht in einen Auftrag.")?;
    verlange(wunsch.bilder.iter().collect::<HashSet<_>>().len() == wunsch.bilder.len(), "Ein Bild ist zweimal dabei.")?;
    verlange(wunsch.bilder.len() == bilder, "Nicht alle Bilder ließen sich lesen.")?;
    verlange(wunsch.dazu.len() <= verwandte::HOECHSTENS, "Mehr als 15 Artikel gehen nicht zusätzlich mit.")
}

pub(super) struct Kandidat {
    pub(super) gesendet: Gesendet,
    pub(super) grund: Grund,
}

/// Der geprüfte Artikel, dann die von Hand gewählten, dann die Verwandten,
/// der stärkste zuerst. Was sich nicht lesen lässt, wird genannt.
pub(super) fn waehle(welt: &Welt, wunsch: &Wunsch, blick: Blick, anzahl: usize) -> Ergebnis<(Vec<Kandidat>, Vec<Ausgelassen>)> {
    let wiki = if blick == Blick::Alles { welt.voll } else { welt.offen };
    let (mut aus, mut ausgelassen) = (Vec::new(), Vec::new());
    let mut gesehen: HashSet<Kennung> = HashSet::new();
    if let Some(k) = &wunsch.artikel {
        let ziel = wunsch.absatz.as_ref();
        let gesendet = lesbar(material::sammle(welt, k, blick, ziel))?.flatten().ok_or_else(artikel_fehlt)?;
        if ziel.is_some() && !gesendet.absaetze.iter().any(|a| a.id.as_ref() == ziel) {
            return Err(abgewiesen("Diese Stelle lässt sich nicht ändern. Sie ist leer oder eine eingebettete Liste."));
        }
        gesehen.insert(gesendet.kennung.clone());
        aus.push(Kandidat { gesendet, grund: Grund::Geprueft });
    }
    let geprueft = aus.len();
    let mut nimm = |k: &Kennung, grund: Grund| -> Ergebnis<bool> {
        let k = welt.voll.verzeichnis.echt(k);
        // Bei `NurOffenes` fehlt Geheimes hier wortlos, auch von Hand Gewähltes.
        let Some(e) = wiki.verzeichnis.finde(k).filter(|_| gesehen.insert(k.clone())) else { return Ok(false) };
        match lesbar(material::sammle(welt, k, blick, None))? {
            Some(Some(gesendet)) => aus.push(Kandidat { gesendet, grund }),
            Some(None) => return Ok(false),
            None => {
                ausgelassen.push(Ausgelassen { kennung: k.clone(), titel: e.titel.clone(), warum: Auslassung::Unlesbar, weitere: Default::default() });
                return Ok(false);
            }
        }
        Ok(true)
    };
    let mut dabei = 0;
    for k in &wunsch.dazu {
        dabei += usize::from(nimm(k, Grund::Gewaehlt)?);
    }
    if let Some(k) = wunsch.artikel.as_ref().filter(|_| geprueft == 1) {
        let mut frei = anzahl.min(verwandte::HOECHSTENS - dabei);
        if frei > 0 {
            for v in verwandte_von(wiki, welt.verlinkung, k)? {
                if frei == 0 {
                    break;
                }
                frei -= usize::from(nimm(&v.kennung, v.grund)?);
            }
        }
    }
    Ok((aus, ausgelassen))
}

pub(super) fn verwandte_von(wiki: &Wiki, verlinkung: &Verlinkung, k: &Kennung) -> Ergebnis<Vec<verwandte::Verwandt>> {
    lesbar(verwandte::verwandte(wiki, &Namensindex::neu(wiki.verzeichnis, verlinkung), k))?.ok_or_else(artikel_fehlt)
}

/// Was in diesen Artikeln und allen Entscheidungen dazu geheim ist. Übergeht,
/// was sich nicht lesen lässt.
fn wissen_ueber(welt: &Welt, artikel: &[Kennung], entscheidungen: &[Entscheidung]) -> Ergebnis<Geheimwissen> {
    let mut lesbare = Vec::new();
    for k in artikel {
        if let Some(Some(a)) = lesbar(material::lies(welt.voll, k))? {
            if !lesbare.contains(&a.kopf.id) {
                lesbare.push(a.kopf.id);
            }
        }
    }
    Geheimwissen::von(welt, &lesbare, &zu_artikeln(welt, entscheidungen, &lesbare))
}

/// Dateien der Welt, deren Inhalt in keinem Vergleich vorkommt: beschädigte und
/// überzählige mit derselben Kennung, etwa eine Kopie aus dem Explorer. Was nur
/// darin geheim ist, übersieht jede Prüfung.
#[derive(Clone, Copy)]
pub(super) struct Ungesehen {
    beschaedigt: usize,
    doppelt: usize,
}

impl Ungesehen {
    pub(super) fn in_der(welt: &Welt) -> Self {
        let v = welt.voll.verzeichnis;
        Self { beschaedigt: v.unlesbar().len(), doppelt: v.doppelte_kennungen().iter().map(|(_, dateien)| dateien.len() - 1).sum() }
    }

    pub(super) fn gibt_es(self) -> bool {
        self.beschaedigt + self.doppelt > 0
    }
}

/// Die Wörter und Zahlen der ganzen Welt, ohne Namen: Die gelten ohnehin
/// überall, und jeden mit allen Texten zu vergleichen dauert Minuten. Dazu, ob
/// sich alles vergleichen ließ ([`Ungesehen`]).
pub(super) fn worte_der_welt(welt: &Welt, entscheidungen: &[Entscheidung]) -> Ergebnis<(Geheimwissen, bool)> {
    // Der Stand von vor dem Lesen: Ändert sich dabei etwas, gilt es nächstes Mal nicht mehr.
    let gemerkt = welt.gemerkt.and_then(|g| Some((g, stand_der_welt(welt)?)));
    let (wissen, alles) = match gemerkt.and_then(|(g, stand)| g.zu(stand)) {
        Some(da) => (da, true),
        None => {
            let (neu, alles) = lies_worte_der_welt(welt)?;
            let neu = Arc::new(neu);
            // Was sich nicht lesen ließ, geht beim nächsten Mal vielleicht.
            if let Some((g, stand)) = gemerkt.filter(|_| alles) {
                *g.0.lock().unwrap_or_else(|e| e.into_inner()) = Some((stand, neu.clone()));
            }
            (neu, alles)
        }
    };
    let mut wissen = Arc::unwrap_or_clone(wissen);
    wissen.merke_entscheidungen(entscheidungen);
    Ok((wissen, alles && !Ungesehen::in_der(welt).gibt_es()))
}

/// Liest auf mehreren Kernen, wie das Verzeichnis selbst. Zwei bleiben frei.
fn lies_worte_der_welt(welt: &Welt) -> Ergebnis<(Geheimwissen, bool)> {
    let artikel: Vec<&Kennung> = welt.voll.verzeichnis.eintraege().map(|e| &e.kennung).collect();
    let kerne = std::thread::available_parallelism().map_or(1, |n| n.get()).saturating_sub(2).clamp(1, 8);
    let lies = |teil: &[&Kennung]| -> Ergebnis<(Geheimwissen, bool)> {
        let (mut wissen, mut alles) = (Geheimwissen::default(), true);
        for k in teil {
            alles &= lesbar(wissen.nimm_artikel(welt, k, &mut |_| ()))?.is_some();
        }
        Ok((wissen, alles))
    };
    let teile: Vec<_> = std::thread::scope(|s| {
        let faeden: Vec<_> = artikel.chunks(artikel.len().div_ceil(kerne).max(1)).map(|teil| s.spawn(|| crate::fehlerbericht::ohne_inhalt(|| lies(teil)))).collect();
        faeden.into_iter().map(|f| f.join().unwrap_or_else(|p| std::panic::resume_unwind(p))).collect()
    });
    let (mut wissen, mut alles) = (Geheimwissen::default(), true);
    for teil in teile {
        let (w, a) = teil?;
        wissen.vereine_worte(w);
        alles &= a;
    }
    Ok((wissen, alles))
}

/// Was im Umkreis eines Auftrags geheim ist: bei den Artikeln, um die es geht,
/// ihren Verwandten aus der vollen Welt und allem, was `dabei` nennt, samt den
/// Entscheidungen dazu. Die eine Auswahl für Wunschtext, Entscheidungen und
/// eigenen Text beim Annehmen. Die stärksten Verwandten sind mit und ohne
/// Geheimes nicht dieselben, deshalb gehören die mitgeschickten in `dabei`.
pub(super) fn wissen_im_umkreis(welt: &Welt, ziele: &[&Kennung], dabei: impl IntoIterator<Item = Kennung>, entscheidungen: &[Entscheidung]) -> Ergebnis<Geheimwissen> {
    let mut artikel: Vec<Kennung> = ziele.iter().map(|k| (*k).clone()).chain(dabei).collect();
    for ziel in ziele {
        artikel.extend(verwandte_von(welt.voll, welt.verlinkung, ziel)?.into_iter().take(verwandte::HOECHSTENS).map(|v| v.kennung));
    }
    wissen_ueber(welt, &artikel, entscheidungen)
}

/// Was im Text der Spielleitung Geheimes nennt, obwohl der Auftrag für eine
/// offene Stelle ist. Geprüft wird wie später der Vorschlag.
fn geheimes_im_text(wissen: &Geheimwissen, wunsch: &Wunsch, gesendet: &[Gesendet]) -> Option<String> {
    let funde = wissen.pruefe(zielstelle(gesendet, wunsch.absatz.as_ref()), &wunsch.text, true);
    let worte: Vec<String> = funde.iter().map(|v| format!("„{}“", v.wort)).collect();
    (!worte.is_empty()).then(|| format!("Dein Text nennt {}. Das ist geheim und darf nicht in einen Auftrag für eine offene Stelle.", worte.join(", ")))
}

/// Alles, was zusammen den Auftrag ausmacht, den die Spielleitung bestätigt.
/// Ändert sich davon etwas bis zum Start, startet nichts.
fn abdruck(auftrag: &Auftrag, wunsch: &Wunsch, vorschau: &Vorschau) -> String {
    let bilder: Vec<_> = auftrag.bilder.iter().map(|b| (&b.name, b.art, b.breite, b.hoehe, pruefwert(&b.daten))).collect();
    let artikel: Vec<_> = vorschau.artikel.iter().map(|a| (&a.kennung, &a.titel, a.grund, a.geheim)).collect();
    let alles = serde_json::json!([
        [&vorschau.anbieter, &auftrag.modell, &auftrag.anweisung, &auftrag.text, &auftrag.material, bilder],
        [auftrag.form.as_ref().map(|f| (f.name, &f.schema)), auftrag.gruendlichkeit == Gruendlichkeit::Mittel, auftrag.laengste_antwort],
        [wunsch, &vorschau.profil_name, vorschau.blick, artikel, &vorschau.ausgelassen, vorschau.hoechstens, &vorschau.hindernis, &vorschau.zurueckgehalten, vorschau.beschaedigt, vorschau.doppelt],
    ]);
    format!("{:016x}", pruefwert(alles.to_string().as_bytes()))
}

/// Wie [`stelle_zusammen_mit`], wenn noch nie jemand gezählt hat. Nur für Tests.
#[cfg(test)]
pub(crate) fn stelle_zusammen(welt: &Welt, wunsch: &Wunsch, profil: &Profil, entscheidungen: &[Entscheidung], bilder: Vec<Bild>, grenzen: &Grenzen) -> Ergebnis<Plan> {
    stelle_zusammen_mit(welt, wunsch, profil, entscheidungen, bilder, grenzen, Verhaeltnis::EINS)
}

/// Baut den ganzen Auftrag. Gibt es ein `hindernis`, darf er nicht hinaus.
/// `verhaeltnis` ist das von [`material::verhaeltnis`] zum Modell des Profils.
pub fn stelle_zusammen_mit(welt: &Welt, wunsch: &Wunsch, profil: &Profil, entscheidungen: &[Entscheidung], bilder: Vec<Bild>, grenzen: &Grenzen, verhaeltnis: Verhaeltnis) -> Ergebnis<Plan> {
    pruefe_wunsch(welt, wunsch, profil, bilder.len())?;
    // Ist der Artikel inzwischen in einem anderen aufgegangen, geht es um den.
    let wunsch = &Wunsch { artikel: wunsch.artikel.as_ref().map(|k| welt.voll.verzeichnis.echt(k).clone()), ..wunsch.clone() };
    let unbekannt = || Kifehler::ModellUnbekannt(profil.modell.clone());
    preise::preis(&profil.modell, 0).ok_or_else(unbekannt)?;
    let blick = blick_fuer(welt.voll, wunsch)?;
    let (mut artikel, mut ausgelassen) = waehle(welt, wunsch, blick, wunsch.verwandte.unwrap_or(profil.verwandte).into())?;
    // Ohne Artikel gelten alle geheimen Namen, auch solche, die irgendwo offen stehen.
    let namen = Geheimwissen::von(welt, &[], &[])?;
    // Für eine offene Stelle zählen auch Wörter und Zahlen, für den Wunschtext
    // und für die Entscheidungen aus demselben Umkreis.
    let mut umkreis = Geheimwissen::default();
    // Eine öffentliche Entscheidung kann aus einem Auftrag stammen, der ganz
    // andere geheime Artikel sah. Für sie zählt auch, was in der ganzen Welt
    // nur in Geheimem steht. Dafür liest die App alle Artikel, deshalb nur dann.
    let mut ueberall = Geheimwissen::default();
    let mut ungesehen = Ungesehen { beschaedigt: 0, doppelt: 0 };
    if let Some(ziel) = wunsch.artikel.as_ref().filter(|_| blick == Blick::NurOffenes) {
        ungesehen = Ungesehen::in_der(welt);
        let mitgeschickt: Vec<Kennung> = artikel.iter().map(|a| a.gesendet.kennung.clone()).collect();
        let dazu = zu_artikeln(welt, entscheidungen, &mitgeschickt);
        if !wunsch.text.trim().is_empty() || !dazu.is_empty() {
            let genannt = dazu.iter().flat_map(|e| e.artikel.iter().cloned());
            umkreis = wissen_im_umkreis(welt, &[ziel], wunsch.dazu.iter().cloned().chain(mitgeschickt).chain(genannt), entscheidungen)?;
        }
        // Fehlt ohnehin etwas zum Vergleichen, geht keine mit.
        if !ungesehen.gibt_es() && dazu.iter().any(|e| e.status == Status::Gilt && e.sicht == Sicht::Alle) {
            let (wissen, alles) = worte_der_welt(welt, entscheidungen)?;
            (ueberall, ungesehen.beschaedigt) = (wissen, usize::from(!alles));
        }
    }

    let mut auftrag = Auftrag {
        modell: profil.modell.clone(),
        anweisung: formen::anweisung(wunsch.art, blick),
        text: formen::auftragstext(wunsch, &artikel.iter().map(|a| a.gesendet.clone()).collect::<Vec<_>>()),
        material: Vec::new(),
        bilder,
        form: Some(formen::form(wunsch.art)),
        gruendlichkeit: Gruendlichkeit::Mittel,
        merken: false,
        laengste_antwort: KUERZESTE_ANTWORT,
    };
    let mut zu_teuer = false;
    let (dabei, zurueck) = loop {
        // Eine Entscheidung zu einem Artikel gilt auch noch, wenn er in diesem aufging.
        let frueher = |k: &Kennung| welt.voll.verzeichnis.finde(k).map(|e| e.frueher.clone()).unwrap_or_default();
        let kennungen: Vec<Kennung> = artikel.iter().map(|a| &a.gesendet.kennung).flat_map(|k| std::iter::once(k.clone()).chain(frueher(k))).collect();
        let (mut dabei, mut zurueck) = passende(entscheidungen, &kennungen, blick, &[&namen, &umkreis, &ueberall]);
        if ungesehen.gibt_es() {
            zurueck.splice(0..0, dabei.drain(..));
        }
        auftrag.material = artikel.iter().map(|a| material::material(&a.gesendet, blick, a.grund == Grund::Geprueft)).collect();
        auftrag.material.extend(dabei.iter().map(|e| material::material_entscheidung(e, blick)));
        let laenge = preise::passende_laenge(&auftrag.modell, material::schaetze(&auftrag, verhaeltnis), grenzen.auftrag, wunschlaenge(&auftrag.modell));
        if let Some(laenge) = laenge.filter(|l| *l >= KUERZESTE_ANTWORT) {
            auftrag.laengste_antwort = laenge;
            break (dabei, zurueck);
        }
        // Der schwächste steht hinten, der geprüfte bleibt immer.
        let Some(weg) = artikel.pop_if(|a| a.grund != Grund::Geprueft) else {
            zu_teuer = true;
            break (dabei, zurueck);
        };
        ausgelassen.push(Ausgelassen { kennung: weg.gesendet.kennung, titel: weg.gesendet.titel, warum: Auslassung::ZuTeuer, weitere: Default::default() });
    };
    let hoechstens = preise::hoechstpreis(&auftrag.modell, material::schaetze(&auftrag, verhaeltnis), auftrag.laengste_antwort).ok_or_else(unbekannt)?;

    let mitgeschickt: Vec<Mitgeschickt> =
        artikel.iter().map(|a| Mitgeschickt { kennung: a.gesendet.kennung.clone(), titel: a.gesendet.titel.clone(), grund: a.grund, geheim: a.gesendet.geheim, fassung: a.gesendet.fassung.clone(), weitere: Default::default() }).collect();
    let gesendet: Vec<Gesendet> = artikel.into_iter().map(|a| a.gesendet).collect();
    let mut hindernis = None;
    if blick == Blick::NurOffenes {
        hindernis = geheimes_im_text(&umkreis, wunsch, &gesendet);
    }
    if hindernis.is_none() && zu_teuer {
        hindernis = Some(Limitgrund::Auftrag { hoechstens, limit: grenzen.auftrag }.grund());
    }
    if hindernis.is_none() && hoechstens > grenzen.frei {
        hindernis = Some(Limitgrund::Monat { hoechstens, frei: grenzen.frei }.grund());
    }
    let geheim = Geheimwissen::von(welt, &gesendet.iter().map(|g| g.kennung.clone()).collect::<Vec<_>>(), &dabei)?;

    let mut vorschau = Vorschau {
        anbieter: ANBIETER.into(),
        modell: auftrag.modell.clone(),
        profil_name: profil.name.clone(),
        blick,
        mit_geheimem: mitgeschickt.iter().filter(|m| m.geheim).count() as u32,
        artikel: mitgeschickt,
        bilder: auftrag.bilder.len() as u32,
        entscheidungen: dabei.len() as u32,
        zurueckgehalten: zurueck.into_iter().map(|e| e.thema).collect(),
        unlesbar: 0,
        beschaedigt: ungesehen.beschaedigt as u32,
        doppelt: ungesehen.doppelt as u32,
        ausgelassen,
        hoechstens,
        abdruck: String::new(),
        hindernis,
        laeuft_anderswo: Vec::new(),
        reaktion: None,
    };
    vorschau.abdruck = abdruck(&auftrag, wunsch, &vorschau);
    let akte = Akte {
        format: FORMAT,
        id: Kennung::neu(),
        wunsch: wunsch.clone(),
        profil_name: vorschau.profil_name.clone(),
        anbieter: vorschau.anbieter.clone(),
        modell: vorschau.modell.clone(),
        blick,
        begonnen: Timestamp::now(),
        beendet: None,
        stand: Aktenstand::Begonnen,
        meldung: None,
        fehler: None,
        hoechstens,
        kosten: None,
        artikel: vorschau.artikel.clone(),
        ausgelassen: vorschau.ausgelassen.clone(),
        entscheidungen: dabei.iter().map(|e| e.id.clone()).collect(),
        entscheidungsabdruecke: dabei.iter().map(|e| (e.id.clone(), abdruck_entscheidung(e))).collect(),
        uebertragen: None,
        bericht: None,
        geraet: None,
        weitere: Default::default(),
    };
    Ok(Plan { vorschau, auftrag, gesendet, entscheidungen: dabei, geheim, akte })
}

/// Der bisherige Text der Zielstelle, wie in der Datei.
fn zielstelle<'a>(gesendet: &'a [Gesendet], ziel: Option<&AbsatzId>) -> &'a str {
    gesendet.first().and_then(|g| g.absaetze.iter().find(|a| ziel.is_some() && a.id.as_ref() == ziel)).map_or("", |a| a.alt.as_str())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::preise::{CENT, DOLLAR};
    use super::super::profile;
    use super::*;
    use crate::sicht::Betrachter;
    use crate::wiki::tests::{artikel, welt};

    pub(crate) fn k(s: &str) -> Kennung {
        Kennung::parse(s).unwrap()
    }

    pub(crate) fn id(s: &str) -> AbsatzId {
        AbsatzId::parse(s).unwrap()
    }

    /// Die erfundene Welt der Wiki-Tests mit weiteren Artikeln, in beiden Sichten.
    pub(crate) fn mit_welt<T>(dateien: &[(&str, String)], tu: impl FnOnce(&Welt) -> T) -> T {
        let (ort, mut v, aufbau) = welt();
        for (name, inhalt) in dateien {
            std::fs::write(ort.path().join(name), inhalt).unwrap();
        }
        v.aktualisiere().unwrap();
        assert!(v.unlesbar().is_empty(), "{:?}", v.unlesbar());
        let sicht = v.fuer(&Betrachter::Zuschauer);
        let (einst, verlinkung) = (Wikieinstellungen::default(), Verlinkung::default());
        let (voll, offen) = (Wiki::neu(&v, &aufbau, ort.path()), Wiki::neu(&sicht, &aufbau, ort.path()));
        tu(&Welt { bereich: k("bereich000001"), voll: &voll, offen: &offen, einst: &einst, verlinkung: &verlinkung, gemerkt: None })
    }

    pub(crate) fn wunsch(art: Art, artikel: Option<&str>) -> Wunsch {
        Wunsch { bereich: k("bereich000001"), art, profil: "wiki-lektor".into(), artikel: artikel.map(k), absatz: None, dazu: Vec::new(), verwandte: None, text: String::new(), bilder: Vec::new(), aus: None, weitere: Default::default() }
    }

    pub(crate) fn entscheidung(thema: &str, text: &str, artikel: &[&str]) -> Entscheidung {
        let jetzt = Timestamp::now();
        Entscheidung {
            format: FORMAT,
            id: Kennung::neu(),
            thema: thema.into(),
            entscheidung: text.into(),
            begruendung: String::new(),
            weltjahr: None,
            artikel: artikel.iter().map(|a| k(a)).collect(),
            status: Status::Gilt,
            sicht: Sicht::Spielleiter,
            erstellt: jetzt,
            geaendert: jetzt,
            aus: None,
            weitere: Default::default(),
        }
    }

    fn profil() -> Profil {
        let mut p = profile::finde(None, "wiki-lektor").unwrap();
        p.funktionen = vec![Art::Widerspruch, Art::Korrektur, Art::Bildbeschreibung, Art::Kreativ, Art::Bauauftrag, Art::Eigener];
        p
    }

    const REICHLICH: Grenzen = Grenzen { auftrag: DOLLAR, frei: 10 * DOLLAR };

    fn plane(w: &Welt, wunsch: &Wunsch) -> Ergebnis<Plan> {
        stelle_zusammen(w, wunsch, &profil(), &[], Vec::new(), &REICHLICH)
    }

    fn grund(ergebnis: Ergebnis<Plan>) -> String {
        match ergebnis {
            Ok(_) => String::new(),
            Err(f) => f.to_string(),
        }
    }

    fn titel(p: &Plan) -> Vec<&str> {
        p.vorschau.artikel.iter().map(|a| a.titel.as_str()).collect()
    }

    /// Eine Welt so groß wie die echte: 1550 Artikel, ein Drittel davon geheim.
    #[test]
    #[ignore = "misst nur, von Hand mit --release --ignored --nocapture starten"]
    fn wie_lange_dauert_die_vorschau() {
        for absaetze in [14, 60] {
            let dateien: Vec<(String, String)> = (0..1550)
                .map(|i| {
                    let text: String = (0..absaetze)
                        .map(|n| {
                            let ziel = if n < 16 { n } else { (i * 7 + n) % 1550 };
                            format!("<!--^a{i:04}{n:02}-->\nIm {n}. Jahr zog der Wächter Nr. {i} mit seinen stillen Leuten über die alte Straße nach [Ort {ziel}](artikel:ort{ziel:06}) und kehrte erst im Winter mit reichen Waren und müden Pferden zurück.\n\n")
                        })
                        .collect();
                    let a = artikel(&format!("ort{i:06}"), &format!("Haus Tarnow {i}"), "welt", "Orte", &format!("namen: [Stiller Garten {i}, Tarnowen {i}]\n"), &text);
                    (format!("Ort{i}.md"), if i % 3 == 2 { a.replace("sicht: alle", "sicht: spielleiter") } else { a })
                })
                .collect();
            let dateien: Vec<(&str, String)> = dateien.iter().map(|(n, t)| (n.as_str(), t.clone())).collect();
            mit_welt(&dateien, |w| {
                let dauer = |tu: &dyn Fn()| {
                    let anfang = std::time::Instant::now();
                    tu();
                    anfang.elapsed().as_millis()
                };
                let gesendet = plane(w, &wunsch(Art::Widerspruch, Some("ort000000"))).unwrap().gesendet;
                let kennungen: Vec<Kennung> = gesendet.iter().map(|g| g.kennung.clone()).collect();
                let sicht = dauer(&|| drop(w.voll.verzeichnis.fuer(&Betrachter::Zuschauer)));
                let ganz = dauer(&|| drop(plane(w, &wunsch(Art::Widerspruch, Some("ort000000"))).unwrap()));
                let wissen = dauer(&|| drop(Geheimwissen::von(w, &kennungen, &[]).unwrap()));
                println!("{absaetze} Absätze, {} mitgeschickt: offene Sicht {sicht} ms, Vorschau {ganz} ms, davon Geheimwissen {wissen} ms", kennungen.len());
                // Mit einer öffentlichen Entscheidung liest die Vorschau die ganze Welt.
                let stelle = Wunsch { absatz: Some(id("a000005")), ..wunsch(Art::Korrektur, Some("ort000000")) };
                let offene = Entscheidung { sicht: Sicht::Alle, ..entscheidung("Tore", "Die Straße ist alt.", &["ort000000"]) };
                let [ohne, mit] = [&[][..], std::slice::from_ref(&offene)].map(|e| dauer(&|| drop(stelle_zusammen(w, &stelle, &profil(), e, Vec::new(), &REICHLICH).unwrap())));
                println!("Offene Stelle: ohne Entscheidung {ohne} ms, mit einer öffentlichen {mit} ms");
            });
        }
    }

    /// Eine Stadt mit einem geheimen Bund, einem geheimen Absatz und vielen Gassen.
    fn stadt(gassen: usize, laenge: usize) -> Vec<(&'static str, String)> {
        let verweise: String = (0..gassen).map(|i| format!(" [G](artikel:gasse{i:04})")).collect();
        let text = format!("<!--^st0001-->
Die Stadt hat drei Tore.

<!--^st0002-->
Der Bund grub 1251 einen Tunnel, sagt [Orlok](artikel:bund00001).

<!--^st0003-->
Gassen:{verweise}

<!--^st0004-->
```liste
```

<!--^st0005-->
Für Anna.");
        let kopf = "beziehungen:
- art: ehe
  ziel: zora00001
absaetze:
  st0002:
    sicht: spielleiter
  st0005:
    sicht:
      spieler: [konto0001]
";
        let mut aus = vec![
            ("Stadt.md", artikel("stadt0001", "Ebrunn", "welt", "Orte", kopf, &text)),
            ("Bund.md", artikel("bund00001", "Nachtbund", "welt", "Orte", "", "Sein Zeichen ist der Kelch.").replace("sicht: alle", "sicht: spielleiter")),
        ];
        for i in 0..gassen {
            let name: &'static str = Box::leak(format!("G{i:04}.md").into_boxed_str());
            aus.push((name, artikel(&format!("gasse{i:04}"), &format!("Gasse {i:04}"), "welt", "Orte", "", &"Stein ".repeat(laenge))));
        }
        aus
    }

    #[test]
    fn vorschau_nennt_anbieter_artikel_geheimes_und_preis() {
        mit_welt(&stadt(3, 5), |w| {
            let p = plane(w, &wunsch(Art::Widerspruch, Some("stadt0001"))).unwrap();
            let v = &p.vorschau;
            assert_eq!((v.anbieter.as_str(), v.modell.as_str(), v.profil_name.as_str(), v.blick), ("Claude", "claude-sonnet-5-6", "Wiki-Lektor", Blick::Alles));
            assert_eq!(titel(&p), ["Ebrunn", "Zora", "Gasse 0000", "Gasse 0001", "Gasse 0002", "Nachtbund"]);
            assert_eq!(v.artikel.iter().map(|a| a.grund).collect::<Vec<_>>()[..3], [Grund::Geprueft, Grund::Beziehung, Grund::Verweis]);
            assert_eq!((v.mit_geheimem, v.hindernis.as_deref(), v.ausgelassen.len()), (2, None, 0));
            // Der Preis gehört genau zu dem, was hinausgeht.
            assert_eq!(p.auftrag.laengste_antwort, 32_000);
            assert_eq!(Some(v.hoechstens), preise::hoechstpreis(&v.modell, material::schaetze(&p.auftrag, Verhaeltnis::EINS), 32_000));
            assert!(v.hoechstens <= DOLLAR);
            // Liste, Material und Akte nennen dieselben Artikel in derselben Reihenfolge.
            let kennungen: Vec<&str> = v.artikel.iter().map(|a| a.kennung.als_str()).collect();
            assert_eq!(p.auftrag.material.iter().map(|m| m.kennung.as_str()).collect::<Vec<_>>(), kennungen);
            assert_eq!(p.gesendet.iter().map(|g| g.kennung.als_str()).collect::<Vec<_>>(), kennungen);
            assert_eq!((&p.akte.artikel, p.akte.hoechstens, p.akte.stand), (&v.artikel, v.hoechstens, Aktenstand::Begonnen));
            assert!(p.auftrag.material[0].geprueft && p.auftrag.material[1..].iter().all(|m| !m.geprueft));
        });
    }

    #[test]
    fn schwaechste_fallen_zuerst_weg_und_werden_genannt() {
        mit_welt(&stadt(4, 4000), |w| {
            let mut wunsch = wunsch(Art::Widerspruch, Some("stadt0001"));
            wunsch.dazu = vec![k("gasse0003")];
            let alles = plane(w, &wunsch).unwrap();
            assert_eq!(titel(&alles), ["Ebrunn", "Gasse 0003", "Zora", "Gasse 0000", "Gasse 0001", "Gasse 0002", "Nachtbund"]);
            let mit = |auftrag: Betrag| stelle_zusammen(w, &wunsch, &profil(), &[], Vec::new(), &Grenzen { auftrag, frei: DOLLAR }).unwrap();
            // Erst wird die Antwort kürzer, dann fallen Artikel weg.
            let kuerzer = mit(30 * CENT);
            assert_eq!(titel(&kuerzer).len(), 7);
            assert!((KUERZESTE_ANTWORT..32_000).contains(&kuerzer.auftrag.laengste_antwort));
            let p = mit(18 * CENT);
            let anzahl = titel(&p).len();
            assert!((2..7).contains(&anzahl), "{:?}", titel(&p));
            assert_eq!(titel(&p), titel(&alles)[..anzahl]);
            assert!(p.vorschau.ausgelassen.iter().all(|a| a.warum == Auslassung::ZuTeuer));
            let weg: Vec<&str> = p.vorschau.ausgelassen.iter().map(|a| a.titel.as_str()).collect();
            assert_eq!(weg, titel(&alles)[anzahl..].iter().rev().copied().collect::<Vec<_>>());
            assert!(p.vorschau.hoechstens <= 18 * CENT && p.vorschau.hindernis.is_none());
            // Der geprüfte bleibt, auch wenn es dann gar nicht geht.
            let p = mit(CENT);
            assert_eq!((titel(&p), p.vorschau.ausgelassen.len()), (vec!["Ebrunn"], 6));
            assert!(p.vorschau.hindernis.unwrap().contains("Limit je Auftrag"));
        });
    }

    #[test]
    fn monatslimit_ist_ein_hindernis() {
        mit_welt(&stadt(0, 0), |w| {
            let p = stelle_zusammen(w, &wunsch(Art::Widerspruch, Some("stadt0001")), &profil(), &[], Vec::new(), &Grenzen { auftrag: DOLLAR, frei: CENT }).unwrap();
            assert!(p.vorschau.hindernis.unwrap().contains("Monatslimit"));
        });
    }

    #[test]
    fn nie_mehr_als_fuenfzehn_neben_dem_geprueften() {
        mit_welt(&stadt(20, 3), |w| {
            let mut wunsch = wunsch(Art::Widerspruch, Some("stadt0001"));
            assert_eq!(titel(&plane(w, &wunsch).unwrap()).len(), 16);
            wunsch.verwandte = Some(200);
            wunsch.dazu = (10..20).map(|i| k(&format!("gasse{i:04}"))).chain([k("stadt0001"), k("gasse0010")]).collect();
            let p = plane(w, &wunsch).unwrap();
            assert_eq!((titel(&p).len(), p.vorschau.artikel.iter().filter(|a| a.grund == Grund::Gewaehlt).count()), (16, 10));
            wunsch.verwandte = Some(2);
            assert_eq!(titel(&plane(w, &wunsch).unwrap()).len(), 13);
            wunsch.verwandte = Some(0);
            wunsch.dazu.clear();
            assert_eq!(titel(&plane(w, &wunsch).unwrap()), ["Ebrunn"]);
            wunsch.dazu = (0..16).map(|i| k(&format!("gasse{i:04}"))).collect();
            assert!(grund(plane(w, &wunsch)).contains("Mehr als 15"));
        });
    }

    #[test]
    fn auftrag_fuer_offene_stelle_enthaelt_nichts_geheimes() {
        mit_welt(&stadt(2, 3), |w| {
            for stelle in ["st0001", "st0005"] {
                let mut wunsch = wunsch(Art::Korrektur, Some("stadt0001"));
                wunsch.absatz = Some(id(stelle));
                wunsch.dazu = vec![k("bund00001")];
                wunsch.text = "Bitte kürzer.".into();
                let p = plane(w, &wunsch).unwrap();
                assert_eq!((p.vorschau.blick, p.vorschau.mit_geheimem, &p.vorschau.hindernis), (Blick::NurOffenes, 0, &None));
                assert_eq!(titel(&p), ["Ebrunn", "Zora", "Gasse 0000", "Gasse 0001"]);
                let a = &p.auftrag;
                let alles = format!("{}{}{}{}", a.anweisung, a.text, serde_json::to_string(&a.material).unwrap(), a.form.as_ref().unwrap().schema).to_lowercase();
                for wort in ["geheim", "nachtbund", "bund00001", "tunnel", "orlok", "kelch", "1251", "altstand", "konto0001"] {
                    assert!(!alles.contains(wort), "„{wort}“ steht in {alles}");
                }
                assert_eq!(alles.contains("für anna."), stelle == "st0005");
            }
            // An einer geheimen Stelle darf der Auftrag alles sehen.
            let mut wunsch = wunsch(Art::Korrektur, Some("stadt0001"));
            wunsch.absatz = Some(id("st0002"));
            assert_eq!(plane(w, &wunsch).unwrap().vorschau.blick, Blick::Alles);
        });
    }

    #[test]
    fn geheimes_im_wunschtext_ist_ein_hindernis() {
        let mut dateien = stadt(2, 3);
        // War weder im Auftrag noch verwandt und hieß früher anders.
        dateien.push(("Rat.md", artikel("rat000001", "Silberrat", "welt", "Orte", "frueher:\n- kennung: rat000002\n  titel: Wolfsrat\n", "").replace("sicht: alle", "sicht: spielleiter")));
        mit_welt(&dateien, |w| {
            let mut wunsch = wunsch(Art::Korrektur, Some("stadt0001"));
            wunsch.absatz = Some(id("st0001"));
            // `verwandte: 0` ändert nichts daran, wo nach Geheimem gesucht wird.
            wunsch.verwandte = Some(0);
            let mut e = entscheidung("Mauer", "Sie fällt durch Erdbeben.", &["stadt0001"]);
            let mut hindernis = |text: &str, wunsch: &mut Wunsch| {
                wunsch.text = text.into();
                e.status = if e.status == Status::Gilt { Status::Aufgehoben } else { Status::Gilt };
                stelle_zusammen(w, wunsch, &profil(), std::slice::from_ref(&e), Vec::new(), &REICHLICH).unwrap().vorschau.hindernis
            };
            for (text, wort) in [("Nenne das Jahr 1251.", "1251"), ("Erwähne die Nachtbundes.", "Nachtbundes"), ("Mit einem Tunnel.", "Tunnel"), ("Zeig den Kelch.", "Kelch"), ("Ein Erdbeben kommt.", "Erdbeben"), ("Die Nachtbundtreffen öffnen.", "Nachtbundtreffen"), ("Der Wolfsrat öffnet.", "Wolfsrat"), ("[x](artikel:bund00001)", "Nachtbund")] {
                let h = hindernis(text, &mut wunsch).unwrap_or_default();
                assert!(h.starts_with(&format!("Dein Text nennt „{wort}“. Das ist geheim")), "{text}: {h}");
            }
            assert_eq!(hindernis("Die drei Tore der Stadt kürzer beschreiben.", &mut wunsch), None);
            // Für eine geheime Stelle ist Geheimes im Text erlaubt.
            wunsch.absatz = Some(id("st0002"));
            assert_eq!(hindernis("Nenne den Nachtbund.", &mut wunsch), None);
        });
    }

    #[test]
    fn geheime_zahl_im_wunschtext_ist_ein_hindernis() {
        let mut dateien = stadt(0, 0);
        // Fünfzehn geheime Verwandte verdrängen den Markt aus den stärksten,
        // mitgeschickt wird er trotzdem.
        let beziehungen: String = (0..15).map(|i| format!("- art: ehe\n  ziel: spion{i:04}\n")).collect();
        dateien[0].1 = dateien[0].1.replace("beziehungen:\n", &format!("beziehungen:\n{beziehungen}")).replace("drei Tore.", "drei Tore und einen [Markt](artikel:markt0001).");
        dateien.push(("Markt.md", artikel("markt0001", "Markt", "welt", "Orte", "absaetze:\n  ma0002:\n    sicht: spielleiter\n", "<!--^ma0001-->\nSeit 1240 stehen hier 12 Buden.\n\n<!--^ma0002-->\nDarunter liegen 7.340 Münzen.")));
        for i in 0..15 {
            dateien.push((Box::leak(format!("S{i}.md").into_boxed_str()), artikel(&format!("spion{i:04}"), &format!("Spitzel {i}"), "welt", "Orte", "", "Lauscht.").replace("sicht: alle", "sicht: spielleiter")));
        }
        mit_welt(&dateien, |w| {
            assert!(!verwandte_von(w.voll, w.verlinkung, &k("stadt0001")).unwrap().iter().take(verwandte::HOECHSTENS).any(|v| v.kennung == k("markt0001")));
            let mut wunsch = wunsch(Art::Korrektur, Some("stadt0001"));
            wunsch.absatz = Some(id("st0001"));
            let mut mit = |text: &str| {
                wunsch.text = text.into();
                let p = plane(w, &wunsch).unwrap();
                assert_eq!(titel(&p), ["Ebrunn", "Zora", "Markt"]);
                p.vorschau.hindernis
            };
            for (text, zahl) in [("Nenne 1251.", "1251"), ("Im 1.251er Jahr.", "1251"), ("Es sind 7340 Stück.", "7340"), ("Es sind 7.340 Stück.", "7340")] {
                assert_eq!(mit(text), Some(format!("Dein Text nennt „{zahl}“. Das ist geheim und darf nicht in einen Auftrag für eine offene Stelle.")), "{text}");
            }
            // Offene und ganz unbekannte Zahlen sind erlaubt.
            assert_eq!(mit("Nenne 1240, die 12 Buden und 99 Türme."), None);
        });
    }

    #[test]
    fn aufgegangener_artikel_meint_den_heutigen() {
        let mut dateien = stadt(0, 0);
        dateien[0].1 = dateien[0].1.replace("beziehungen:\n", "frueher:\n- kennung: altort001\n  titel: Altort\nbeziehungen:\n");
        mit_welt(&dateien, |w| {
            let mut wunsch = wunsch(Art::Korrektur, Some("altort001"));
            wunsch.absatz = Some(id("st0001"));
            let p = plane(w, &wunsch).unwrap();
            assert_eq!(p.akte.wunsch.artikel, Some(k("stadt0001")));
            assert!(p.auftrag.text.starts_with("Schreibe Absatz 1 im Artikel „stadt0001“ neu."), "{}", p.auftrag.text);
        });
    }

    #[test]
    fn entscheidungen_gehen_nur_mit_ihren_artikeln_mit() {
        mit_welt(&stadt(1, 3), |w| {
            let gilt = entscheidung("Tore", "Es sind drei.", &["gasse0000"]);
            let mut offene = entscheidung("Mauer", "Sie ist alt.", &["stadt0001"]);
            offene.sicht = Sicht::Alle;
            let mut verraet = entscheidung("Bund", "Den Nachtbund gibt es.", &["stadt0001"]);
            verraet.sicht = Sicht::Alle;
            let mut verweist = entscheidung("Leute", "Es gibt [sie](artikel:bund00001).", &["stadt0001"]);
            verweist.sicht = Sicht::Alle;
            let mut aufgehoben = entscheidung("Alt", "Gilt nicht.", &["stadt0001"]);
            aufgehoben.status = Status::Aufgehoben;
            let alle = [gilt.clone(), offene.clone(), verraet.clone(), verweist.clone(), aufgehoben, entscheidung("Fremd", "Anderswo.", &["altstadt1"]), entscheidung("Ohne", "Kein Artikel.", &[])];
            let mut wunsch = wunsch(Art::Widerspruch, Some("stadt0001"));
            let plane = |wunsch: &Wunsch| stelle_zusammen(w, wunsch, &profil(), &alle, Vec::new(), &REICHLICH).unwrap();
            let p = plane(&wunsch);
            assert_eq!(p.akte.entscheidungen, [gilt.id.clone(), offene.id.clone(), verraet.id.clone(), verweist.id.clone()]);
            assert_eq!(p.vorschau.entscheidungen, 4);
            assert!(p.auftrag.material.iter().rev().take(4).all(|m| m.art == super::super::Materialart::Entscheidung && !m.geprueft));
            wunsch.art = Art::Korrektur;
            wunsch.absatz = Some(id("st0001"));
            assert_eq!(plane(&wunsch).akte.entscheidungen, [offene.id.clone()], "nur bekannte ohne geheimen Namen und ohne Verweis darauf");
        });
    }

    /// K7: Was in einer beschädigten Datei geheim ist, kann niemand vergleichen.
    /// Dann geht keine öffentliche Entscheidung in einen Auftrag für eine offene Stelle.
    /// Das Gemerkte erspart nur das Lesen. Ändert sich eine Datei, gilt es
    /// nicht mehr, auch bevor das Verzeichnis davon weiß.
    #[test]
    fn gemerkte_worte_gelten_nur_fuer_denselben_stand() {
        let (ort, mut v, aufbau) = welt();
        for (name, inhalt) in stadt(1, 3) {
            std::fs::write(ort.path().join(name), inhalt).unwrap();
        }
        v.aktualisiere().unwrap();
        let gemerkt = Weltworte::default();
        let worte = |v: &crate::wiki::Verzeichnis, gemerkt: Option<&Weltworte>, e: &[Entscheidung], text: &str| {
            let sicht = v.fuer(&Betrachter::Zuschauer);
            let (einst, verlinkung) = (Wikieinstellungen::default(), Verlinkung::default());
            let (voll, offen) = (Wiki::neu(v, &aufbau, ort.path()), Wiki::neu(&sicht, &aufbau, ort.path()));
            let w = Welt { bereich: k("bereich000001"), voll: &voll, offen: &offen, einst: &einst, verlinkung: &verlinkung, gemerkt };
            let (wissen, alles) = worte_der_welt(&w, e).unwrap();
            assert_eq!(gemerkt.is_none() || gemerkt.unwrap().zu(stand_der_welt(&w).unwrap()).is_some(), alles);
            (wissen.pruefe("", text, true).into_iter().map(|v| v.wort).collect::<Vec<_>>(), alles)
        };
        let text = "Ein Tunnel 1251, ein Mondstein und ein Siegelring.";
        let frisch = worte(&v, None, &[], text);
        assert_eq!(frisch, (vec!["Tunnel".to_string(), "1251".into()], true));
        for _ in 0..2 {
            assert_eq!(worte(&v, Some(&gemerkt), &[], text), frisch);
        }
        // Entscheidungen kommen jedes Mal frisch dazu und bleiben nicht hängen.
        let geheime = entscheidung("Ring", "Der Siegelring ist falsch.", &["stadt0001"]);
        assert_eq!(worte(&v, Some(&gemerkt), &[geheime], text).0, ["Tunnel", "Siegelring", "1251"]);
        assert_eq!(worte(&v, Some(&gemerkt), &[], text), frisch);
        // Das Verzeichnis kennt die Änderung noch nicht.
        let bund = ort.path().join("Bund.md");
        std::fs::write(&bund, std::fs::read_to_string(&bund).unwrap() + "\nEr hütet einen Mondstein.").unwrap();
        assert_eq!(worte(&v, Some(&gemerkt), &[], text).0, ["Tunnel", "Mondstein", "1251"]);
        // Lässt sich etwas nicht lesen, wird nichts gemerkt.
        std::fs::write(&bund, "---\nid: [\n---\nSie ist alt.").unwrap();
        assert!(!worte(&v, Some(&gemerkt), &[], text).1);
        gemerkt.vergiss();
        assert!(gemerkt.ist_leer());
    }

    #[test]
    fn beschaedigte_datei_haelt_oeffentliche_entscheidungen_zurueck() {
        let (ort, mut v, aufbau) = welt();
        for (name, inhalt) in stadt(1, 3) {
            std::fs::write(ort.path().join(name), inhalt).unwrap();
        }
        v.aktualisiere().unwrap();
        let oeffentlich = Entscheidung { sicht: Sicht::Alle, ..entscheidung("Mauer", "Sie ist alt.", &["stadt0001"]) };
        let archiv = [oeffentlich.clone(), entscheidung("Verschluss", "Nur für mich.", &["stadt0001"])];
        let mut profil = profil();
        let plane = |v: &crate::wiki::Verzeichnis, profil: &Profil, art: Art| {
            let sicht = v.fuer(&Betrachter::Zuschauer);
            let (einst, verlinkung) = (Wikieinstellungen::default(), Verlinkung::default());
            let (voll, offen) = (Wiki::neu(v, &aufbau, ort.path()), Wiki::neu(&sicht, &aufbau, ort.path()));
            let w = Welt { bereich: k("bereich000001"), voll: &voll, offen: &offen, einst: &einst, verlinkung: &verlinkung, gemerkt: None };
            let mut wunsch = Wunsch { profil: profil.id.clone(), text: "Kürzer.".into(), ..wunsch(art, Some("stadt0001")) };
            wunsch.absatz = Some(id("st0001"));
            if art == Art::Widerspruch {
                (wunsch.absatz, wunsch.text) = (None, String::new());
            }
            stelle_zusammen(&w, &wunsch, profil, &archiv, Vec::new(), &REICHLICH).unwrap()
        };
        let heil = plane(&v, &profil, Art::Kreativ);
        assert_eq!((heil.akte.entscheidungen.clone(), heil.vorschau.zurueckgehalten.len(), heil.vorschau.beschaedigt), (vec![oeffentlich.id.clone()], 0, 0));

        let zurueckgehalten = |p: &Plan| {
            assert_eq!((p.akte.entscheidungen.len(), &p.vorschau.zurueckgehalten, p.vorschau.beschaedigt), (0, &vec!["Mauer".to_string()], 1));
            assert!(!serde_json::to_string(&p.auftrag.material).unwrap().contains("Sie ist alt."));
            assert_ne!(p.vorschau.abdruck, heil.vorschau.abdruck, "das bestätigt die Spielleitung neu");
        };
        // Kaputt, nachdem das Verzeichnis sie gelesen hat, und danach auch darin.
        std::fs::write(ort.path().join("Bund.md"), "---\nid: [\n---\nSie ist alt.").unwrap();
        zurueckgehalten(&plane(&v, &profil, Art::Kreativ));
        v.aktualisiere().unwrap();
        assert_eq!(v.unlesbar().len(), 1);
        for art in [Art::Korrektur, Art::Kreativ, Art::Eigener] {
            zurueckgehalten(&plane(&v, &profil, art));
        }
        // Eine Kopie mit derselben Kennung kennt das Verzeichnis nicht als Artikel.
        std::fs::remove_file(ort.path().join("Bund.md")).unwrap();
        let datei = std::fs::read_to_string(ort.path().join("Stadt.md")).unwrap();
        std::fs::write(ort.path().join("Stadt (Kopie).md"), datei + "\nSie ist alt.").unwrap();
        v.aktualisiere().unwrap();
        assert!(v.unlesbar().is_empty());
        for art in [Art::Korrektur, Art::Kreativ, Art::Eigener] {
            let p = plane(&v, &profil, art);
            assert_eq!((p.akte.entscheidungen.len(), &p.vorschau.zurueckgehalten, p.vorschau.beschaedigt, p.vorschau.doppelt), (0, &vec!["Mauer".to_string()], 0, 1));
        }
        // Prüfen sieht ohnehin alles.
        profil.funktionen = vec![Art::Widerspruch];
        let p = plane(&v, &profil, Art::Widerspruch);
        assert_eq!(p.vorschau.doppelt, 0);
        assert_eq!((p.akte.entscheidungen.len(), p.vorschau.zurueckgehalten.len(), p.vorschau.beschaedigt), (2, 0, 0));
    }

    #[test]
    fn entscheidung_gilt_auch_fuer_den_aufgegangenen_artikel() {
        let mut dateien = stadt(0, 0);
        dateien[0].1 = dateien[0].1.replace("beziehungen:\n", "frueher:\n- kennung: altort001\n  titel: Altort\nbeziehungen:\n");
        mit_welt(&dateien, |w| {
            let e = entscheidung("Tore", "Es sind drei.", &["altort001"]);
            let p = stelle_zusammen(w, &wunsch(Art::Widerspruch, Some("stadt0001")), &profil(), std::slice::from_ref(&e), Vec::new(), &REICHLICH).unwrap();
            assert_eq!(p.akte.entscheidungen, [e.id]);
        });
    }

    /// Passen ein Eintrag und ein Artikel nicht zusammen, zeigt der Bericht beides.
    #[test]
    fn entscheidung_und_artikel_werden_beide_fundstelle() {
        use super::super::akte::Ort;
        use super::super::auswertung::{tests::{antwort, befund, befunde}, werte_aus};
        mit_welt(&stadt(0, 0), |w| {
            let mut e = entscheidung("Zahl der Tore", "Es sind vier.", &["stadt0001"]);
            e.weltjahr = Some(1250);
            let mut kurz = entscheidung("Hat die Stadt Tore?", "Nein.", &["stadt0001"]);
            kurz.begruendung = "So ist es im ganzen Land.".into();
            let archiv = [e.clone(), kurz.clone()];
            let p = stelle_zusammen(w, &wunsch(Art::Widerspruch, Some("stadt0001")), &profil(), &archiv, Vec::new(), &REICHLICH).unwrap();
            // Claude bekommt sie als Entscheidung mit Kennung und Absatznummern.
            let m = p.auftrag.material.iter().find(|m| m.kennung == e.id.als_str()).unwrap();
            assert_eq!((m.art, m.titel.as_str(), &m.angaben, m.absaetze[0].nr, m.absaetze[0].text.as_str()), (super::super::Materialart::Entscheidung, "Zahl der Tore", &vec!["Weltjahr: 1250".to_string()], 1, "Es sind vier."));
            let tor = ("stadt0001", 1, "Die Stadt hat drei Tore.");
            let b = werte_aus(&p, &antwort(&befunde(&[befund("widerspruch", &[tor, (e.id.als_str(), 1, "Es sind vier.")]), befund("widerspruch", &[tor, (kurz.id.als_str(), 1, "Nein.")]), befund("widerspruch", &[tor, (kurz.id.als_str(), 2, "So ist")])], &[]))).unwrap();
            let orte: Vec<Vec<_>> = b.funde.iter().map(|f| f.stellen.iter().map(|s| (s.ort, s.kennung.clone(), s.zitat.as_str())).collect()).collect();
            let stadt = (Ort::Absatz, k("stadt0001"), tor.2);
            assert_eq!(orte, [[stadt.clone(), (Ort::Entscheidung, e.id, "Es sind vier.")], [stadt, (Ort::Entscheidung, kurz.id, "Nein.")]], "eine kurze Entscheidung lässt sich nur ganz belegen");
            assert_eq!((b.verworfen.stellen, b.verworfen.funde), (1, 1));
        });
    }

    #[test]
    fn abdruck_bleibt_bis_sich_etwas_aendert() {
        let abdruck = |dateien: &[(&str, String)], aendern: &dyn Fn(&mut Wunsch, &mut Profil)| {
            mit_welt(dateien, |w| {
                let (mut wunsch, mut profil) = (wunsch(Art::Widerspruch, Some("stadt0001")), profil());
                aendern(&mut wunsch, &mut profil);
                stelle_zusammen(w, &wunsch, &profil, &[], Vec::new(), &REICHLICH).unwrap().vorschau.abdruck
            })
        };
        let mut dateien = stadt(6, 3);
        for (_, inhalt) in &mut dateien[2..] {
            // Beziehungen von außen stehen im Verzeichnis in zufälliger Folge.
            *inhalt = inhalt.replace("stand: Altstand\n", "stand: Altstand\nbeziehungen:\n- art: ehe\n  ziel: stadt0001\n");
        }
        let vorher = abdruck(&dateien, &|_, _| {});
        for _ in 0..4 {
            assert_eq!(abdruck(&dateien, &|_, _| {}), vorher, "neu eingelesen, nichts geändert");
        }
        assert_ne!(abdruck(&dateien, &|w, _| w.verwandte = Some(2)), vorher);
        assert_ne!(abdruck(&dateien, &|_, p| p.modell = "claude-opus-5-6".into()), vorher);
        dateien[2].1.push_str("\nNeuer Satz.\n");
        assert_ne!(abdruck(&dateien, &|_, _| {}), vorher, "ein verwandter Artikel hat sich geändert");
    }

    #[test]
    fn pruefauftrag_nimmt_keinen_eigenen_text() {
        mit_welt(&stadt(0, 0), |w| {
            let mit = |art: Art, artikel: Option<&str>, aendern: &dyn Fn(&mut Wunsch)| {
                let mut x = wunsch(art, artikel);
                aendern(&mut x);
                grund(plane(w, &x))
            };
            let stadt = Some("stadt0001");
            let text = |w: &mut Wunsch| w.text = "Tu etwas anderes.".into();
            for (meldung, teil) in [
                (mit(Art::Widerspruch, stadt, &text), "keinen eigenen Text"),
                (mit(Art::Widerspruch, None, &|_| {}), "einen Artikel"),
                (mit(Art::Widerspruch, stadt, &|w| w.absatz = Some(id("st0001"))), "keine einzelne Stelle"),
                (mit(Art::Widerspruch, stadt, &|w| w.bilder = vec!["a.png".into()]), "keine Bilder"),
                (mit(Art::Widerspruch, stadt, &|w| w.profil = "anderes".into()), "Profil kann das nicht"),
                (mit(Art::Widerspruch, stadt, &|w| w.bereich = k("anderer00001")), "anderen Arbeitsbereich"),
                (mit(Art::Widerspruch, Some("fehlt0001"), &|_| {}), "gibt es nicht mehr"),
                (mit(Art::Korrektur, stadt, &|_| {}), "die Stelle"),
                (mit(Art::Korrektur, stadt, &|w| w.absatz = Some(id("weg001"))), "Stelle gibt es nicht mehr"),
                (mit(Art::Korrektur, stadt, &|w| w.absatz = Some(id("st0004"))), "eingebettete Liste"),
                (mit(Art::Kreativ, stadt, &|w| (w.absatz, w.bilder) = (Some(id("st0001")), vec!["a.png".into()])), "keine Bilder"),
                (mit(Art::Bildbeschreibung, stadt, &|_| {}), "ein Bild"),
                (mit(Art::Bildbeschreibung, stadt, &|w| w.bilder = vec![String::new(); 11]), "Mehr als 10"),
                (mit(Art::Bildbeschreibung, stadt, &|w| w.bilder = vec!["a.png".into()]), "Nicht alle Bilder"),
                (mit(Art::Bildbeschreibung, stadt, &|w| w.bilder = vec!["a.png".into(); 2]), "zweimal"),
                (mit(Art::Eigener, stadt, &|w| w.text = " \n".into()), "Schreibe zuerst"),
                (mit(Art::Eigener, None, &|w| (w.text, w.absatz) = ("x".into(), Some(id("st0001")))), "keine einzelne Stelle"),
                (mit(Art::Bauauftrag, None, &|_| {}), "Schreibe zuerst"),
                (mit(Art::Bauauftrag, stadt, &text), "keine Artikel"),
            ] {
                assert!(meldung.contains(teil), "„{teil}“ fehlt in „{meldung}“");
            }
            let mut p = profil();
            p.modell = "claude-unbekannt".into();
            assert!(matches!(stelle_zusammen(w, &wunsch(Art::Widerspruch, stadt), &p, &[], Vec::new(), &REICHLICH), Err(Fehler::Ki(Kifehler::ModellUnbekannt(_)))));
        });
    }

    #[test]
    fn auftraege_ohne_artikel_gehen_ohne_material() {
        mit_welt(&stadt(2, 3), |w| {
            for art in [Art::Eigener, Art::Bauauftrag] {
                let mut wunsch = wunsch(art, None);
                wunsch.text = "Die Suche ist langsam.".into();
                let p = plane(w, &wunsch).unwrap();
                assert!(p.auftrag.material.is_empty() && p.auftrag.text.contains("Die Suche ist langsam."));
            }
        });
    }

    #[test]
    fn unlesbare_artikel_werden_genannt_ohne_pfad() {
        mit_welt(&stadt(3, 3), |w| {
            // Kaputt, nachdem das Verzeichnis sie gelesen hat.
            std::fs::write(w.voll.verzeichnis.datei(&k("gasse0001")).unwrap(), "kaputt").unwrap();
            let mut wunsch = wunsch(Art::Widerspruch, Some("stadt0001"));
            let p = plane(w, &wunsch).unwrap();
            assert_eq!(p.vorschau.ausgelassen, [Ausgelassen { kennung: k("gasse0001"), titel: "Gasse 0001".into(), warum: Auslassung::Unlesbar, weitere: Default::default() }]);
            assert!(!titel(&p).contains(&"Gasse 0001") && titel(&p).contains(&"Gasse 0002"));
            wunsch.artikel = Some(k("gasse0001"));
            let meldung = grund(plane(w, &wunsch));
            assert!(meldung.contains("nicht lesen") && !meldung.contains(".md"), "{meldung}");
        });
    }
}
