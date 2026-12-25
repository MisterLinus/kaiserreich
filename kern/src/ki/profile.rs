//! Die Profile der KI: was eines kann, mit welchem Modell und wie vielen
//! verwandten Artikeln. Vier liefert die App mit, weitere und geänderte sind
//! Dateien unter `ki-verwaltung/profile`.
//!
//! Eine Figur ändert nur, wie die App mit der Spielleitung spricht. In einen Auftrag geht nichts von ihr.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::abgewiesen;
use super::akte::{Art, FORMAT};
use super::ordner::{Kiordner, lies, lies_benannte};
use super::preise::preis;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::{ablage, platte};

/// Die mitgelieferten Profile, Kennung und Inhalt.
const STANDARD: &[(&str, &str)] = &[
    ("wiki-lektor", include_str!("profile/wiki-lektor.json")),
    ("bildarchivar", include_str!("profile/bildarchivar.json")),
    ("kreativ-lektor", include_str!("profile/kreativ-lektor.json")),
    ("entwicklungsassistent", include_str!("profile/entwicklungsassistent.json")),
];

fn fuenfzehn() -> u8 {
    15
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profil {
    pub format: u32,
    /// 3 bis 40 Zeichen aus a-z, 0-9 und dem Bindestrich.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub beschreibung: String,
    pub funktionen: Vec<Art>,
    pub modell: String,
    /// So viele verwandte Artikel gehen höchstens mit, 0 bis 15.
    #[serde(default = "fuenfzehn")]
    pub verwandte: u8,
    #[serde(default)]
    pub figur: Figur,
    #[serde(flatten)]
    pub weitere: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Figur {
    pub name: String,
    /// Nur `<kennung>.<endung>` in `profile/bilder`.
    pub portraet: Option<String>,
    pub hintergrund: Option<String>,
    /// Ersetzte und entfernte Bilder, deren Datei sich noch nicht löschen ließ.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alte_bilder: Vec<String>,
    /// In der Form #rrggbb. Fehlt sie, gilt die Akzentfarbe.
    pub farbe: Option<String>,
    pub emblem: Emblem,
    pub persoenlichkeit: String,
    pub sprachstil: String,
    pub begruessungen: Vec<String>,
    pub reaktionen: BTreeMap<Ereignis, String>,
    /// Je Lage ein eigenes Bild, benannt wie das Porträt (0.5.6). Die Lagen
    /// stehen als Text da, nicht in [`Ereignis`]: Apps bis 0.5.5 könnten ein
    /// Profil mit einem unbekannten Ereignis nicht mehr lesen.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub mimiken: BTreeMap<String, String>,
    /// Je Lage mehrere Sprüche (0.5.6). Fehlt die Angabe, stammt die Datei aus
    /// einer älteren App, und es gelten die mitgelieferten.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprueche: Option<BTreeMap<String, Vec<String>>>,
    pub ausfuehrlichkeit: Ausfuehrlichkeit,
    pub tonfall: Tonfall,
    #[serde(flatten)]
    pub weitere: Map<String, Value>,
}

impl Default for Figur {
    fn default() -> Self {
        Self {
            name: String::new(),
            portraet: None,
            hintergrund: None,
            alte_bilder: Vec::new(),
            farbe: None,
            emblem: Emblem::Feder,
            persoenlichkeit: String::new(),
            sprachstil: String::new(),
            begruessungen: Vec::new(),
            reaktionen: BTreeMap::new(),
            mimiken: BTreeMap::new(),
            sprueche: None,
            ausfuehrlichkeit: Ausfuehrlichkeit::Normal,
            tonfall: Tonfall::Sachlich,
            weitere: Map::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Emblem {
    Feder,
    Bild,
    Funke,
    Werkzeug,
    Buch,
    Auge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ereignis {
    Gestartet,
    Fertig,
    NichtsGefunden,
    Gescheitert,
    Angenommen,
    Abgelehnt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ausfuehrlichkeit {
    Knapp,
    Normal,
    Ausfuehrlich,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tonfall {
    Sachlich,
    Herzlich,
    Foermlich,
}

/// Die Lagen, in denen eine Figur ein eigenes Bild und eigene Sprüche hat
/// (0.5.6, „bedenken“ seit 0.5.9). Dieselbe Liste steht in `src/lib/kifigur.ts`.
pub const LAGEN: [&str; 17] = [
    "begruessung", "gestartet", "fertig", "viele_widersprueche", "widerspruch", "unklar", "hinweis", "nichts_gefunden", "gescheitert", "angenommen", "abgelehnt", "falsch_verstanden", "aendere_selbst",
    "eigener_artikel", "dritte_ablehnung", "nach_mitternacht", "bedenken",
];

/// Das Ereignis aus [`Ereignis`], zu dem eine Lage gehört.
fn ereignis_der(lage: &str) -> Option<Ereignis> {
    Some(match lage {
        "gestartet" | "eigener_artikel" => Ereignis::Gestartet,
        "fertig" | "viele_widersprueche" | "widerspruch" | "unklar" | "hinweis" => Ereignis::Fertig,
        "nichts_gefunden" => Ereignis::NichtsGefunden,
        "gescheitert" => Ereignis::Gescheitert,
        "angenommen" => Ereignis::Angenommen,
        "abgelehnt" | "falsch_verstanden" | "aendere_selbst" | "dritte_ablehnung" => Ereignis::Abgelehnt,
        _ => return None,
    })
}

/// Welches Bild einer Figur gemeint ist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Figurbild {
    Portraet,
    Hintergrund,
    /// Zu einer Lage aus [`LAGEN`].
    Mimik(String),
}

#[derive(Debug, Clone, Default)]
pub struct Profile {
    pub profile: Vec<Profil>,
    /// Dateien, die sich nicht lesen lassen oder deren Angaben nicht gehen,
    /// etwa ohne Funktion oder mit einem unbekannten Modell.
    pub unlesbar: Vec<String>,
}

/// So lang darf etwas werden, in Zeichen.
const NAME: usize = 60;
const SATZ: usize = 300;
const TEXT: usize = 2000;
/// So viele Begrüßungen hat eine Figur höchstens.
pub(super) const BEGRUESSUNGEN: usize = 20;

fn standard(id: &str) -> Option<Profil> {
    STANDARD.iter().find(|(k, _)| *k == id).map(|(_, text)| serde_json::from_str(text).expect("mitgelieferte Profile sind lesbar"))
}

/// Alle Profile, die mitgelieferten zuerst. Eine Datei gleicher Kennung gilt
/// statt des mitgelieferten. Ist sie unlesbar, gilt wieder dieses.
pub fn alle(ordner: Option<&Kiordner>) -> Ergebnis<Profile> {
    let mut aus = Profile { profile: STANDARD.iter().filter_map(|(id, _)| standard(id)).collect(), unlesbar: Vec::new() };
    let Some(ordner) = ordner else { return Ok(aus) };
    let dateien = lies_benannte(&ordner.profile(), |p: &Profil| if ist_kennung(&p.id) { &p.id } else { "" })?;
    aus.unlesbar = dateien.unlesbar;
    for p in dateien.werte.into_iter().map(entschaerft).map(ergaenze_sprueche) {
        if pruefe(&p).is_err() {
            aus.unlesbar.push(format!("{}.json", p.id));
            continue;
        }
        match aus.profile.iter_mut().find(|da| da.id == p.id) {
            Some(da) => *da = p,
            None => aus.profile.push(p),
        }
    }
    aus.unlesbar.sort();
    Ok(aus)
}

/// Eine Datei aus 0.5.0 bis 0.5.5 kennt noch keine Sprüche. Sie bekommt die
/// mitgelieferten, aber nur, wo sie keinen eigenen Satz hat.
fn ergaenze_sprueche(mut p: Profil) -> Profil {
    if p.figur.sprueche.is_none()
        && let Some(mut da) = standard(&p.id).and_then(|s| s.figur.sprueche)
    {
        da.retain(|lage, _| ereignis_der(lage).is_none_or(|e| p.figur.reaktionen.get(&e).is_none_or(|t| t.trim().is_empty())));
        p.figur.sprueche = Some(da);
    }
    p
}

/// Was von einer Datei stammt, die jeder geschrieben haben kann: Ungültige
/// Bildnamen und Farben gelten als leer, jede Funktion zählt einmal.
fn entschaerft(mut p: Profil) -> Profil {
    let mut gesehen = Vec::new();
    p.funktionen.retain(|a| !gesehen.contains(a) && { gesehen.push(*a); true });
    p.verwandte = p.verwandte.min(fuenfzehn());
    for bild in [&mut p.figur.portraet, &mut p.figur.hintergrund] {
        bild.take_if(|b| !ist_bildname(b));
    }
    p.figur.mimiken.retain(|_, b| ist_bildname(b));
    p.figur.alte_bilder.retain(|b| ist_bildname(b));
    p.figur.farbe.take_if(|f| !ist_farbe(f));
    if p.name.trim().is_empty() {
        p.name = p.id.clone();
    }
    p
}

/// 3 bis 40 Zeichen aus a-z, 0-9 und dem Bindestrich, und kein Name, den
/// Windows für Geräte benutzt.
pub fn ist_kennung(id: &str) -> bool {
    let geraet = ["con", "prn", "aux", "nul"].contains(&id) || id.len() == 4 && (id.starts_with("com") || id.starts_with("lpt")) && id.ends_with(|c: char| c.is_ascii_digit());
    (3..=40).contains(&id.len()) && id.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-')) && !geraet
}

/// Nur `<kennung>.<endung>`, nie ein Pfad.
pub fn ist_bildname(name: &str) -> bool {
    name.split_once('.').is_some_and(|(kennung, endung)| Kennung::parse(kennung).is_ok() && ["png", "jpg", "jpeg", "webp"].contains(&endung))
}

fn ist_farbe(farbe: &str) -> bool {
    farbe.strip_prefix('#').is_some_and(|f| f.len() == 6 && f.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub fn finde(ordner: Option<&Kiordner>, id: &str) -> Ergebnis<Profil> {
    alle(ordner)?.profile.into_iter().find(|p| p.id == id).ok_or_else(gibt_es_nicht)
}

fn gibt_es_nicht() -> Fehler {
    abgewiesen("Dieses Profil gibt es nicht (mehr).")
}

pub fn ist_standard(id: &str) -> bool {
    STANDARD.iter().any(|(k, _)| *k == id)
}

/// Ob zu dieser Kennung eine Datei da ist, auch eine unlesbare.
pub fn hat_datei(ordner: &Kiordner, id: &str) -> bool {
    datei(ordner, id).is_ok_and(|d| d.exists())
}

/// Prüft die Kennung, bevor aus ihr ein Pfad wird.
fn datei(ordner: &Kiordner, id: &str) -> Ergebnis<PathBuf> {
    if !ist_kennung(id) {
        return Err(abgewiesen("Die Kennung eines Profils hat 3 bis 40 Zeichen: Kleinbuchstaben ohne Umlaute, Ziffern und Bindestriche."));
    }
    Ok(ordner.profile().join(format!("{id}.json")))
}

fn pruefe(p: &Profil) -> Ergebnis<()> {
    let verlange = |gilt: bool, grund: String| if gilt { Ok(()) } else { Err(abgewiesen(grund)) };
    let laenge = |was: &str, text: &str, hoechstens: usize| verlange(text.chars().count() <= hoechstens, format!("{was} ist zu lang. Erlaubt sind {hoechstens} Zeichen."));
    verlange(!p.name.is_empty(), "Gib dem Profil einen Namen.".into())?;
    verlange(!p.funktionen.is_empty(), "Wähle mindestens eine Funktion.".into())?;
    verlange(preis(&p.modell, 0).is_some(), format!("Das Modell „{}“ kennt die App nicht.", p.modell.chars().take(NAME).collect::<String>()))?;
    verlange(p.verwandte <= fuenfzehn(), "Mehr als 15 verwandte Artikel gehen nicht mit.".into())?;
    laenge("Der Name", &p.name, NAME)?;
    laenge("Die Beschreibung", &p.beschreibung, TEXT)?;
    let f = &p.figur;
    verlange(f.farbe.as_deref().is_none_or(ist_farbe), "Eine Farbe hat die Form #rrggbb.".into())?;
    laenge("Der Name der Figur", &f.name, NAME)?;
    laenge("Die Persönlichkeit", &f.persoenlichkeit, TEXT)?;
    laenge("Der Sprachstil", &f.sprachstil, TEXT)?;
    verlange(f.begruessungen.len() <= BEGRUESSUNGEN, format!("Mehr als {BEGRUESSUNGEN} Begrüßungen gehen nicht."))?;
    f.begruessungen.iter().try_for_each(|t| laenge("Eine Begrüßung", t, SATZ))?;
    f.reaktionen.values().try_for_each(|t| laenge("Eine Reaktion", t, SATZ))?;
    f.sprueche.iter().flat_map(|s| s.values()).try_for_each(|liste| {
        verlange(liste.len() <= BEGRUESSUNGEN, format!("Mehr als {BEGRUESSUNGEN} Sprüche je Lage gehen nicht."))?;
        liste.iter().try_for_each(|t| laenge("Ein Spruch", t, SATZ))
    })
}

/// Legt ein Profil an oder ändert das mit seiner Kennung. Was eine neuere App
/// dazuschrieb, bleibt stehen. Was [`alle`] unlesbar nennt, wird nicht
/// überschrieben.
///
/// Die Bilder der Figur ändert nur [`setze_bild`]. Hier gelten immer die aus
/// der Datei: Ein Fenster mit altem Stand nähme sonst das neue Bild weg oder
/// brächte ein gelöschtes zurück.
pub fn speichere(ordner: &Kiordner, profil: Profil) -> Ergebnis<Profil> {
    lege_ab(ordner, profil, true)
}

fn lege_ab(ordner: &Kiordner, mut profil: Profil, bilder_bleiben: bool) -> Ergebnis<Profil> {
    let datei = datei(ordner, &profil.id)?;
    profil.format = FORMAT;
    profil.name = profil.name.split_whitespace().collect::<Vec<_>>().join(" ");
    pruefe(&profil)?;
    let mut profil = entschaerft(profil);
    let mut da = Figur::default();
    if datei.exists() {
        let nein = |warum: &str| abgewiesen(format!("Die Datei „{}.json“ {warum} und wird nicht überschrieben. Setze das Profil zuerst zurück.", profil.id));
        let alt = entschaerft(lies(&datei).map_err(|f| match f {
            Fehler::Gesperrt | Fehler::FormatZuNeu { .. } => f,
            _ => nein("lässt sich nicht lesen"),
        })?);
        // Gezeigt wird dann das mitgelieferte. Es darf die eigene Figur nicht ersetzen.
        if alt.id != profil.id || pruefe(&alt).is_err() {
            return Err(nein("enthält Angaben, die diese App nicht kennt,"));
        }
        ergaenze(&mut profil.weitere, alt.weitere);
        da = alt.figur;
        ergaenze(&mut profil.figur.weitere, std::mem::take(&mut da.weitere));
        if profil.figur.sprueche.is_none() {
            profil.figur.sprueche = da.sprueche.take();
        }
    }
    if bilder_bleiben {
        (profil.figur.portraet, profil.figur.hintergrund, profil.figur.mimiken, profil.figur.alte_bilder) = (da.portraet, da.hintergrund, da.mimiken, da.alte_bilder);
    }
    ordner.schreibe(&datei, &profil)?;
    Ok(profil)
}

/// Behält, was die App nicht kennt.
pub(super) fn ergaenze(neu: &mut Map<String, Value>, alt: Map<String, Value>) {
    for (k, v) in alt {
        neu.entry(k).or_insert(v);
    }
}

fn bilder(ordner: &Kiordner) -> PathBuf {
    ordner.profile().join("bilder")
}

/// Die Bilder, die nur diese Profildatei nennt. Aufgezählt wird der Ordner:
/// Was in der Datei steht, wird nie zu einem Pfad. Sie darf auch beschädigt sein.
fn eigene_bilder(ordner: &Kiordner, datei: &Path) -> Ergebnis<Vec<PathBuf>> {
    let ort = bilder(ordner);
    // Führt der Ordner als Verknüpfung woandershin, gehört nichts darin dem Profil.
    let (Ok(echt), Ok(profile)) = (ort.canonicalize(), ordner.profile().canonicalize()) else { return Ok(Vec::new()) };
    if echt != profile.join("bilder") {
        return Ok(Vec::new());
    }
    let eintraege = |o: &Path| Ok::<_, Fehler>(std::fs::read_dir(o).map_err(Fehler::datei(o))?.flatten().map(|e| e.path()));
    // `None`, wenn sich die Datei nicht mehr entschlüsseln lässt.
    let lies = |d: &Path| match ablage::lies_bytes(d) {
        Ok(b) => Ok(Some(String::from_utf8_lossy(&b).into_owned())),
        Err(Fehler::NichtEntschluesselbar(_)) => Ok(None),
        Err(f) => Err(f),
    };
    let nennt = |text: &str, bild: &Path| bild.file_name().and_then(|n| n.to_str()).is_some_and(|n| ist_bildname(n) && text.contains(&format!("\"{n}\"")));

    let Some(dies) = lies(datei)? else { return Ok(Vec::new()) };
    let mut meine: Vec<PathBuf> = eintraege(&ort)?.filter(|b| b.is_file() && nennt(&dies, b)).collect();
    // Von Hand kopierte Profile teilen sich ein Bild. Dann bleibt es.
    for anderes in eintraege(&ordner.profile())?.filter(|d| d != datei && d.extension().is_some_and(|e| e == "json")) {
        if meine.is_empty() {
            break;
        }
        // Was sie nennt, weiß dann niemand: Lieber bleibt ein Bild liegen.
        let text = lies(&anderes)?;
        meine.retain(|b| text.as_ref().is_some_and(|t| !nennt(t, b)));
    }
    Ok(meine)
}

fn loesche(bild: &Path) -> Ergebnis<()> {
    match platte::remove_file(bild) {
        Err(f) if f.kind() != std::io::ErrorKind::NotFound => Err(Fehler::datei(bild)(f)),
        _ => Ok(()),
    }
}

/// Setzt ein Bild der Figur, mit Endung und Inhalt, oder nimmt es mit `None`
/// weg. Das alte wird gelöscht, wenn es sonst kein Profil nennt. Erst gilt das
/// Profil, dann geht das Bild: Klemmt das Schreiben, ist noch alles da. Klemmt
/// das Löschen, steht das Bild in `alte_bilder` und geht beim nächsten Mal mit.
pub fn setze_bild(ordner: &Kiordner, id: &str, welches: Figurbild, bild: Option<(&str, &[u8])>) -> Ergebnis<Profil> {
    let mut profil = finde(Some(ordner), id)?;
    if matches!(&welches, Figurbild::Mimik(lage) if !LAGEN.contains(&lage.as_str())) {
        return Err(abgewiesen("Diese Lage kennt die App nicht."));
    }
    let name = bild.map(|(endung, _)| format!("{}.{endung}", Kennung::neu()));
    if name.as_deref().is_some_and(|n| !ist_bildname(n)) {
        return Err(abgewiesen("Diese Art Bild geht hier nicht."));
    }
    let f = &mut profil.figur;
    let alt = match (welches, &name) {
        (Figurbild::Portraet, _) => std::mem::replace(&mut f.portraet, name.clone()),
        (Figurbild::Hintergrund, _) => std::mem::replace(&mut f.hintergrund, name.clone()),
        (Figurbild::Mimik(lage), Some(n)) => f.mimiken.insert(lage, n.clone()),
        (Figurbild::Mimik(lage), None) => f.mimiken.remove(&lage),
    };
    if name.is_none() && alt.is_none() && f.alte_bilder.is_empty() {
        return Ok(profil);
    }
    let neu = name.zip(bild).map(|(n, (_, inhalt))| (n, inhalt));
    tausche(ordner, profil, alt.into_iter().collect(), neu.as_slice())
}

/// Schreibt neue Bilder und das Profil, dann gehen die ersetzten.
fn tausche(ordner: &Kiordner, mut profil: Profil, ersetzt: Vec<String>, neue: &[(String, &[u8])]) -> Ergebnis<Profil> {
    let datei = datei(ordner, &profil.id)?;
    let f = &mut profil.figur;
    let mut weg = std::mem::take(&mut f.alte_bilder);
    weg.extend(ersetzt);
    // Nennt die Figur es zweimal, bleibt es für die andere Stelle.
    weg.retain(|b| !f.portraet.iter().chain(&f.hintergrund).chain(f.mimiken.values()).any(|da| da == b));
    let mut alte = if hat_datei(ordner, &profil.id) { eigene_bilder(ordner, &datei)? } else { Vec::new() };
    alte.retain(|b| weg.iter().any(|w| b.ends_with(w)));

    let raeume = || neue.iter().for_each(|(n, _)| drop(platte::remove_file(bilder(ordner).join(n))));
    neue.iter().try_for_each(|(n, inhalt)| ordner.schreibe_bytes(&bilder(ordner).join(n), inhalt)).inspect_err(|_| raeume())?;
    let mut profil = lege_ab(ordner, profil, false).inspect_err(|_| raeume())?;
    alte.retain(|b| loesche(b).is_err());
    if !alte.is_empty() {
        profil.figur.alte_bilder = alte.iter().filter_map(|b| Some(b.file_name()?.to_str()?.to_string())).collect();
        profil = lege_ab(ordner, profil, false)?;
    }
    Ok(profil)
}

/// Ersetzt die Figur eines Profils ganz oder gar nicht, mit den Bildern als
/// Stelle, Endung und Inhalt. Das Profil selbst bleibt, wie es ist.
pub fn ersetze_figur(ordner: &Kiordner, id: &str, neu: Figur, inhalte: &[(Figurbild, &str, Vec<u8>)]) -> Ergebnis<Profil> {
    let mut profil = finde(Some(ordner), id)?;
    let alt = std::mem::replace(&mut profil.figur, Figur { portraet: None, hintergrund: None, mimiken: BTreeMap::new(), alte_bilder: Vec::new(), ..neu });
    profil.figur.sprueche.get_or_insert_default();
    let mut neue = Vec::new();
    for (stelle, endung, inhalt) in inhalte {
        let name = format!("{}.{endung}", Kennung::neu());
        if !ist_bildname(&name) || matches!(stelle, Figurbild::Mimik(l) if !LAGEN.contains(&l.as_str())) {
            return Err(abgewiesen("Eines der Bilder geht hier nicht."));
        }
        match stelle {
            Figurbild::Portraet => profil.figur.portraet = Some(name.clone()),
            Figurbild::Hintergrund => profil.figur.hintergrund = Some(name.clone()),
            Figurbild::Mimik(lage) => drop(profil.figur.mimiken.insert(lage.clone(), name.clone())),
        }
        neue.push((name, inhalt.as_slice()));
    }
    profil.figur.alte_bilder = alt.alte_bilder;
    let ersetzt = alt.portraet.into_iter().chain(alt.hintergrund).chain(alt.mimiken.into_values()).collect();
    tausche(ordner, profil, ersetzt, &neue)
}

/// Nimmt nur Sprüche dazu, die es in der Figur noch nicht gibt. Alles andere
/// bleibt, auch die Bilder. Die Zahl sagt, wie viele dazukamen; was über die
/// Höchstzahl einer Lage geht, bleibt draußen.
pub fn nimm_sprueche_dazu(ordner: &Kiordner, id: &str, neu: &Figur) -> Ergebnis<(Profil, usize)> {
    let mut profil = finde(Some(ordner), id)?;
    let mut dazu = 0;
    let mut mische = |da: &mut Vec<String>, neue: &[String]| {
        for t in neue {
            if da.len() < BEGRUESSUNGEN && !da.iter().any(|d| d.trim() == t.trim()) {
                da.push(t.clone());
                dazu += 1;
            }
        }
    };
    mische(&mut profil.figur.begruessungen, &neu.begruessungen);
    let sprueche = profil.figur.sprueche.get_or_insert_default();
    for (lage, neue) in neu.sprueche.iter().flatten() {
        mische(sprueche.entry(lage.clone()).or_default(), neue);
    }
    if dazu == 0 {
        return Ok((profil, 0));
    }
    Ok((speichere(ordner, profil)?, dazu))
}

/// Ein mitgeliefertes ist danach wieder, wie es war. Die Bilder der Figur
/// gehen mit. Eine Datei aus einer neueren App bleibt liegen.
pub fn entferne(ordner: &Kiordner, id: &str) -> Ergebnis<()> {
    let datei = datei(ordner, id)?;
    if !datei.exists() {
        return if ist_standard(id) { Ok(()) } else { Err(gibt_es_nicht()) };
    }
    if let Err(f @ (Fehler::Gesperrt | Fehler::FormatZuNeu { .. })) = lies::<Profil>(&datei) {
        return Err(f);
    }
    // Erst die Bilder: Klemmt eines, ist das Profil noch da, und es geht noch einmal.
    eigene_bilder(ordner, &datei)?.iter().try_for_each(|b| loesche(b))?;
    platte::remove_file(&datei).map_err(Fehler::datei(&datei))
}

/// Eine vergebene Kennung wird abgewiesen, Bilder werden geleert.
pub fn aus_datei(ordner: &Kiordner, inhalt: &str) -> Ergebnis<Profil> {
    // Nur die Stelle: Der Text des Fehlers zitiert sonst den Inhalt.
    let unlesbar = |e: serde_json::Error| abgewiesen(format!("Diese Datei ist kein Profil, oder darin ist ein Fehler (Zeile {}, Spalte {}).", e.line(), e.column()));
    let inhalt = inhalt.trim_start_matches('\u{feff}');
    let format = serde_json::from_str::<Value>(inhalt).map_err(unlesbar)?.get("format").and_then(Value::as_u64).unwrap_or_default();
    if format > u64::from(FORMAT) {
        return Err(Fehler::FormatZuNeu { gefunden: u32::try_from(format).unwrap_or(u32::MAX), bekannt: FORMAT });
    }
    let profil: Profil = serde_json::from_str(inhalt).map_err(unlesbar)?;
    if ist_standard(&profil.id) || datei(ordner, &profil.id)?.exists() {
        return Err(abgewiesen(if ist_standard(&profil.id) {
            "Dieses Profil gibt es schon, die App bringt es mit. Ändern kannst du es auf seiner Seite."
        } else {
            "Dieses Profil gibt es schon. Lösche zuerst das vorhandene, wenn du es ersetzen willst."
        }));
    }
    speichere(ordner, profil)
}

/// Welches Profil eine Stelle neu schreibt: das des Berichts, wenn es das kann,
/// sonst der Wiki-Lektor, sonst das erste, das es kann. Auch der Wiki-Lektor
/// lässt sich ändern und kann die Funktion verlieren.
pub fn zum_neuschreiben<'a>(alle: &'a [Profil], aus: &str) -> Option<&'a Profil> {
    let kann = |id: &str| alle.iter().find(|p| p.id == id && p.funktionen.contains(&Art::Korrektur));
    kann(aus).or_else(|| kann("wiki-lektor")).or_else(|| alle.iter().find(|p| p.funktionen.contains(&Art::Korrektur)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn der_wiki_lektor_ist_dabei() {
        let p = finde(None, "wiki-lektor").unwrap();
        assert_eq!((p.format, p.verwandte, p.figur.emblem), (super::super::akte::FORMAT, 15, Emblem::Feder));
        assert_eq!(p.funktionen, [Art::Widerspruch, Art::Korrektur, Art::Eigener]);
        assert!(super::super::preise::preis(&p.modell, 0).is_some());
        assert!(p.weitere.is_empty(), "{:?}", p.weitere);
        assert!(alle(None).unwrap().profile.iter().all(|p| ist_standard(&p.id)));
        assert!(!ist_standard("gibt-es-nicht") && finde(None, "gibt-es-nicht").is_err());
    }

    #[test]
    fn vier_profile_koennen_zusammen_alles() {
        let alle = alle(None).unwrap().profile;
        let soll: [(&str, &[Art]); 4] = [
            ("wiki-lektor", &[Art::Widerspruch, Art::Korrektur, Art::Eigener]),
            ("bildarchivar", &[Art::Bildbeschreibung, Art::Eigener]),
            ("kreativ-lektor", &[Art::Kreativ, Art::Eigener]),
            ("entwicklungsassistent", &[Art::Bauauftrag, Art::Eigener]),
        ];
        assert_eq!(alle.iter().map(|p| (p.id.as_str(), &p.funktionen[..])).collect::<Vec<_>>(), soll);
        for (p, (id, _)) in alle.iter().zip(STANDARD) {
            assert_eq!((p.id.as_str(), p.format), (*id, super::super::akte::FORMAT));
            assert_eq!(p.modell, "claude-sonnet-5-6");
            assert!(p.weitere.is_empty() && p.verwandte <= 15 && !p.beschreibung.is_empty(), "{id}");
        }
    }

    /// K21: Eigene Figuren stehen nie im Code, also auch nicht im Repository.
    #[test]
    fn mitgelieferte_profile_sind_neutral() {
        let alle = alle(None).unwrap().profile;
        assert_eq!(alle.iter().map(|p| p.figur.emblem).collect::<Vec<_>>(), [Emblem::Feder, Emblem::Bild, Emblem::Funke, Emblem::Werkzeug]);
        for p in &alle {
            let f = &p.figur;
            assert_eq!((&f.portraet, &f.hintergrund, &f.farbe, f.name.as_str()), (&None, &None, &None, ""), "{}", p.id);
            // Stimmen haben nur die drei mit Sprüchen. Den Wiki-Lektor spricht eine eigene Figur.
            let stimme = f.sprueche.is_some();
            assert_eq!((stimme, f.tonfall), (p.id != "wiki-lektor", Tonfall::Sachlich));
            assert_eq!(f.ausfuehrlichkeit, if stimme { Ausfuehrlichkeit::Ausfuehrlich } else { Ausfuehrlichkeit::Normal });
            if let Some(s) = &f.sprueche {
                // F4: mindestens sechs je Lage, die bei ihm vorkommt.
                let lagen = ["gestartet", "fertig", "nichts_gefunden", "gescheitert", "angenommen", "abgelehnt", "falsch_verstanden", "aendere_selbst"];
                assert!(s.len() == lagen.len() && lagen.iter().all(|l| s[*l].len() >= 6) && f.begruessungen.len() >= 6, "{}", p.id);
            }
            assert!(!f.begruessungen.is_empty() && f.reaktionen.is_empty() && f.weitere.is_empty(), "{:?}", f.weitere);
            pruefe(p).unwrap();
        }
        let dateien = std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ki/profile")).unwrap();
        let mut namen: Vec<String> = dateien.map(|d| d.unwrap().file_name().into_string().unwrap()).collect();
        namen.sort();
        assert_eq!(namen, ["bildarchivar.json", "entwicklungsassistent.json", "kreativ-lektor.json", "wiki-lektor.json"], "genau vier und kein Bild");
    }

    /// F11: Eigene Sätze aus einer älteren App gelten weiter, neue kommen nur dazu.
    #[test]
    fn altes_profil_behaelt_seine_saetze() {
        let (_tmp, ordner) = leer();
        let mut p = standard("bildarchivar").unwrap();
        (p.figur.sprueche, p.figur.begruessungen) = (None, vec!["Meine.".into()]);
        p.figur.reaktionen.insert(Ereignis::Abgelehnt, "Mein Nein.".into());
        speichere(&ordner, p).unwrap();
        let f = finde(Some(&ordner), "bildarchivar").unwrap().figur;
        assert_eq!((f.begruessungen, f.reaktionen.len()), (vec!["Meine.".to_string()], 1));
        let s = f.sprueche.unwrap();
        assert!(s.contains_key("fertig") && !s.contains_key("abgelehnt") && !s.contains_key("falsch_verstanden"));
    }

    /// F12: Eine App bis 0.5.5 liest die Datei und behält beim Speichern, was sie nicht kennt.
    #[test]
    fn aeltere_app_zerstoert_nichts() {
        #[derive(Serialize, Deserialize)]
        struct AlteFigur {
            name: String,
            portraet: Option<String>,
            reaktionen: BTreeMap<Ereignis, String>,
            #[serde(flatten)]
            weitere: Map<String, Value>,
        }
        let (_tmp, ordner) = leer();
        setze_bild(&ordner, "wiki-lektor", Figurbild::Mimik("unklar".into()), Some(("png", b"x"))).unwrap();
        let neu = Figur { sprueche: Some([("unklar".to_string(), vec!["Hm.".to_string()])].into()), ..Figur::default() };
        let p = nimm_sprueche_dazu(&ordner, "wiki-lektor", &neu).unwrap().0;
        let alt: AlteFigur = serde_json::from_value(serde_json::to_value(&p.figur).unwrap()).unwrap();
        assert_eq!(serde_json::from_value::<Figur>(serde_json::to_value(alt).unwrap()).unwrap(), p.figur);
    }

    /// F8 und F9: ganz oder gar nicht, und dazunehmen lässt alles stehen.
    #[test]
    fn figur_ersetzen_und_sprueche_dazunehmen() {
        let (_tmp, ordner) = leer();
        let zahl = || std::fs::read_dir(bilder(&ordner)).map_or(0, |d| d.count());
        let mimik = |l: &str| Figurbild::Mimik(l.into());
        let neu = |satz: &str| Figur { name: "Tinka".into(), sprueche: Some([("fertig".to_string(), vec![satz.to_string()])].into()), ..Figur::default() };
        let p = ersetze_figur(&ordner, "wiki-lektor", neu("Eins."), &[(Figurbild::Portraet, "png", b"a".to_vec()), (mimik("fertig"), "png", b"b".to_vec())]).unwrap();
        assert_eq!((p.name.as_str(), p.figur.name.as_str(), p.figur.mimiken.len(), zahl()), ("Wiki-Lektor", "Tinka", 1, 2));

        // Ein Bild geht nicht: Die alte Figur bleibt, und nichts liegt herum.
        assert!(ersetze_figur(&ordner, "wiki-lektor", neu("Zwei."), &[(Figurbild::Portraet, "png", b"c".to_vec()), (mimik("froh"), "png", b"d".to_vec())]).is_err());
        assert!(ersetze_figur(&ordner, "wiki-lektor", Figur { farbe: Some("rot".into()), ..neu("Zwei.") }, &[(Figurbild::Portraet, "png", b"c".to_vec())]).is_err());
        assert_eq!((finde(Some(&ordner), "wiki-lektor").unwrap(), zahl()), (p.clone(), 2));

        let (dazu, n) = nimm_sprueche_dazu(&ordner, "wiki-lektor", &Figur { name: "Anders".into(), begruessungen: vec!["Hallo.".into()], ..neu("Zwei.") }).unwrap();
        assert_eq!((n, dazu.figur.name.as_str(), &dazu.figur.portraet, &dazu.figur.mimiken), (2, "Tinka", &p.figur.portraet, &p.figur.mimiken));
        assert_eq!(dazu.figur.sprueche.unwrap()["fertig"], ["Eins.", "Zwei."]);
        assert_eq!(nimm_sprueche_dazu(&ordner, "wiki-lektor", &neu("Zwei.")).unwrap().1, 0, "doppelt zählt nicht");

        let p = ersetze_figur(&ordner, "wiki-lektor", neu("Drei."), &[(mimik("unklar"), "png", b"e".to_vec())]).unwrap();
        assert_eq!((p.figur.portraet, p.figur.mimiken.len(), zahl()), (None, 1, 1), "die alten Bilder sind weg");
        entferne(&ordner, "wiki-lektor").unwrap();
        assert_eq!(zahl(), 0);
    }

    #[test]
    fn beispielprofil_ist_lesbar_und_neu() {
        let p: Profil = serde_json::from_str(include_str!("../../../docs/beispiel-ki-profil.json")).unwrap();
        assert!(!ist_standard(&p.id) && p.weitere.is_empty(), "{:?}", p.weitere);
        assert!(super::super::preise::preis(&p.modell, 0).is_some() && !p.funktionen.is_empty());
        assert_eq!((p.figur.emblem, p.figur.reaktionen.len(), p.figur.portraet), (Emblem::Buch, 2, None));
    }

    #[test]
    fn neu_schreibt_wer_es_kann() {
        let mut alle = alle(None).unwrap().profile;
        let wer = |alle: &[Profil], aus: &str| zum_neuschreiben(alle, aus).map(|p| p.id.clone());
        for aus in ["wiki-lektor", "kreativ-lektor", "gibt-es-nicht-mehr"] {
            assert_eq!(wer(&alle, aus).as_deref(), Some("wiki-lektor"), "{aus}");
        }
        alle.push(Profil { id: "chronist".into(), ..alle[0].clone() });
        assert_eq!(wer(&alle, "chronist").as_deref(), Some("chronist"));
        // Ein geänderter Wiki-Lektor kann es vielleicht nicht mehr.
        alle[0].funktionen = vec![Art::Widerspruch];
        assert_eq!(wer(&alle, "wiki-lektor").as_deref(), Some("chronist"));
        alle.pop();
        assert_eq!(wer(&alle, "wiki-lektor"), None);
    }

    /// Ein leerer Datenordner ohne Schutz.
    fn leer() -> (tempfile::TempDir, Kiordner) {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&crate::datenordner::Datenordner::neu(tmp.path())).unwrap();
        (tmp, ordner)
    }

    const BEISPIEL: &str = include_str!("../../../docs/beispiel-ki-profil.json");

    /// K10: Die Datei hinein, und ein Auftrag damit läuft durch.
    #[test]
    fn fuenftes_profil_ueber_eine_datei() {
        use super::super::auswertung::tests::{antwort, befunde};
        use super::super::plan::tests::{mit_welt, wunsch};
        use super::super::{ablauf::Rahmen, akte::Aktenstand, kosten::Kostenbuch, lauf, plan, preise::DOLLAR, probe::Nachgestellt};
        let (tmp, ordner) = leer();
        let mit_kopf = format!("\u{feff}{BEISPIEL}");
        let p = aus_datei(&ordner, &mit_kopf).unwrap();
        assert!(aus_datei(&ordner, &mit_kopf).unwrap_err().to_string().contains("gibt es schon"));
        // Auch von Hand hineingelegt genügt.
        std::fs::write(ordner.profile().join("zweites.json"), BEISPIEL.replace("\"chronist\"", "\"zweites\"")).unwrap();
        let da = alle(Some(&ordner)).unwrap();
        assert_eq!(da.profile.iter().map(|p| p.id.as_str()).collect::<Vec<_>>()[4..], ["chronist", "zweites"]);
        assert!(da.unlesbar.is_empty());
        for id in ["chronist", "zweites"] {
            let profil = finde(Some(&ordner), id).unwrap();
            assert_eq!(Profil { id: p.id.clone(), ..profil.clone() }, p);
            mit_welt(&[], |w| {
                let wunsch = super::super::akte::Wunsch { profil: id.into(), ..wunsch(Art::Widerspruch, Some("zora00001")) };
                let plan = plan::stelle_zusammen(w, &wunsch, &profil, &[], Vec::new(), &plan::Grenzen { auftrag: DOLLAR, frei: DOLLAR }).unwrap();
                let (nein, zweck) = (std::sync::atomic::AtomicBool::new(false), format!("profil:{id}"));
                let akte = lauf::frage(&Nachgestellt::mit_antworten(vec![antwort(&befunde(&[], &[]))]), &Kostenbuch::neu(tmp.path()), plan, &Rahmen { zweck: &zweck, zugesagt: None, deckel: None, geduldig: true, abbruch: &nein, warte: &|_| {} });
                assert_eq!((akte.stand, akte.profil_name.as_str(), akte.wunsch.profil.as_str()), (Aktenstand::Fertig, "Chronist", id));
            });
        }
        entferne(&ordner, "zweites").unwrap();
        assert!(entferne(&ordner, "zweites").is_err() && finde(Some(&ordner), "zweites").is_err());
    }

    #[test]
    fn unlesbares_profil_wird_genannt() {
        let (_tmp, ordner) = leer();
        let lege = |name: &str, inhalt: &str| {
            std::fs::create_dir_all(ordner.profile()).unwrap();
            std::fs::write(ordner.profile().join(name), inhalt).unwrap();
        };
        lege("anders.json", BEISPIEL);
        lege("kaputt.json", "{");
        lege("kann-mehr.json", &BEISPIEL.replace("\"chronist\"", "\"kann-mehr\"").replace("\"eigener\"", "\"loeschen\""));
        lege("wiki-lektor.json", "{");
        lege("bildarchivar.json", &BEISPIEL.replace("\"chronist\"", "\"bildarchivar\"").replace("\"format\": 1", "\"format\": 2"));
        let da = alle(Some(&ordner)).unwrap();
        assert_eq!(da.unlesbar, ["anders.json", "bildarchivar.json", "kann-mehr.json", "kaputt.json", "wiki-lektor.json"]);
        assert_eq!(da.profile, alle(None).unwrap().profile, "die mitgelieferten gelten weiter");

        // Nichts davon wird still überschrieben, was neuer ist, bleibt ganz liegen.
        let vorher = std::fs::read(ordner.profile().join("bildarchivar.json")).unwrap();
        for id in ["wiki-lektor", "bildarchivar"] {
            assert!(hat_datei(&ordner, id) && speichere(&ordner, finde(None, id).unwrap()).is_err());
        }
        assert!(matches!(entferne(&ordner, "bildarchivar"), Err(Fehler::FormatZuNeu { .. })));
        assert_eq!(std::fs::read(ordner.profile().join("bildarchivar.json")).unwrap(), vorher);
        entferne(&ordner, "wiki-lektor").unwrap();
        assert!(!hat_datei(&ordner, "wiki-lektor"));
        speichere(&ordner, finde(None, "wiki-lektor").unwrap()).unwrap();
    }

    /// Von Hand hineingelegt prüft sie niemand beim Speichern.
    #[test]
    fn hineingelegte_profile_werden_geprueft() {
        let (_tmp, ordner) = leer();
        std::fs::create_dir_all(ordner.profile()).unwrap();
        let lege = |id: &str, von: &str, nach: &str| {
            assert!(BEISPIEL.contains(von));
            std::fs::write(ordner.profile().join(format!("{id}.json")), BEISPIEL.replace("\"chronist\"", &format!("\"{id}\"")).replace(von, nach)).unwrap();
        };
        let funktionen = r#"["widerspruch", "korrektur", "eigener"]"#;
        lege("doppelt", funktionen, r#"["eigener", "widerspruch", "eigener"]"#);
        lege("wiki-lektor", funktionen, "[]");
        lege("gratis", "claude-sonnet-5-6", "claude-gratis");
        std::fs::write(ordner.profile().join("alt.json"), "{").unwrap();
        let da = alle(Some(&ordner)).unwrap();
        assert_eq!(da.unlesbar, ["alt.json", "gratis.json", "wiki-lektor.json"]);
        assert_eq!(da.profile.len(), 5);
        assert_eq!(da.profile[0], finde(None, "wiki-lektor").unwrap(), "das mitgelieferte gilt weiter");
        assert_eq!(da.profile[4].funktionen, [Art::Eigener, Art::Widerspruch]);
    }

    #[test]
    fn fremde_bildnamen_gelten_als_leer() {
        let (_tmp, ordner) = leer();
        std::fs::create_dir_all(ordner.profile()).unwrap();
        let boese = ["../../Welt/artikel/X.md", "..\\..\\x.png", "bild00000001.svg", "bild00000001", "C:/bild00000001.png", "bild00000001.png.exe", "bild00000001.PNG", ".png", ""];
        for name in boese {
            let datei = BEISPIEL.replace("\"portraet\": null", &format!("\"portraet\": {}", serde_json::json!(name))).replace("#8a6d3b", "red;background:url(x)");
            std::fs::write(ordner.profile().join("chronist.json"), &datei).unwrap();
            let f = finde(Some(&ordner), "chronist").unwrap().figur;
            assert_eq!((f.portraet, f.farbe), (None, None), "{name}");
            let mut p = finde(None, "wiki-lektor").unwrap();
            p.figur.hintergrund = Some(name.into());
            assert_eq!(speichere(&ordner, p).unwrap().figur.hintergrund, None, "{name}");
        }
        let mut p = finde(None, "wiki-lektor").unwrap();
        p.figur.portraet = Some("bild00000001.webp".into());
        ordner.schreibe(&ordner.profile().join("wiki-lektor.json"), &p).unwrap();
        assert_eq!(finde(Some(&ordner), "wiki-lektor").unwrap(), p, "ein gültiger bleibt");
        // Beim Speichern zählt nur, was in der Datei steht.
        let bildarchivar = finde(None, "bildarchivar").unwrap();
        assert_eq!(speichere(&ordner, Profil { figur: p.figur.clone(), ..bildarchivar }).unwrap().figur.portraet, None);
        // Aus einer fremden Datei zählt auch ein gültiger Name nicht.
        std::fs::remove_file(ordner.profile().join("chronist.json")).unwrap();
        let neu = aus_datei(&ordner, &BEISPIEL.replace("\"portraet\": null", "\"portraet\": \"bild00000001.png\"")).unwrap();
        assert_eq!(neu.figur.portraet, None);
    }

    #[test]
    fn geaendertes_standardprofil_gilt_bis_zum_zuruecksetzen() {
        let (_tmp, ordner) = leer();
        let mut p = finde(Some(&ordner), "kreativ-lektor").unwrap();
        (p.name, p.modell, p.funktionen) = ("  Mein\nLektor ".into(), "claude-opus-5-6".into(), vec![Art::Kreativ, Art::Kreativ, Art::Eigener]);
        p.weitere.insert("von_morgen".into(), 7.into());
        p.figur.weitere.insert("stimme".into(), "tief".into());
        let gespeichert = speichere(&ordner, p.clone()).unwrap();
        assert_eq!((gespeichert.name.as_str(), &gespeichert.funktionen[..]), ("Mein Lektor", &[Art::Kreativ, Art::Eigener][..]));
        // Kommt es ohne das Unbekannte zurück, bleibt dieses trotzdem stehen.
        speichere(&ordner, Profil { weitere: Map::new(), figur: Figur { weitere: Map::new(), ..gespeichert.figur.clone() }, ..gespeichert.clone() }).unwrap();
        assert_eq!(finde(Some(&ordner), "kreativ-lektor").unwrap(), gespeichert);
        let da = alle(Some(&ordner)).unwrap().profile;
        assert_eq!((da.len(), da[2].name.as_str()), (4, "Mein Lektor"), "an seinem Platz");
        assert_eq!(finde(None, "kreativ-lektor").unwrap().name, "Kreativ-Lektor");
        entferne(&ordner, "kreativ-lektor").unwrap();
        entferne(&ordner, "kreativ-lektor").unwrap();
        assert_eq!(alle(Some(&ordner)).unwrap().profile, alle(None).unwrap().profile);
    }

    #[test]
    fn ungueltige_profile_werden_abgewiesen() {
        let (_tmp, ordner) = leer();
        let mit = |aendern: &dyn Fn(&mut Profil)| {
            let mut p = Profil { id: "chronist".into(), ..finde(None, "wiki-lektor").unwrap() };
            aendern(&mut p);
            speichere(&ordner, p).unwrap_err().to_string()
        };
        for id in ["", "ab", "../x", "..\\boese", "Chronist", "chronist.json", "größe", "a/b", "con", "com1", &"x".repeat(41)] {
            assert!(mit(&|p| p.id = id.into()).contains("3 bis 40 Zeichen"), "{id}");
            assert!(entferne(&ordner, id).is_err() && !hat_datei(&ordner, id));
        }
        for (meldung, teil) in [
            (mit(&|p| p.name = " \n".into()), "einen Namen"),
            (mit(&|p| p.name = "x".repeat(61)), "zu lang"),
            (mit(&|p| p.funktionen.clear()), "eine Funktion"),
            (mit(&|p| p.modell = "claude-gratis".into()), "kennt die App nicht"),
            (mit(&|p| p.verwandte = 16), "Mehr als 15"),
            (mit(&|p| p.figur.farbe = Some("#12345g".into())), "#rrggbb"),
            (mit(&|p| p.figur.farbe = Some("#ää1".into())), "#rrggbb"),
            (mit(&|p| p.figur.begruessungen = vec!["Hallo".into(); 21]), "Mehr als 20"),
            (mit(&|p| p.figur.reaktionen = [(Ereignis::Fertig, "x".repeat(301))].into()), "Reaktion"),
        ] {
            assert!(meldung.contains(teil), "„{teil}“ fehlt in „{meldung}“");
        }
        assert!(!ordner.profile().exists(), "nichts davon entstand");
        let fehler = |inhalt: &str| aus_datei(&ordner, inhalt).unwrap_err();
        assert!(!fehler(&BEISPIEL.replace("\"eigener\"", "\"Geheimplan\"")).to_string().contains("Geheimplan"), "zitiert nichts");
        assert!(matches!(fehler(&BEISPIEL.replace("\"format\": 1", "\"format\": 9")), Fehler::FormatZuNeu { gefunden: 9, .. }));
        assert!(fehler(&BEISPIEL.replace("\"chronist\"", "\"wiki-lektor\"")).to_string().contains("gibt es schon"));
        assert!(fehler(&BEISPIEL.replace("\"chronist\"", "\"../../x\"")).to_string().contains("3 bis 40"));
        assert!(!ordner.profile().exists());
    }

    fn namen(ordner: &Kiordner) -> Vec<String> {
        let mut da: Vec<String> = std::fs::read_dir(bilder(ordner)).map(|e| e.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()).unwrap_or_default();
        da.sort();
        da
    }

    #[test]
    fn bilder_der_figur_setzen_ersetzen_und_entfernen() {
        let (_tmp, ordner) = leer();
        let setze = |id: &str, welches, bild| setze_bild(&ordner, id, welches, bild);
        assert_eq!(setze("wiki-lektor", Figurbild::Portraet, None).unwrap(), finde(None, "wiki-lektor").unwrap());
        assert!(!hat_datei(&ordner, "wiki-lektor"), "wo nichts war, ändert sich nichts");

        let eins = setze("wiki-lektor", Figurbild::Portraet, Some(("png", b"eins"))).unwrap().figur.portraet.unwrap();
        let grund = setze("wiki-lektor", Figurbild::Hintergrund, Some(("jpg", b"grund"))).unwrap().figur;
        assert_eq!(grund.portraet.as_ref(), Some(&eins));
        let zwei = setze("wiki-lektor", Figurbild::Portraet, Some(("png", b"zwei"))).unwrap();
        let neu = zwei.figur.portraet.clone().unwrap();
        let mut soll = vec![neu.clone(), grund.hintergrund.clone().unwrap()];
        soll.sort();
        assert_eq!(namen(&ordner), soll, "das alte ist weg");
        assert_eq!(std::fs::read(bilder(&ordner).join(&neu)).unwrap(), b"zwei");

        // Ein Fenster mit altem Stand nimmt das neue Bild nicht weg.
        for alt in [Some(eins), None] {
            let mut p = zwei.clone();
            (p.name, p.figur.portraet) = ("Anders".into(), alt);
            let p = speichere(&ordner, p).unwrap();
            assert_eq!((p.name.as_str(), p.figur.portraet.as_ref()), ("Anders", Some(&neu)));
        }

        let ohne = setze("wiki-lektor", Figurbild::Portraet, None).unwrap();
        assert_eq!((&ohne.figur.portraet, &ohne.figur.hintergrund, namen(&ordner)), (&None, &grund.hintergrund, vec![grund.hintergrund.clone().unwrap()]));
        assert_eq!(finde(Some(&ordner), "wiki-lektor").unwrap(), ohne);
        // Ein altes Fenster bringt das entfernte auch nicht zurück.
        assert_eq!(speichere(&ordner, zwei).unwrap().figur, ohne.figur);

        assert!(setze("wiki-lektor", Figurbild::Portraet, Some(("exe", b"x"))).is_err());
        assert!(setze("gibt-es-nicht", Figurbild::Portraet, Some(("png", b"x"))).is_err());
        assert!(setze("../wiki-lektor", Figurbild::Portraet, Some(("png", b"x"))).is_err());
        assert_eq!(namen(&ordner).len(), 1, "abgewiesen heißt: nichts geschrieben");
        // Auch nicht, wenn sich die Profildatei nicht überschreiben lässt.
        std::fs::write(ordner.profile().join("bildarchivar.json"), "{").unwrap();
        assert!(setze("bildarchivar", Figurbild::Portraet, Some(("png", b"x"))).is_err());
        assert_eq!(namen(&ordner).len(), 1);
    }

    /// Hält eine Datei so offen, wie es ein anderes Programm tut: lesen geht, ändern nicht.
    #[cfg(windows)]
    fn halte(datei: &Path) -> std::fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().read(true).share_mode(1).open(datei).unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn gesperrtes_altes_bild_geht_spaeter_mit() {
        let setze = |ordner: &Kiordner, bild| setze_bild(ordner, "wiki-lektor", Figurbild::Portraet, bild).unwrap().figur;
        type Danach<'a> = &'a dyn Fn(&Kiordner);
        let danach: [(&str, usize, Danach); 3] = [
            ("noch ein Bild", 1, &|o| drop(setze(o, Some(("png", b"drei"))))),
            ("entfernen", 0, &|o| drop(setze(o, None))),
            ("zurücksetzen", 0, &|o| entferne(o, "wiki-lektor").unwrap()),
        ];
        for (was, uebrig, tu) in danach {
            for ersetzt in [true, false] {
                let (_tmp, ordner) = leer();
                let alt = setze(&ordner, Some(("png", b"eins"))).portraet.unwrap();
                let griff = halte(&bilder(&ordner).join(&alt));
                let f = setze(&ordner, ersetzt.then_some(("png", b"zwei")));
                assert_eq!((f.portraet.is_some(), &f.alte_bilder[..]), (ersetzt, &[alt.clone()][..]), "{was}");
                // Auch über ein Fenster hinweg, das davon nichts weiß.
                let mut p = finde(Some(&ordner), "wiki-lektor").unwrap();
                p.figur.alte_bilder.clear();
                assert_eq!(speichere(&ordner, p).unwrap().figur.alte_bilder, [alt.clone()]);
                drop(griff);
                tu(&ordner);
                assert_eq!(namen(&ordner).len(), uebrig, "{was}");
                assert!(finde(Some(&ordner), "wiki-lektor").unwrap().figur.alte_bilder.is_empty(), "{was}");
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn klemmt_die_profildatei_bleibt_das_bild() {
        let (_tmp, ordner) = leer();
        let bild = setze_bild(&ordner, "wiki-lektor", Figurbild::Portraet, Some(("png", b"eins"))).unwrap().figur.portraet.unwrap();
        let griff = halte(&ordner.profile().join("wiki-lektor.json"));
        for neu in [None, Some(("png", &b"zwei"[..]))] {
            assert!(setze_bild(&ordner, "wiki-lektor", Figurbild::Portraet, neu).is_err());
            assert_eq!(namen(&ordner), [bild.clone()]);
        }
        drop(griff);
        setze_bild(&ordner, "wiki-lektor", Figurbild::Portraet, None).unwrap();
        assert!(namen(&ordner).is_empty());
    }

    /// Etwa von einem Gerät mit neuerer App: Die Seite zeigt dann das
    /// mitgelieferte, und das darf die eigene Figur nicht ersetzen.
    #[test]
    fn was_die_app_nicht_kennt_wird_nicht_ueberschrieben() {
        let (_tmp, ordner) = leer();
        let datei = ordner.profile().join("wiki-lektor.json");
        for (von, nach) in [("claude-sonnet-5-6", "claude-neu-9"), ("\"wiki-lektor\"", "\"anders\"")] {
            let p = Profil { figur: eigene_figur(FIGURWORT), ..finde(None, "wiki-lektor").unwrap() };
            std::fs::create_dir_all(ordner.profile()).unwrap();
            let inhalt = serde_json::to_string(&p).unwrap().replace(von, nach);
            std::fs::write(&datei, &inhalt).unwrap();
            assert_eq!(alle(Some(&ordner)).unwrap().unlesbar, ["wiki-lektor.json"]);
            let gezeigt = finde(Some(&ordner), "wiki-lektor").unwrap();
            assert!(speichere(&ordner, gezeigt).unwrap_err().to_string().contains("zuerst zurück"), "{nach}");
            for bild in [None, Some(("png", &b"x"[..]))] {
                let geht = setze_bild(&ordner, "wiki-lektor", Figurbild::Portraet, bild).is_ok();
                assert_eq!(geht, bild.is_none(), "wo nichts gezeigt wird, gibt es nichts zu entfernen");
            }
            assert_eq!((std::fs::read_to_string(&datei).unwrap(), namen(&ordner).len()), (inhalt, 0), "{nach}");
            entferne(&ordner, "wiki-lektor").unwrap();
        }
    }

    #[test]
    fn mit_dem_profil_gehen_nur_seine_bilder() {
        let (tmp, ordner) = leer();
        aus_datei(&ordner, BEISPIEL).unwrap();
        let bild = |id: &str, welches: Figurbild| {
            let f = setze_bild(&ordner, id, welches.clone(), Some(("png", b"x"))).unwrap().figur;
            if welches == Figurbild::Portraet { f.portraet.unwrap() } else { f.hintergrund.unwrap() }
        };
        bild("chronist", Figurbild::Portraet);
        let geteilt = bild("chronist", Figurbild::Hintergrund);
        let fremdes = bild("wiki-lektor", Figurbild::Portraet);
        // Eine Kopie von Hand nennt eines der Bilder auch.
        let mut kopie = finde(Some(&ordner), "chronist").unwrap();
        (kopie.id, kopie.figur.portraet) = ("kopie".into(), None);
        ordner.schreibe(&ordner.profile().join("kopie.json"), &kopie).unwrap();
        // Was niemand nennt, ist vielleicht erst halb vom anderen Gerät da.
        std::fs::write(bilder(&ordner).join("bild00000001.png"), "x").unwrap();
        entferne(&ordner, "chronist").unwrap();
        let mut soll = vec![geteilt.clone(), fremdes.clone(), "bild00000001.png".into()];
        soll.sort();
        assert_eq!(namen(&ordner), soll);
        entferne(&ordner, "kopie").unwrap();
        assert!(!namen(&ordner).contains(&geteilt));

        // Auch beim Zurücksetzen einer beschädigten Datei.
        let datei = ordner.profile().join("wiki-lektor.json");
        let halb = std::fs::read_to_string(&datei).unwrap();
        std::fs::write(&datei, halb.trim_end().trim_end_matches('}')).unwrap();
        entferne(&ordner, "wiki-lektor").unwrap();
        assert_eq!(namen(&ordner), ["bild00000001.png"]);
        assert_eq!(finde(Some(&ordner), "wiki-lektor").unwrap(), finde(None, "wiki-lektor").unwrap());

        // Was eine Datei sonst nennt, bleibt, wo es ist.
        let draussen = [tmp.path().join("bild00000002.png"), ordner.profile().join("bild00000002.png"), bilder(&ordner).join("notiz.txt")];
        for d in &draussen {
            std::fs::write(d, "x").unwrap();
        }
        for name in ["../bild00000002.png", "../../../bild00000002.png", "..\\bild00000002.png", "bild00000002.png", "notiz.txt", draussen[0].to_str().unwrap()] {
            std::fs::write(ordner.profile().join("chronist.json"), BEISPIEL.replace("\"portraet\": null", &format!("\"portraet\": {}", serde_json::json!(name)))).unwrap();
            setze_bild(&ordner, "chronist", Figurbild::Portraet, None).unwrap();
            entferne(&ordner, "chronist").unwrap();
            assert!(draussen.iter().all(|d| d.is_file()), "{name}");
        }
    }

    /// Ein eigenes Wort in jedem Feld, in dem etwas stehen kann.
    fn eigene_figur(wort: &str) -> Figur {
        use Ereignis::*;
        Figur {
            name: wort.into(),
            farbe: Some("#a1b2c3".into()),
            emblem: Emblem::Auge,
            persoenlichkeit: wort.into(),
            sprachstil: wort.into(),
            begruessungen: vec![wort.into()],
            reaktionen: [Gestartet, Fertig, NichtsGefunden, Gescheitert, Angenommen, Abgelehnt].map(|e| (e, wort.to_string())).into(),
            ausfuehrlichkeit: Ausfuehrlichkeit::Ausfuehrlich,
            tonfall: Tonfall::Herzlich,
            weitere: [("stimme".to_string(), Value::from(wort))].into_iter().collect(),
            ..Default::default()
        }
    }

    const FIGURWORT: &str = "Quastenflosser";

    /// K21: Nichts von einer Figur kommt ins Paket, ins Archiv oder in die Cloud.
    #[test]
    fn figur_fehlt_im_spielerpaket() {
        use crate::cloud::Wer;
        use crate::spielerpaket::tests::{JETZT, auspacken, welt};
        let w = welt();
        let ordner = Kiordner::neu(&w.daten).unwrap();
        let teile = || w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap().teile.into_iter().map(|t| (t.id, t.pfad)).collect::<Vec<_>>();
        let cloud = || [Wer::Spielleitung, Wer::Spieler(w.konto.clone())].map(|wer| serde_json::to_string(&w.daten.cloudstand(&wer, &Default::default()).unwrap()).unwrap());
        let vorher = (teile(), cloud());
        assert!(!vorher.0.is_empty());

        aus_datei(&ordner, BEISPIEL).unwrap();
        let mut bilder = Vec::new();
        for id in ["wiki-lektor", "chronist"] {
            speichere(&ordner, Profil { figur: eigene_figur(FIGURWORT), ..finde(Some(&ordner), id).unwrap() }).unwrap();
            for welches in [Figurbild::Portraet, Figurbild::Hintergrund] {
                setze_bild(&ordner, id, welches, Some(("png", FIGURWORT.as_bytes()))).unwrap();
            }
            let f = finde(Some(&ordner), id).unwrap().figur;
            assert_eq!(f.name, FIGURWORT);
            bilder.extend([f.portraet.unwrap(), f.hintergrund.unwrap()]);
        }
        assert!(crate::krypto::datei_ist_verschluesselt(&super::bilder(&ordner).join(&bilder[0])));

        let paket = w.daten.erstelle_spielerpaket(&w.konto, &w._tmp.path().join("Pakete"), true, JETZT).unwrap();
        let inhalt = auspacken(&w, &paket.datei);
        assert!(!inhalt.is_empty());
        for (name, inhalt) in inhalt {
            let alles = format!("{name}\n{}", String::from_utf8_lossy(&inhalt));
            for verboten in [FIGURWORT, "#a1b2c3", "ki-verwaltung", "chronist"].into_iter().chain(bilder.iter().map(String::as_str)) {
                assert!(!alles.contains(verboten), "„{verboten}“ steht in {name}");
            }
        }
        // Die Kennung eines Teils hängt an seinem Inhalt: Alles ist wie vorher.
        assert_eq!((teile(), cloud()), vorher);

        // Verschlüsselte Bilder gehen mit dem Profil genauso weg.
        entferne(&ordner, "chronist").unwrap();
        assert_eq!(namen(&ordner).len(), 2);
        // Lässt sich eine Datei nicht entschlüsseln, geht das Zurücksetzen trotzdem.
        let datei = ordner.profile().join("wiki-lektor.json");
        let mut roh = std::fs::read(&datei).unwrap();
        *roh.last_mut().unwrap() ^= 1;
        std::fs::write(&datei, roh).unwrap();
        let bild = setze_bild(&ordner, "bildarchivar", Figurbild::Portraet, Some(("png", b"x"))).unwrap().figur.portraet.unwrap();
        entferne(&ordner, "bildarchivar").unwrap();
        assert!(namen(&ordner).contains(&bild), "vielleicht nennt es die unlesbare auch");
        entferne(&ordner, "wiki-lektor").unwrap();
        assert!(!hat_datei(&ordner, "wiki-lektor"));
    }

    /// Grundsatz 6: Mit und ohne Figur geht dasselbe an Claude.
    #[test]
    fn figur_aendert_keinen_auftrag() {
        use super::super::plan::tests::{mit_welt, wunsch};
        use super::super::{Bild, akte::Wunsch, claude, plan, preise::DOLLAR};
        let stadt = crate::wiki::tests::artikel("stadt0001", "Ebrunn", "welt", "Orte", "", "<!--^st0001-->\nDie Mauer hat drei Tore.");
        mit_welt(&[("Stadt.md", stadt)], |w| {
            for ohne in alle(None).unwrap().profile {
                let mut mit = Profil { figur: eigene_figur(FIGURWORT), ..ohne.clone() };
                (mit.figur.portraet, mit.figur.hintergrund) = (Some("bild00000001.png".into()), Some("bild00000002.png".into()));
                assert!(serde_json::to_string(&mit).unwrap().matches(FIGURWORT).count() >= 11);
                for art in ohne.funktionen.clone() {
                    let mut wunsch = Wunsch { profil: ohne.id.clone(), ..wunsch(art, (art != Art::Bauauftrag).then_some("stadt0001")) };
                    if matches!(art, Art::Korrektur | Art::Kreativ) {
                        wunsch.absatz = Some(super::super::plan::tests::id("st0001"));
                    }
                    if matches!(art, Art::Korrektur | Art::Bauauftrag | Art::Eigener) {
                        wunsch.text = "Kürzer, bitte.".into();
                    }
                    let bilder: Vec<Bild> = (art == Art::Bildbeschreibung).then(|| Bild { name: "karten/tor.png".into(), art: "image/png", daten: vec![1], breite: 28, hoehe: 28 }).into_iter().collect();
                    wunsch.bilder = bilder.iter().map(|b| b.name.clone()).collect();
                    let plane = |p: &Profil| plan::stelle_zusammen(w, &wunsch, p, &[], bilder.clone(), &plan::Grenzen { auftrag: DOLLAR, frei: DOLLAR }).unwrap_or_else(|f| panic!("{art:?}: {f}"));
                    let (a, b) = (plane(&ohne), plane(&mit));
                    assert_eq!((&a.auftrag, &a.vorschau.abdruck), (&b.auftrag, &b.vorschau.abdruck), "{art:?}");
                    assert_eq!((claude::anfrage(&a.auftrag), claude::zaehlanfrage(&a.auftrag)), (claude::anfrage(&b.auftrag), claude::zaehlanfrage(&b.auftrag)));
                    let alles = format!("{}{}", claude::anfrage(&b.auftrag), serde_json::to_string(&b.akte).unwrap());
                    assert!(![FIGURWORT, "#a1b2c3", "bild0000000"].iter().any(|n| alles.contains(n)), "{art:?}");
                }
            }
        });
    }
}
