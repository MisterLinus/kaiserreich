//! Fertige Kampagnen einlesen (0.6.9).
//!
//! Ein Kampagnenprojekt außerhalb der App liefert einen Ordner mit
//! ausgefüllten Formularen (`kampagne.yaml`, `gestaltung.yaml`,
//! `fraktionen.yaml`, `quests.yaml`, ab 0.6.19 auch `machtapparat.yaml`,
//! `reisen.yaml` und `figuren_ohne_fraktion.yaml`), Texten und Bildern. Daraus wird eine
//! Liste von Posten, und übernommen wird nur, was die Spielleitung anhakt.
//!
//! **Nie gelöscht.** Was in der Lieferung fehlt oder leer ist, bleibt hier,
//! wie es ist. Wiedererkannt wird an der Kennung aus der Lieferung.
//!
//! **Ganz oder gar nicht.** Ist ein Formular unlesbar oder eine Kennung
//! doppelt, lässt sich nichts daraus übernehmen.
//!
//! Der Ordner ist fremd: Gelesen wird nur in ihm, nur bis zu einer festen
//! Größe, und was darin steht, wird nie ausgeführt.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::bogen::{Mappe, Seite};
use crate::fehler::{Ergebnis, Fehler};
use crate::kampagne::{Block, Fraktion, Kampagne, Nennung, Platz, Quest, Schritt, Sympathie, Ziel};
use crate::kennung::Kennung;
use crate::machtapparat::{Plan, Planschritt, Ressource, Termin, Vertreter, Wissen};
use crate::regelwerk::Regelwerk;

const GROESSTES_FORMULAR: u64 = 1_000_000;
const GROESSTE_DATEI: u64 = 40 * 1024 * 1024;
const MAPPE: &str = "Aus der Lieferung";
/// Was hier schon steht, hakt die Vorschau nicht von selbst an: Der Tag und
/// die Pläne laufen in der App weiter, die Lieferung bleibt stehen.
const MACHT: &str = "Machtapparat";
#[path = "rueckgabe_karte.rs"]
mod karte;
const FIGUREN: &str = "Figuren";

/// Legt ein Bild oder eine Schrift ab und liefert den Namen.
pub type Lege<'a> = &'a dyn Fn(&str, &Path) -> Ergebnis<String>;
type Tu = Box<dyn Fn(&mut Kampagne, Lege) -> Ergebnis<()>>;
type Zeige = Box<dyn Fn(&Kampagne) -> String>;

struct Posten {
    id: String,
    gruppe: &'static str,
    titel: String,
    status: String,
    /// Nur anhaken, wenn dort noch nichts steht: Ob ein Bild dasselbe ist,
    /// weiß die App erst nach dem Umwandeln.
    datei: bool,
    zeige: Zeige,
    tu: Tu,
}

/// Eine Zeile der Vorschau.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zeile {
    pub id: String,
    pub gruppe: String,
    pub titel: String,
    /// `bestaetigt`, `vorschlag` oder `offen`.
    pub status: String,
    pub neu: bool,
    pub vorher: String,
    pub nachher: String,
    /// Ob sie von Anfang an angehakt ist.
    pub an: bool,
    /// Diese Stelle hat sich in der App geändert, seit das Projekt gelesen
    /// hat (0.6.12). `damals` ist, was das Projekt vor sich hatte.
    #[serde(default)]
    pub geaendert: bool,
    #[serde(default)]
    pub damals: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zettel {
    pub titel: String,
    pub text: String,
}

/// Ein Feld, das die App nicht kennt, oder eine Datei, die niemand las.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Uebrig {
    pub datei: String,
    /// Leer, wenn die ganze Datei übrig blieb.
    pub feld: String,
    /// Wo es überall steht, mit dem Anfang des Werts.
    pub stellen: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Vorschau {
    pub name: String,
    pub kennung: String,
    pub zeilen: Vec<Zeile>,
    /// Was nicht passt oder fehlt.
    pub maengel: Vec<String>,
    /// Falsch, wenn sich gar nichts übernehmen lässt.
    pub geht: bool,
    /// So vieles steht hier schon genauso.
    pub gleich: usize,
    /// Nur zum Lesen: die Übergabe und Wünsche an die App.
    pub zettel: Vec<Zettel>,
    /// Was in der Lieferung steht und die App nicht übernimmt (0.6.14).
    #[serde(default)]
    pub uebrig: Vec<Uebrig>,
    /// Die Lieferung beruht auf einem Stand, der inzwischen überholt ist.
    #[serde(default)]
    pub veraltet: bool,
}

/// Was der Leser über diese Welt wissen muss.
pub struct Umfeld<'a> {
    pub regeln: &'a Regelwerk,
    /// Findet einen Artikel nach Kennung oder Titel, als `Arbeitsbereich/Kennung`.
    pub artikel: &'a dyn Fn(&str, &str) -> Option<String>,
}

pub struct Lieferung {
    kennung: String,
    /// Der Stand, auf dem die Lieferung beruht. Leer: nicht genannt.
    fassung: String,
    name: String,
    posten: Vec<Posten>,
    maengel: Vec<String>,
    kaputt: bool,
    zettel: Vec<Zettel>,
    uebrig: Vec<Uebrig>,
}

/// Jedes Feld, das dieser Leser auswertet. `[]` steht für die Einträge einer
/// Liste, `*` für einen beliebigen Namen. Was hier fehlt, meldet die Vorschau
/// unter „Nicht übernommen“: Wer ein Feld dazunimmt, trägt es hier ein.
const GELESEN: &[(&str, &[&str])] = &[
    ("kampagne.yaml", &[
        "kampagne.kennung", "kampagne.name", "kampagne.fassung", "kampagne.status", "kampagne.kurzbeschreibung", "plaetze.anzahl", "plaetze.status", "plaetze.hinweise[]",
        "startbedingungen.text", "startbedingungen.status", "erlaubte_voelker.alle", "erlaubte_voelker.auswahl[]", "erlaubte_voelker.status", "freigaben.*", "fraktionen_anzeigen",
        "kampagnenseite[].art", "kampagnenseite[].titel", "kampagnenseite[].status", "kampagnenseite[].datei", "kampagnenseite[].kennung",
    ]),
    ("gestaltung.yaml", &["farbton.hell", "farbton.dunkel", "farbton.status", "schrift_ueberschriften.datei", "schrift_ueberschriften.status",
        "bilder.banner.datei", "bilder.banner.status", "bilder.rahmen.datei", "bilder.rahmen.status", "bilder.symbol.datei", "bilder.symbol.status", "bilder.kampagnenbild.datei", "bilder.kampagnenbild.status"]),
    ("fraktionen.yaml", &[
        "fraktionen[].kennung", "fraktionen[].name", "fraktionen[].wikiartikel", "fraktionen[].farbe", "fraktionen[].notizen_spielleitung", "fraktionen[].sichtbar", "fraktionen[].darstellung", "fraktionen[].status", "fraktionen[].wappen",
        "fraktionen[].beschreibung.text", "fraktionen[].beschreibung.sichtbar",
        "fraktionen[].ziele[].kennung", "fraktionen[].ziele[].text", "fraktionen[].ziele[].art", "fraktionen[].ziele[].stand", "fraktionen[].ziele[].erreicht_wenn", "fraktionen[].ziele[].teilweise_wenn", "fraktionen[].ziele[].sichtbar", "fraktionen[].ziele[].status",
        "fraktionen[].sympathien[].zu", "fraktionen[].sympathien[].wert", "fraktionen[].sympathien[].grund", "fraktionen[].sympathien[].sichtbar", "fraktionen[].sympathien[].status",
        "fraktionen[].vertreter[].kennung", "fraktionen[].vertreter[].name", "fraktionen[].vertreter[].volk", "fraktionen[].vertreter[].rolle", "fraktionen[].vertreter[].bild", "fraktionen[].vertreter[].wikiartikel", "fraktionen[].vertreter[].notiz",
        "fraktionen[].vertreter[].name_sichtbar", "fraktionen[].vertreter[].rolle_sichtbar", "fraktionen[].vertreter[].bild_sichtbar", "fraktionen[].vertreter[].sichtbar", "fraktionen[].vertreter[].status",
    ]),
    ("figuren_ohne_fraktion.yaml", &[
        "figuren[].kennung", "figuren[].name", "figuren[].volk", "figuren[].rolle", "figuren[].bild", "figuren[].wikiartikel", "figuren[].notiz", "figuren[].name_sichtbar", "figuren[].rolle_sichtbar", "figuren[].bild_sichtbar", "figuren[].sichtbar", "figuren[].status",
    ]),
    ("machtapparat.yaml", &[
        "stand_vom", "kontrahenten[].fraktion", "kontrahenten[].kurzlage", "kontrahenten[].status",
        "kontrahenten[].wissen[].text", "kontrahenten[].wissen[].stufe", "kontrahenten[].wissen[].seit", "kontrahenten[].wissen[].woher", "kontrahenten[].wissen[].status",
        "kontrahenten[].ressourcen[].name", "kontrahenten[].ressourcen[].stufe", "kontrahenten[].ressourcen[].zahl", "kontrahenten[].ressourcen[].notiz", "kontrahenten[].ressourcen[].status",
        "kontrahenten[].plaene[].kennung", "kontrahenten[].plaene[].titel", "kontrahenten[].plaene[].ziel", "kontrahenten[].plaene[].ausloeser", "kontrahenten[].plaene[].stand", "kontrahenten[].plaene[].beginn", "kontrahenten[].plaene[].bis",
        "kontrahenten[].plaene[].anzeichen", "kontrahenten[].plaene[].gegenmittel", "kontrahenten[].plaene[].folge", "kontrahenten[].plaene[].status",
        "kontrahenten[].plaene[].schritte[].text", "kontrahenten[].plaene[].schritte[].dauer_tage", "kontrahenten[].plaene[].schritte[].termin", "kontrahenten[].plaene[].schritte[].von", "kontrahenten[].plaene[].schritte[].nach", "kontrahenten[].plaene[].schritte[].wer", "kontrahenten[].plaene[].schritte[].erledigt",
    ]),
    ("karte.yaml", &[
        "karte.name", "karte.bild", "karte.breite_km", "karte.ortszeichen.*", "karte.sichtbar", "karte.status",
        "besitzer[].kennung", "besitzer[].name", "besitzer[].farbe", "besitzer[].wappen", "besitzer[].name_spieler", "besitzer[].wappen_spieler", "besitzer[].fraktion", "besitzer[].status",
        "provinzen[].kennung", "provinzen[].name", "provinzen[].besitzer", "provinzen[].nachbarn[]", "provinzen[].landschaft", "provinzen[].bedeutung", "provinzen[].kaestchen", "provinzen[].umriss[][][]", "provinzen[].sichtbar", "provinzen[].notiz_spielleitung", "provinzen[].status",
        "orte[].kennung", "orte[].name", "orte[].art", "orte[].provinz", "orte[].einwohner", "orte[].stichpunkte[]", "orte[].wikiartikel", "orte[].x", "orte[].y", "orte[].sichtbar", "orte[].notiz_spielleitung", "orte[].status",
        "pins[].kennung", "pins[].charakter", "pins[].ort", "pins[].x", "pins[].y", "pins[].bild", "pins[].sichtbar", "pins[].notiz_spielleitung", "pins[].status",
        // Was die App selbst mitschreibt. Einlesen lässt sich ein Wechsel nicht.
        "besitzerwechsel[].tag", "besitzerwechsel[].provinz", "besitzerwechsel[].von", "besitzerwechsel[].nach",
    ]),
    ("reisen.yaml", &["zeitrahmen.heute", "zeitrahmen.status", "termine[].datum", "termine[].titel", "termine[].erledigt", "termine[].status",
        "wege[].kennung", "wege[].von", "wege[].nach", "wege[].km", "wege[].art", "wege[].besonderheit", "wege[].status",
        "tempo[].kennung", "tempo[].name", "tempo[].strasse", "tempo[].pfad", "tempo[].gebirge", "tempo[].wasserweg", "tempo[].see", "tempo[].luft", "tempo[].status",
        "zuschlaege[].name", "zuschlaege[].wann", "zuschlaege[].wirkung", "zuschlaege[].status"]),
    ("quests.yaml", &[
        "quests[].kennung", "quests[].titel", "quests[].wikiartikel", "quests[].beschreibung", "quests[].auftraggeber", "quests[].notizen_spielleitung", "quests[].belohnung.text", "quests[].belohnung.sichtbar", "quests[].art", "quests[].stand",
        "quests[].sichtbar", "quests[].status", "quests[].schritte[].text", "quests[].schritte[].fertig", "quests[].schritte[].sichtbar",
    ]),
];

/// Sammelt jeden Wert, dessen Feld nicht in `kennt` steht. `ort` sagt, bei
/// welchem Eintrag einer Liste er steht.
fn sammle_uebrig(v: &Value, pfad: &str, ort: &str, kennt: &[&str], aus: &mut Vec<(String, String)>) {
    match v {
        Value::Null => {}
        Value::Object(o) => {
            for (name, w) in o {
                let p = if pfad.is_empty() { name.clone() } else { format!("{pfad}.{name}") };
                sammle_uebrig(w, &p, ort, kennt, aus);
            }
        }
        Value::Array(l) => {
            for (i, w) in l.iter().enumerate() {
                let name = ["kennung", "name", "titel"].iter().map(|f| wort(w, f)).find(|n| !n.is_empty()).unwrap_or_else(|| if w.is_object() { format!("Nr. {}", i + 1) } else { String::new() });
                let ort = [ort, &name].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" › ");
                sammle_uebrig(w, &format!("{pfad}[]"), &ort, kennt, aus);
            }
        }
        _ => {
            let bekannt = kennt.iter().any(|k| *k == pfad || k.strip_suffix('*').is_some_and(|k| pfad.strip_prefix(k).is_some_and(|rest| !rest.contains(['.', '[']))));
            let text = v.as_str().map_or_else(|| v.to_string(), |s| s.trim().to_string());
            if bekannt || text.is_empty() {
                return;
            }
            let mut wert: String = text.chars().take(160).collect();
            if wert.len() < text.len() {
                wert.push_str(" …");
            }
            aus.push((pfad.replace("[]", ""), if ort.is_empty() { wert } else { format!("{ort}: {wert}") }));
        }
    }
}

fn abgelehnt(grund: impl Into<String>) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

// ---------- Formulare ----------

fn wort(v: &Value, feld: &str) -> String {
    match &v[feld] {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn status(v: &Value) -> String {
    match wort(v, "status").as_str() {
        "bestaetigt" | "bestätigt" => "bestaetigt",
        "vorschlag" => "vorschlag",
        _ => "offen",
    }
    .into()
}

fn liste<'a>(v: &'a Value, feld: &str) -> &'a [Value] {
    v[feld].as_array().map_or(&[], Vec::as_slice)
}

/// `None`, wenn das Feld fehlt. Unbekanntes gilt als geheim.
fn sicht(v: &Value) -> Option<String> {
    v.get("sichtbar").map(|_| match wort(v, "sichtbar").as_str() {
        s @ ("alle" | "zugeordnet") => s.into(),
        _ => String::new(),
    })
}

fn setze(ziel: &mut String, neu: &str) {
    if !neu.is_empty() {
        *ziel = neu.into();
    }
}

fn setze_sicht(ziel: &mut String, neu: &Option<String>) {
    if let Some(s) = neu {
        ziel.clone_from(s);
    }
}

/// Zum Vergleichen von Namen: klein, ohne Umlaute und Zeichen.
fn schlicht(s: &str) -> String {
    let s = s.to_lowercase().replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss");
    s.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Der vorsichtigste Stand einer ganzen Liste.
fn gemeinsam(l: &[Value]) -> String {
    let alle: Vec<String> = l.iter().map(status).collect();
    ["offen", "vorschlag"].into_iter().find(|s| alle.iter().any(|a| a == s)).unwrap_or("bestaetigt").into()
}

/// `None`, wenn das Feld fehlt oder keine Zahl ist.
fn ganzzahl(v: &Value, feld: &str) -> Option<i64> {
    v[feld].as_i64().or_else(|| wort(v, feld).parse().ok())
}

fn sichtwort(s: &str) -> &'static str {
    match s {
        "alle" => "sichtbar für alle",
        "zugeordnet" => "sichtbar für Zugeordnete",
        _ => "nur für dich",
    }
}

fn zeilen(teile: &[(&str, &str)]) -> String {
    teile.iter().filter(|(_, w)| !w.is_empty()).map(|(n, w)| if n.is_empty() { (*w).to_string() } else { format!("{n}: {w}") }).collect::<Vec<_>>().join("\n")
}

// ---------- Finden oder anlegen ----------

fn neue_id() -> String {
    Kennung::neu().als_str().into()
}

fn finde_fraktion(k: &Kampagne, kennung: &str, name: &str) -> Option<usize> {
    let nach = |f: &dyn Fn(&Fraktion) -> bool| k.fraktionen.iter().position(f);
    nach(&|f| f.kennung == kennung || f.id == kennung).or_else(|| nach(&|f| f.kennung.is_empty() && !name.is_empty() && schlicht(&f.name) == schlicht(name)))
}

fn fraktion<'a>(k: &'a mut Kampagne, kennung: &str, name: &str) -> &'a mut Fraktion {
    let i = finde_fraktion(k, kennung, name).unwrap_or_else(|| {
        k.fraktionen.push(Fraktion { id: neue_id(), name: if name.is_empty() { kennung.into() } else { name.into() }, ..Default::default() });
        k.fraktionen.len() - 1
    });
    let f = &mut k.fraktionen[i];
    if f.id != kennung {
        f.kennung = kennung.into();
    }
    f
}

/// Die Liste, in der eine Figur steht: bei ihrer Fraktion oder ohne eine.
fn figurenliste<'a>(k: &'a mut Kampagne, bei: &Option<(String, String)>) -> &'a mut Vec<Vertreter> {
    match bei {
        Some((f, n)) => &mut fraktion(k, f, n).vertretung,
        None => &mut k.figuren,
    }
}

fn finde_figur(l: &[Vertreter], kennung: &str, name: &str) -> Option<usize> {
    l.iter().position(|v| v.kennung == kennung || v.id == kennung).or_else(|| l.iter().position(|v| v.kennung.is_empty() && !name.is_empty() && schlicht(&v.name) == schlicht(name)))
}

fn sieh_figur<'a>(k: &'a Kampagne, bei: &Option<(String, String)>, kennung: &str, name: &str) -> Option<&'a Vertreter> {
    let l = match bei {
        Some((f, n)) => &k.fraktionen[finde_fraktion(k, f, n)?].vertretung,
        None => &k.figuren,
    };
    finde_figur(l, kennung, name).map(|i| &l[i])
}

fn figur<'a>(k: &'a mut Kampagne, bei: &Option<(String, String)>, kennung: &str, name: &str) -> &'a mut Vertreter {
    let l = figurenliste(k, bei);
    let i = finde_figur(l, kennung, name).unwrap_or_else(|| {
        l.push(Vertreter { id: neue_id(), name: name.into(), ..Default::default() });
        l.len() - 1
    });
    if l[i].id != kennung {
        l[i].kennung = kennung.into();
    }
    &mut l[i]
}

fn finde_ziel(f: &Fraktion, kennung: &str) -> Option<usize> {
    f.ziele.iter().position(|z| z.kennung == kennung || z.id == kennung)
}

fn finde_quest(k: &Kampagne, kennung: &str) -> Option<usize> {
    k.quests.iter().position(|q| q.kennung == kennung || q.id == kennung)
}

fn finde_notiz(k: &Kampagne, titel: &str) -> Option<usize> {
    k.seiten.iter().position(|s| s.art == "notiz" && s.titel == titel)
}

fn notiz(id: String, titel: String, text: String, status: String) -> Posten {
    let (t1, t2) = (titel.clone(), titel.clone());
    Posten {
        id,
        gruppe: "Deine Notizen",
        titel,
        status,
        datei: false,
        zeige: Box::new(move |k| finde_notiz(k, &t1).map(|i| k.seiten[i].text.clone()).unwrap_or_default()),
        tu: Box::new(move |k, _| {
            if let Some(i) = finde_notiz(k, &t2) {
                k.seiten[i].text.clone_from(&text);
                return Ok(());
            }
            let mappe = match k.mappen.iter().find(|m| m.titel == MAPPE) {
                Some(m) => m.id.clone(),
                None => {
                    let id = neue_id();
                    k.mappen.push(Mappe { id: id.clone(), titel: MAPPE.into(), ..Default::default() });
                    id
                }
            };
            k.seiten.push(Seite { id: neue_id(), art: "notiz".into(), titel: t2.clone(), text: text.clone(), mappe, ..Default::default() });
            Ok(())
        }),
    }
}

// ---------- Lesen ----------

struct Leser<'a> {
    wurzel: PathBuf,
    /// Jede Datei, die schon jemand geöffnet hat.
    gelesen: BTreeSet<PathBuf>,
    um: &'a Umfeld<'a>,
    /// Kennung und Name jeder Fraktion aus dem Formular.
    fraktionsnamen: Vec<(String, String)>,
    aus: Lieferung,
}

impl Leser<'_> {
    fn mangel(&mut self, text: impl Into<String>) {
        self.aus.maengel.push(text.into());
    }

    /// Ein Pfad aus der Lieferung. Aus dem Ordner führt keiner heraus, auch
    /// nicht über eine Verknüpfung.
    fn pfad(&mut self, rel: &str, hoechstens: u64) -> Option<PathBuf> {
        let teile = Path::new(rel);
        let harmlos = !rel.is_empty() && teile.components().all(|c| matches!(c, Component::Normal(_)));
        let ganz = harmlos.then(|| self.wurzel.join(teile)).and_then(|p| p.canonicalize().ok()).filter(|p| p.starts_with(&self.wurzel) && p.is_file());
        let Some(p) = ganz else {
            self.mangel(format!("Die Datei „{rel}“ fehlt im Ordner."));
            return None;
        };
        if std::fs::metadata(&p).map_or(true, |m| m.len() > hoechstens) {
            self.mangel(format!("Die Datei „{rel}“ ist zu groß."));
            return None;
        }
        self.gelesen.insert(p.clone());
        Some(p)
    }

    fn text(&mut self, rel: &str) -> Option<String> {
        let p = self.pfad(rel, GROESSTES_FORMULAR)?;
        match std::fs::read(&p).map(String::from_utf8) {
            Ok(Ok(t)) => Some(t.trim_start_matches('\u{feff}').replace("\r\n", "\n").trim().to_string()),
            _ => {
                self.mangel(format!("Die Datei „{rel}“ ist kein lesbarer Text."));
                None
            }
        }
    }

    /// Ein Formular. Fehlt es, ist das kein Mangel.
    fn formular(&mut self, name: &str) -> Value {
        if !self.wurzel.join(name).exists() {
            return Value::Null;
        }
        let vorher = self.aus.maengel.len();
        let Some(text) = self.text(name) else {
            self.aus.kaputt |= self.aus.maengel.len() > vorher;
            return Value::Null;
        };
        match serde_saphyr::from_str::<Value>(&text) {
            Ok(v) => {
                let kennt = GELESEN.iter().find(|(n, _)| *n == name).map_or(&[][..], |(_, f)| f);
                let mut roh = vec![];
                sammle_uebrig(&v, "", "", kennt, &mut roh);
                for (feld, stelle) in roh {
                    match self.aus.uebrig.iter_mut().find(|u| u.datei == name && u.feld == feld) {
                        Some(u) => u.stellen.push(stelle),
                        None => self.aus.uebrig.push(Uebrig { datei: name.into(), feld, stellen: vec![stelle] }),
                    }
                }
                v
            }
            Err(e) => {
                self.aus.kaputt = true;
                let grund = e.to_string();
                self.mangel(format!("„{name}“ ist nicht lesbar: {}", grund.lines().next().unwrap_or_default()));
                Value::Null
            }
        }
    }

    fn artikel(&mut self, kennung: &str, titel: &str) -> String {
        if kennung.is_empty() && titel.is_empty() {
            return String::new();
        }
        let kennung = if kennung == "unbekannt" { "" } else { kennung };
        (self.um.artikel)(kennung, titel).unwrap_or_else(|| {
            self.mangel(format!("Den Wikiartikel „{}“ gibt es hier nicht.", if titel.is_empty() { kennung } else { titel }));
            String::new()
        })
    }

    fn dazu(&mut self, p: Posten) {
        self.aus.posten.push(p);
    }

    fn einfach(&mut self, id: &str, titel: &str, status: String, neu: String, lies: fn(&Kampagne) -> String, schreibe: fn(&mut Kampagne, &str)) {
        if !neu.is_empty() {
            self.dazu(Posten { id: id.into(), gruppe: "Kampagne", titel: titel.into(), status, datei: false, zeige: Box::new(lies), tu: Box::new(move |k, _| { schreibe(k, &neu); Ok(()) }) });
        }
    }

    fn stammdaten(&mut self) {
        let v = self.formular("kampagne.yaml");
        let kopf = &v["kampagne"];
        (self.aus.kennung, self.aus.name) = (wort(kopf, "kennung"), wort(kopf, "name"));
        self.aus.fassung = wort(kopf, "fassung");
        let st = status(kopf);
        self.einfach("name", "Name", st.clone(), wort(kopf, "name"), |k| k.name.clone(), |k, w| k.name = w.into());
        self.einfach("kurz", "Kurze Beschreibung", st.clone(), wort(kopf, "kurzbeschreibung"), |k| k.kurz.clone(), |k, w| k.kurz = w.into());
        // Den Stand stellt die Spielleitung selbst um: „Läuft“ zeigt die
        // Kampagne sofort allen Eingeladenen.
        let kennung = self.aus.kennung.clone();
        self.einfach("kennung", "Kennung der Lieferung", "bestaetigt".into(), kennung, |k| k.kennung.clone(), |k, w| k.kennung = w.into());

        let p = &v["plaetze"];
        if let Some(n) = p["anzahl"].as_u64().filter(|n| *n > 0) {
            let n = n.min(30) as usize;
            self.dazu(Posten {
                id: "plaetze".into(),
                gruppe: "Kampagne",
                titel: "Plätze".into(),
                status: status(p),
                datei: false,
                zeige: Box::new(|k| format!("{} Plätze", k.plaetze.len())),
                tu: Box::new(move |k, _| {
                    while k.plaetze.len() < n {
                        k.plaetze.push(Platz { id: neue_id(), ..Default::default() });
                    }
                    Ok(())
                }),
            });
        }
        let hinweise: Vec<String> = liste(p, "hinweise").iter().filter_map(Value::as_str).map(|h| format!("- {h}")).collect();
        if !hinweise.is_empty() {
            self.dazu(notiz("platzhinweise".into(), "Hinweise zu den Plätzen".into(), hinweise.join("\n"), status(p)));
        }
        let start = wort(&v["startbedingungen"], "text");
        if !start.is_empty() {
            self.dazu(notiz("startbedingungen".into(), "Startbedingungen".into(), start, status(&v["startbedingungen"])));
        }
        self.voelker(&v["erlaubte_voelker"]);
        self.freigaben(&v["freigaben"]);
        if v["fraktionen_anzeigen"].as_bool() == Some(true) {
            self.dazu(Posten {
                id: "mit-fraktionen".into(),
                gruppe: "Kampagne",
                titel: "Fraktionen benutzen".into(),
                status: st,
                datei: false,
                zeige: Box::new(|k| if k.mit_fraktionen { "ja" } else { "nein" }.into()),
                tu: Box::new(|k, _| { k.mit_fraktionen = true; Ok(()) }),
            });
        }
        for (i, b) in liste(&v, "kampagnenseite").iter().enumerate() {
            self.block(i, b);
        }
    }

    fn namen(&mut self, namen: Vec<String>, was: &str, passt: impl Fn(&crate::regelwerk::Eintrag) -> bool) -> Vec<Nennung> {
        let mut aus = vec![];
        for n in namen {
            match self.um.regeln.eintraege.iter().find(|e| passt(e) && schlicht(&e.name) == schlicht(&n)) {
                Some(e) => aus.push(Nennung { id: e.id.clone(), ..Default::default() }),
                None => self.mangel(format!("{was} „{n}“ gibt es in den Regeln nicht.")),
            }
        }
        aus
    }

    fn namen_von(&self) -> impl Fn(&[Nennung]) -> String + 'static {
        let alle: Vec<(String, String)> = self.um.regeln.eintraege.iter().map(|e| (e.id.clone(), e.name.clone())).collect();
        move |l| l.iter().map(|n| alle.iter().find(|(id, _)| *id == n.id).map_or(n.id.as_str(), |(_, name)| name)).collect::<Vec<_>>().join(", ")
    }

    fn voelker(&mut self, v: &Value) {
        // Eine Auswahl ohne „alle“ meint die Auswahl.
        if v["alle"].as_bool().unwrap_or_else(|| liste(v, "auswahl").is_empty()) {
            return;
        }
        let namen = liste(v, "auswahl").iter().filter_map(Value::as_str).map(str::to_string).collect();
        let voelker = self.namen(namen, "Das Volk", |e| e.liste == "volk");
        if voelker.is_empty() {
            return;
        }
        let nennt = self.namen_von();
        self.dazu(Posten {
            id: "voelker".into(),
            gruppe: "Kampagne",
            titel: "Erlaubte Völker".into(),
            status: status(v),
            datei: false,
            zeige: Box::new(move |k| if k.nur_voelker { nennt(&k.voelker) } else { "alle".into() }),
            tu: Box::new(move |k, _| {
                k.nur_voelker = true;
                k.voelker.clone_from(&voelker);
                Ok(())
            }),
        });
    }

    fn freigaben(&mut self, v: &Value) {
        let namen: Vec<String> = v.as_object().into_iter().flatten().filter(|(_, w)| w.as_bool() == Some(true)).map(|(n, _)| n.clone()).collect();
        let neue = self.namen(namen, "Die Freigabe", |e| e.nicht_waehlbar);
        if neue.is_empty() {
            return;
        }
        let nennt = self.namen_von();
        self.dazu(Posten {
            id: "freigaben".into(),
            gruppe: "Kampagne",
            titel: "Gibt es nur hier".into(),
            status: status(v),
            datei: false,
            zeige: Box::new(move |k| nennt(&k.freigaben)),
            tu: Box::new(move |k, _| {
                for n in &neue {
                    if !k.freigaben.iter().any(|f| f.id == n.id) {
                        k.freigaben.push(n.clone());
                    }
                }
                Ok(())
            }),
        });
    }

    fn block(&mut self, i: usize, v: &Value) {
        let (art, titel, st) = (wort(v, "art"), wort(v, "titel"), status(v));
        let mut b = Block { titel: titel.clone(), ..Default::default() };
        match art.as_str() {
            "text" => {
                let datei = wort(v, "datei");
                if schlicht(&datei).contains("spielleitung") {
                    return self.mangel(format!("„{datei}“ ist für dich bestimmt und kommt nicht auf die Seite der Spieler."));
                }
                let Some(t) = self.text(&datei) else { return };
                b.text = t;
            }
            "wikiartikel" => {
                b.ziel = self.artikel(&wort(v, "kennung"), &titel);
                if b.ziel.is_empty() {
                    return;
                }
            }
            "bild" => {
                let Some(p) = self.pfad(&wort(v, "datei"), GROESSTE_DATEI) else { return };
                b.art = "bild".into();
                let (t, muster) = (titel.clone(), b.clone());
                return self.dazu(Posten {
                    id: format!("block-{i}"),
                    gruppe: "Seite für die Spieler",
                    titel: if titel.is_empty() { "Bild".into() } else { titel },
                    status: st,
                    datei: true,
                    zeige: Box::new(move |k| k.bloecke.iter().filter(|x| x.art == "bild" && x.titel == t).map(|_| "Bild").collect()),
                    tu: Box::new(move |k, lege| {
                        let bild = lege("block", &p)?;
                        match k.bloecke.iter_mut().find(|x| x.art == "bild" && x.titel == muster.titel) {
                            Some(x) => x.bild = bild,
                            None => k.bloecke.push(Block { id: neue_id(), bild, ..muster.clone() }),
                        }
                        Ok(())
                    }),
                });
            }
            "mitspieler" | "fraktionen" | "quests" => {}
            _ => return self.mangel(format!("Den Block „{art}“ auf der Kampagnenseite kennt die App nicht.")),
        }
        b.art = if art == "wikiartikel" { "artikel".into() } else { art };
        let gleich = |b: &Block, x: &Block| x.art == b.art && if b.art == "text" { x.titel == b.titel } else { x.ziel == b.ziel };
        let (b1, b2) = (b.clone(), b.clone());
        self.dazu(Posten {
            id: format!("block-{i}"),
            gruppe: "Seite für die Spieler",
            titel: if titel.is_empty() { match b.art.as_str() { "mitspieler" => "Mitspieler", "fraktionen" => "Fraktionen", "quests" => "Quests", _ => "Text" }.into() } else { titel },
            status: st,
            datei: false,
            zeige: Box::new(move |k| k.bloecke.iter().find(|x| gleich(&b1, x)).map(|x| if x.art == "text" { x.text.clone() } else { "steht auf der Seite".into() }).unwrap_or_default()),
            tu: Box::new(move |k, _| {
                match k.bloecke.iter_mut().find(|x| gleich(&b2, x)) {
                    Some(x) => x.text.clone_from(&b2.text),
                    None => k.bloecke.push(Block { id: neue_id(), ..b2.clone() }),
                }
                Ok(())
            }),
        });
    }

    fn gestaltung(&mut self) {
        let v = self.formular("gestaltung.yaml");
        let f = &v["farbton"];
        let farbe = |s: String| (s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())).then(|| s.to_lowercase()).unwrap_or_default();
        for (feld, titel, lies, schreibe) in [
            ("hell", "Farbton für Hell", (|k| k.aussehen.hell.clone()) as fn(&Kampagne) -> String, (|k, w| k.aussehen.hell = w.into()) as fn(&mut Kampagne, &str)),
            ("dunkel", "Farbton für Dunkel", |k| k.aussehen.dunkel.clone(), |k, w| k.aussehen.dunkel = w.into()),
        ] {
            let roh = wort(f, feld);
            let neu = farbe(roh.clone());
            if neu.is_empty() && !roh.is_empty() {
                self.mangel(format!("„{roh}“ ist keine Farbe wie #7a1f1f."));
            }
            self.einfach(&format!("farbe-{feld}"), titel, status(f), neu, lies, schreibe);
        }
        self.datei("schrift", "Schrift der Überschriften", &v["schrift_ueberschriften"], "schrift", |k| &mut k.aussehen.schrift);
        let b = &v["bilder"];
        self.datei("banner", "Banner", &b["banner"], "banner", |k| &mut k.aussehen.banner);
        self.datei("rahmen", "Rahmen", &b["rahmen"], "rahmen", |k| &mut k.aussehen.rahmen);
        self.datei("symbol", "Symbol in der Leiste", &b["symbol"], "zeichen", |k| &mut k.aussehen.zeichen);
        self.datei("kampagnenbild", "Bild der Kampagne", &b["kampagnenbild"], "bild", |k| &mut k.aussehen.bild);
    }

    fn datei(&mut self, id: &str, titel: &str, v: &Value, art: &'static str, feld: fn(&mut Kampagne) -> &mut String) {
        let rel = wort(v, "datei");
        let st = status(v);
        // Das leere Formular nennt schon Dateinamen: Fehlt so eine, ist nichts verloren.
        if rel.is_empty() || st == "offen" && !self.wurzel.join(&rel).is_file() {
            return;
        }
        let Some(p) = self.pfad(&rel, GROESSTE_DATEI) else { return };
        self.dazu(Posten {
            id: id.into(),
            gruppe: "Aussehen",
            titel: titel.into(),
            status: st,
            datei: true,
            zeige: Box::new(move |k| if feld(&mut k.clone()).is_empty() { String::new() } else { "ausgewählt".into() }),
            tu: Box::new(move |k, lege| {
                *feld(k) = lege(art, &p)?;
                Ok(())
            }),
        });
    }

    /// Eine Kennung, die nur einmal vorkommen darf.
    fn einmalig(&mut self, kennung: &str, gesehen: &mut BTreeSet<String>, was: &str) -> bool {
        let gut = !kennung.is_empty() && kennung.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !gut {
            self.mangel(format!("{was} ohne gültige Kennung wird übergangen („{kennung}“)."));
            return false;
        }
        if !gesehen.insert(kennung.into()) {
            self.aus.kaputt = true;
            self.mangel(format!("Die Kennung „{kennung}“ kommt doppelt vor."));
            return false;
        }
        true
    }

    fn fraktionen(&mut self) {
        let v = self.formular("fraktionen.yaml");
        let namen: Vec<(String, String)> = liste(&v, "fraktionen").iter().map(|f| (wort(f, "kennung"), wort(f, "name"))).collect();
        self.fraktionsnamen.clone_from(&namen);
        let (mut gesehen, mut ziele) = (BTreeSet::new(), BTreeSet::new());
        for f in liste(&v, "fraktionen") {
            let (kennung, name) = (wort(f, "kennung"), wort(f, "name"));
            if !self.einmalig(&kennung, &mut gesehen, "Eine Fraktion") {
                continue;
            }
            let artikel = wort(f, "wikiartikel");
            let artikel = self.artikel(&artikel, "");
            let (farbe, notizen) = (wort(f, "farbe"), wort(f, "notizen_spielleitung"));
            let (text, text_sicht, sicht_) = (wort(&f["beschreibung"], "text"), sicht(&f["beschreibung"]), sicht(f));
            let stichpunkte = match wort(f, "darstellung").as_str() {
                "stichpunkte" => Some(true),
                "ausfuehrlich" => Some(false),
                _ => None,
            };
            let (k1, n1, k2, n2) = (kennung.clone(), name.clone(), kennung.clone(), name.clone());
            self.dazu(Posten {
                id: format!("fraktion-{kennung}"),
                gruppe: "Fraktionen",
                titel: name.clone(),
                status: status(f),
                datei: false,
                zeige: Box::new(move |k| {
                    finde_fraktion(k, &k1, &n1).map(|i| &k.fraktionen[i]).map(|f| zeilen(&[("", &f.name), ("", sichtwort(&f.sicht)), ("Farbe", &f.farbe), ("Beschreibung", &f.text), ("Beschreibung", if f.text.is_empty() { "" } else { sichtwort(&f.text_sicht) }), ("Notiz", &f.notiz)])).unwrap_or_default()
                }),
                tu: Box::new(move |k, _| {
                    let x = fraktion(k, &k2, &n2);
                    setze(&mut x.name, &n2);
                    setze(&mut x.farbe, &farbe);
                    setze(&mut x.artikel, &artikel);
                    setze(&mut x.text, &text);
                    setze(&mut x.notiz, &notizen);
                    setze_sicht(&mut x.sicht, &sicht_);
                    setze_sicht(&mut x.text_sicht, &text_sicht);
                    x.stichpunkte = stichpunkte.unwrap_or(x.stichpunkte);
                    Ok(())
                }),
            });
            let wappen = wort(f, "wappen");
            if let Some(p) = (!wappen.is_empty()).then(|| self.pfad(&wappen, GROESSTE_DATEI)).flatten() {
                let (k1, n1, k2, n2) = (kennung.clone(), name.clone(), kennung.clone(), name.clone());
                self.dazu(Posten {
                    id: format!("wappen-{kennung}"),
                    gruppe: "Fraktionen",
                    titel: format!("Wappen: {name}"),
                    status: status(f),
                    datei: true,
                    zeige: Box::new(move |k| finde_fraktion(k, &k1, &n1).filter(|i| !k.fraktionen[*i].wappen.is_empty()).map(|_| "ausgewählt".into()).unwrap_or_default()),
                    tu: Box::new(move |k, lege| {
                        fraktion(k, &k2, &n2).wappen = lege("wappen", &p)?;
                        Ok(())
                    }),
                });
            }
            let mut vertreter = BTreeSet::new();
            for x in liste(f, "vertreter") {
                self.figur(x, Some((&kennung, &name)), status(f), &mut vertreter);
            }
            for z in liste(f, "ziele") {
                self.ziel(z, &kennung, &name, &mut ziele);
            }
            for s in liste(f, "sympathien") {
                self.sympathie(s, &kennung, &name, &namen);
            }
        }
    }

    fn ziel(&mut self, z: &Value, fk: &str, fname: &str, gesehen: &mut BTreeSet<String>) {
        let (kennung, text) = (wort(z, "kennung"), wort(z, "text"));
        if text.is_empty() || !self.einmalig(&kennung, gesehen, "Ein Ziel") {
            return;
        }
        let art = if wort(z, "art") == "neben" { "neben" } else { "haupt" };
        let stand = Some(wort(z, "stand")).filter(|s| ["offen", "teilweise", "erreicht", "gescheitert"].contains(&s.as_str()));
        let (wenn, teils, sicht) = (wort(z, "erreicht_wenn"), wort(z, "teilweise_wenn"), sicht(z));
        let (f1, n1, z1) = (fk.to_string(), fname.to_string(), kennung.clone());
        let (f2, n2) = (f1.clone(), n1.clone());
        self.dazu(Posten {
            id: format!("ziel-{kennung}"),
            gruppe: "Fraktionen",
            titel: format!("Ziel von {fname}"),
            status: status(z),
            datei: false,
            zeige: Box::new(move |k| {
                let f = finde_fraktion(k, &f1, &n1).map(|i| &k.fraktionen[i]);
                f.and_then(|f| finde_ziel(f, &z1).map(|i| &f.ziele[i])).map(|z| zeilen(&[("", &z.text), ("Stand", &z.stand), ("", sichtwort(&z.sicht)), ("Erreicht, wenn", &z.erreicht_wenn), ("Teilweise, wenn", &z.teilweise_wenn)])).unwrap_or_default()
            }),
            tu: Box::new(move |k, _| {
                let f = fraktion(k, &f2, &n2);
                let i = finde_ziel(f, &kennung).unwrap_or_else(|| {
                    f.ziele.push(Ziel { id: neue_id(), kennung: kennung.clone(), art: art.into(), stand: "offen".into(), ..Default::default() });
                    f.ziele.len() - 1
                });
                let x = &mut f.ziele[i];
                x.text.clone_from(&text);
                x.art = art.into();
                setze(&mut x.stand, stand.as_deref().unwrap_or_default());
                setze(&mut x.erreicht_wenn, &wenn);
                setze(&mut x.teilweise_wenn, &teils);
                setze_sicht(&mut x.sicht, &sicht);
                Ok(())
            }),
        });
    }

    fn sympathie(&mut self, s: &Value, fk: &str, fname: &str, namen: &[(String, String)]) {
        let zu = wort(s, "zu");
        let Some(wert) = s["wert"].as_i64().filter(|w| (-3..=3).contains(w)) else {
            return self.mangel(format!("Eine Sympathie von {fname} hat keinen Wert von -3 bis +3."));
        };
        let Some((_, zuname)) = namen.iter().find(|(k, _)| *k == zu).cloned() else {
            return self.mangel(format!("{fname} hat eine Sympathie zu „{zu}“, aber diese Fraktion steht nicht im Formular."));
        };
        let (grund, sicht) = (wort(s, "grund"), sicht(s));
        let (f1, n1, z1, zn1) = (fk.to_string(), fname.to_string(), zu.clone(), zuname.clone());
        let (f2, n2, zu2, zn2) = (f1.clone(), n1.clone(), zu.clone(), zuname.clone());
        self.dazu(Posten {
            id: format!("sympathie-{fk}-{zu}"),
            gruppe: "Fraktionen",
            titel: format!("{fname} zu {zuname}"),
            status: status(s),
            datei: false,
            zeige: Box::new(move |k| {
                let ziel = finde_fraktion(k, &z1, &zn1).map(|i| k.fraktionen[i].id.clone());
                let f = finde_fraktion(k, &f1, &n1).map(|i| &k.fraktionen[i]);
                f.zip(ziel).and_then(|(f, z)| f.sympathien.iter().find(|s| s.id == z)).map(|s| zeilen(&[("Wert", &format!("{:+}", s.wert)), ("Grund", &s.grund), ("", sichtwort(&s.sicht))])).unwrap_or_default()
            }),
            tu: Box::new(move |k, _| {
                let ziel = fraktion(k, &zu2, &zn2).id.clone();
                let f = fraktion(k, &f2, &n2);
                let i = f.sympathien.iter().position(|s| s.id == ziel).unwrap_or_else(|| {
                    f.sympathien.push(Sympathie { id: ziel, ..Default::default() });
                    f.sympathien.len() - 1
                });
                f.sympathien[i].wert = wert;
                setze(&mut f.sympathien[i].grund, &grund);
                setze_sicht(&mut f.sympathien[i].sicht, &sicht);
                Ok(())
            }),
        });
    }

    /// Ein Vertreter einer Fraktion oder eine Figur ohne eine (0.6.19). Das
    /// Bild ist ein eigener Posten, wie das Wappen.
    fn figur(&mut self, v: &Value, bei: Option<(&str, &str)>, sonst: String, gesehen: &mut BTreeSet<String>) {
        let (kennung, name) = (wort(v, "kennung"), wort(v, "name"));
        if !self.einmalig(&kennung, gesehen, "Eine Figur") {
            return;
        }
        let st = if v.get("status").is_some() { status(v) } else { sonst };
        let artikel = self.artikel(&wort(v, "wikiartikel"), "");
        let felder = ["rolle", "volk", "notiz"].map(|f| wort(v, f));
        // `sichtbar` gilt für alles, was nichts Eigenes sagt.
        let ganz = sicht(v);
        let einzeln = |feld: &str| v.get(feld).map(|w| match w.as_str().map(str::trim) { Some(s @ ("alle" | "zugeordnet")) => s.to_string(), _ => String::new() }).or_else(|| ganz.clone());
        let sichten = ["name_sichtbar", "rolle_sichtbar", "bild_sichtbar"].map(einzeln);
        let wo = bei.map(|(k, n)| (k.to_string(), n.to_string()));
        let id = format!("{}-{kennung}", wo.as_ref().map_or("ohne", |(k, _)| k.as_str()));
        let zusatz = wo.as_ref().map(|(_, n)| format!(" ({n})")).unwrap_or_default();
        let (w1, k1, n1) = (wo.clone(), kennung.clone(), name.clone());
        let (w2, k2, n2) = (wo.clone(), kennung.clone(), name.clone());
        let bild_sicht = sichten[2].clone();
        self.dazu(Posten {
            id: format!("figur-{id}"),
            gruppe: FIGUREN,
            titel: format!("{name}{zusatz}"),
            status: st.clone(),
            datei: false,
            zeige: Box::new(move |k| sieh_figur(k, &w1, &k1, &n1).map(|v| zeilen(&[("", &v.name), ("Name", sichtwort(&v.name_sicht)), ("Rolle", &v.rolle), ("Rolle", if v.rolle.is_empty() { "" } else { sichtwort(&v.rolle_sicht) }), ("Bild", sichtwort(&v.bild_sicht)), ("Volk", &v.volk), ("Notiz", &v.notiz)])).unwrap_or_default()),
            tu: Box::new(move |k, _| {
                let x = figur(k, &w2, &k2, &n2);
                setze(&mut x.name, &n2);
                for (ziel, neu) in [&mut x.rolle, &mut x.volk, &mut x.notiz].into_iter().zip(&felder) {
                    setze(ziel, neu);
                }
                setze(&mut x.artikel, &artikel);
                for (ziel, neu) in [&mut x.name_sicht, &mut x.rolle_sicht, &mut x.bild_sicht].into_iter().zip(&sichten) {
                    setze_sicht(ziel, neu);
                }
                Ok(())
            }),
        });
        let bild = wort(v, "bild");
        if let Some(p) = (!bild.is_empty()).then(|| self.pfad(&bild, GROESSTE_DATEI)).flatten() {
            let (w1, k1, n1) = (wo.clone(), kennung.clone(), name.clone());
            self.dazu(Posten {
                id: format!("figurbild-{id}"),
                gruppe: FIGUREN,
                titel: format!("Bild: {name}{zusatz}"),
                status: st,
                datei: true,
                zeige: Box::new(move |k| sieh_figur(k, &w1, &k1, &n1).filter(|v| !v.bild.is_empty()).map(|_| "ausgewählt".into()).unwrap_or_default()),
                tu: Box::new(move |k, lege| {
                    let neu = lege("portraet", &p)?;
                    let x = figur(k, &wo, &kennung, &name);
                    x.bild = neu;
                    setze_sicht(&mut x.bild_sicht, &bild_sicht);
                    Ok(())
                }),
            });
        }
    }

    fn figuren(&mut self) {
        let v = self.formular("figuren_ohne_fraktion.yaml");
        let mut gesehen = BTreeSet::new();
        for f in liste(&v, "figuren") {
            self.figur(f, None, status(f), &mut gesehen);
        }
    }

    /// Lage, Wissen, Ressourcen und Pläne je Fraktion (0.6.19).
    fn machtapparat(&mut self) {
        let v = self.formular("machtapparat.yaml");
        let reisen = self.formular("reisen.yaml");
        let rahmen = &reisen["zeitrahmen"];
        let (heute, st) = match wort(rahmen, "heute") {
            h if h.is_empty() => (wort(&v, "stand_vom"), "bestaetigt".to_string()),
            h => (h, status(rahmen)),
        };
        if !heute.is_empty() {
            self.dazu(Posten { id: "heute".into(), gruppe: MACHT, titel: "Tag der Handlung".into(), status: st, datei: false, zeige: Box::new(|k| k.heute.clone()), tu: Box::new(move |k, _| { k.heute.clone_from(&heute); Ok(()) }) });
        }
        for (i, t) in liste(&reisen, "termine").iter().enumerate() {
            let (datum, titel, fertig) = (wort(t, "datum"), wort(t, "titel"), t["erledigt"].as_bool() == Some(true));
            if datum.is_empty() || titel.is_empty() {
                self.mangel("Ein Termin ohne Datum oder Titel wird übergangen.");
                continue;
            }
            let finde = |k: &Kampagne, titel: &str| k.termine.iter().position(|t| schlicht(&t.titel) == schlicht(titel));
            let t1 = titel.clone();
            self.dazu(Posten {
                id: format!("termin-{i}"),
                gruppe: MACHT,
                titel: format!("Termin: {titel}"),
                status: status(t),
                datei: false,
                zeige: Box::new(move |k| finde(k, &t1).map(|i| zeilen(&[("", &k.termine[i].datum), ("", if k.termine[i].fertig { "erledigt" } else { "" })])).unwrap_or_default()),
                tu: Box::new(move |k, _| {
                    let i = finde(k, &titel).unwrap_or_else(|| {
                        k.termine.push(Termin { id: neue_id(), titel: titel.clone(), ..Default::default() });
                        k.termine.len() - 1
                    });
                    k.termine[i].datum.clone_from(&datum);
                    k.termine[i].fertig |= fertig;
                    Ok(())
                }),
            });
        }
        let namen: Vec<(String, String)> = self.fraktionsnamen.clone();
        let (mut gesehen, mut plaene) = (BTreeSet::new(), BTreeSet::new());
        for x in liste(&v, "kontrahenten") {
            let fk = wort(x, "fraktion");
            if !self.einmalig(&fk, &mut gesehen, "Ein Eintrag im Machtapparat") {
                continue;
            }
            let fname = namen.iter().find(|(k, _)| *k == fk).map_or(fk.clone(), |(_, n)| n.clone());
            self.lage(x, &fk, &fname);
            for p in liste(x, "plaene") {
                self.plan(p, &fk, &fname, &mut plaene);
            }
        }
    }

    fn lage(&mut self, x: &Value, fk: &str, fname: &str) {
        let (f, n) = (fk.to_string(), fname.to_string());
        let posten = |art: &str, titel: &str, status: String, zeige: fn(&Fraktion) -> String, tu: Box<dyn Fn(&mut Fraktion)>| {
            let (f1, n1, f2, n2) = (f.clone(), n.clone(), f.clone(), n.clone());
            Posten {
                id: format!("{art}-{f}"),
                gruppe: MACHT,
                titel: format!("{titel}: {n}"),
                status,
                datei: false,
                zeige: Box::new(move |k| finde_fraktion(k, &f1, &n1).map(|i| zeige(&k.fraktionen[i])).unwrap_or_default()),
                tu: Box::new(move |k, _| { tu(fraktion(k, &f2, &n2)); Ok(()) }),
            }
        };
        let kurz = wort(x, "kurzlage");
        if !kurz.is_empty() {
            // Ohne eigenen Stand gilt der Satz wie die Lieferung selbst.
            let st = if x.get("status").is_some() { status(x) } else { "bestaetigt".into() };
            self.dazu(posten("lage", "Lage", st, |f| f.kurzlage.clone(), Box::new(move |f| f.kurzlage.clone_from(&kurz))));
        }
        let wissen: Vec<Wissen> = liste(x, "wissen").iter().map(|w| Wissen { text: wort(w, "text"), stufe: match wort(w, "stufe").as_str() { "weiss" | "weiß" => "weiss", "beweise" | "hat_beweise" => "beweise", _ => "ahnt" }.into(), seit: wort(w, "seit"), woher: wort(w, "woher"), ..Default::default() }).filter(|w| !w.text.is_empty()).collect();
        if !wissen.is_empty() {
            self.dazu(posten("wissen", "Wissen", gemeinsam(liste(x, "wissen")), |f| f.wissen.iter().map(|w| format!("{}: {}", match w.stufe.as_str() { "weiss" => "weiß", "beweise" => "hat Beweise", _ => "ahnt" }, w.text)).collect::<Vec<_>>().join("\n"), Box::new(move |f| {
                for w in &wissen {
                    match f.wissen.iter_mut().find(|a| schlicht(&a.text) == schlicht(&w.text)) {
                        Some(a) => {
                            a.stufe.clone_from(&w.stufe);
                            setze(&mut a.seit, &w.seit);
                            setze(&mut a.woher, &w.woher);
                        }
                        None => f.wissen.push(Wissen { id: neue_id(), ..w.clone() }),
                    }
                }
            })));
        }
        let mut ressourcen = vec![];
        for r in liste(x, "ressourcen").iter().filter(|r| !wort(r, "name").is_empty()) {
            let stufe = ganzzahl(r, "stufe").filter(|s| (0..=5).contains(s));
            if stufe.is_none() {
                self.mangel(format!("„{}“ bei {fname} hat keine Stufe von 0 bis 5.", wort(r, "name")));
            }
            ressourcen.push((stufe, Ressource { name: wort(r, "name"), stufe: stufe.unwrap_or(0) as u32, zahl: ganzzahl(r, "zahl"), notiz: wort(r, "notiz"), ..Default::default() }));
        }
        if !ressourcen.is_empty() {
            self.dazu(posten("ressourcen", "Ressourcen", gemeinsam(liste(x, "ressourcen")), |f| f.ressourcen.iter().map(|r| format!("{}: Stufe {}{}{}", r.name, r.stufe, r.zahl.map(|z| format!(", Zahl {z}")).unwrap_or_default(), if r.notiz.is_empty() { String::new() } else { format!(", {}", r.notiz) })).collect::<Vec<_>>().join("\n"), Box::new(move |f| {
                for (stufe, r) in &ressourcen {
                    match f.ressourcen.iter_mut().find(|a| schlicht(&a.name) == schlicht(&r.name)) {
                        Some(a) => {
                            a.stufe = stufe.map_or(a.stufe, |s| s as u32);
                            a.zahl = r.zahl.or(a.zahl);
                            setze(&mut a.notiz, &r.notiz);
                        }
                        None => f.ressourcen.push(Ressource { id: neue_id(), ..r.clone() }),
                    }
                }
            })));
        }
    }

    fn plan(&mut self, p: &Value, fk: &str, fname: &str, gesehen: &mut BTreeSet<String>) {
        let (kennung, titel) = (wort(p, "kennung"), wort(p, "titel"));
        if !self.einmalig(&kennung, gesehen, "Ein Plan") {
            return;
        }
        let felder = ["ziel", "ausloeser", "beginn", "bis", "anzeichen", "gegenmittel", "folge"].map(|f| wort(p, f));
        let stand = Some(wort(p, "stand")).filter(|s| ["idee", "laeuft", "ruht", "erledigt", "gescheitert"].contains(&s.as_str()));
        let mut schritte: Vec<(Option<i64>, Planschritt)> = vec![];
        for s in liste(p, "schritte").iter().filter(|s| !wort(s, "text").is_empty()) {
            let dauer = ganzzahl(s, "dauer_tage").filter(|d| (0..=100_000).contains(d));
            if dauer.is_none() && wort(s, "termin").is_empty() {
                self.mangel(format!("Im Plan „{titel}“ hat der Schritt „{}“ weder Dauer noch Termin.", wort(s, "text")));
            }
            schritte.push((dauer, Planschritt { text: wort(s, "text"), dauer: dauer.unwrap_or(0), termin: wort(s, "termin"), von: wort(s, "von"), nach: wort(s, "nach"), wer: wort(s, "wer"), fertig: s["erledigt"].as_bool() == Some(true), ..Default::default() }));
        }
        let finde = |f: &Fraktion, kennung: &str| f.plaene.iter().position(|p| p.kennung == kennung || p.id == kennung);
        let (f1, n1, k1) = (fk.to_string(), fname.to_string(), kennung.clone());
        let (f2, n2) = (f1.clone(), n1.clone());
        self.dazu(Posten {
            id: format!("plan-{kennung}"),
            gruppe: MACHT,
            titel: format!("Plan von {fname}: {titel}"),
            status: status(p),
            datei: false,
            zeige: Box::new(move |k| {
                let f = finde_fraktion(k, &f1, &n1).map(|i| &k.fraktionen[i]);
                f.and_then(|f| finde(f, &k1).map(|i| &f.plaene[i])).map(|p| zeilen(&[("", &p.titel), ("Stand", &p.stand), ("Beginn", &p.beginn), ("Bis", &p.bis), ("Ziel", &p.ziel), ("Auslöser", &p.ausloeser), ("Schritte", &p.schritte.iter().map(|s| format!("{} ({}{})", s.text, if s.termin.is_empty() { format!("{} Tage", s.dauer) } else { format!("bis {}", s.termin) }, if s.fertig { ", erledigt" } else { "" })).collect::<Vec<_>>().join("; ")), ("Anzeichen", &p.anzeichen), ("Gegenmittel", &p.gegenmittel), ("Folge", &p.folge)])).unwrap_or_default()
            }),
            tu: Box::new(move |k, _| {
                let f = fraktion(k, &f2, &n2);
                let i = finde(f, &kennung).unwrap_or_else(|| {
                    f.plaene.push(Plan { id: neue_id(), kennung: kennung.clone(), stand: "idee".into(), ..Default::default() });
                    f.plaene.len() - 1
                });
                let x = &mut f.plaene[i];
                setze(&mut x.titel, &titel);
                setze(&mut x.stand, stand.as_deref().unwrap_or_default());
                for (ziel, neu) in [&mut x.ziel, &mut x.ausloeser, &mut x.beginn, &mut x.bis, &mut x.anzeichen, &mut x.gegenmittel, &mut x.folge].into_iter().zip(&felder) {
                    setze(ziel, neu);
                }
                // Derselbe Satz kann zweimal im Plan stehen, etwa hin und zurück.
                let mut vergeben = BTreeSet::new();
                for (dauer, s) in &schritte {
                    let da = x.schritte.iter().position(|a| !vergeben.contains(&a.id) && schlicht(&a.text) == schlicht(&s.text));
                    let i = da.unwrap_or_else(|| {
                        x.schritte.push(Planschritt { id: neue_id(), text: s.text.clone(), ..Default::default() });
                        x.schritte.len() - 1
                    });
                    let a = &mut x.schritte[i];
                    vergeben.insert(a.id.clone());
                    a.dauer = dauer.unwrap_or(a.dauer);
                    for (ziel, neu) in [(&mut a.termin, &s.termin), (&mut a.von, &s.von), (&mut a.nach, &s.nach), (&mut a.wer, &s.wer)] {
                        setze(ziel, neu);
                    }
                    // Was hier abgehakt ist, bleibt es.
                    a.fertig |= s.fertig;
                }
                Ok(())
            }),
        });
    }

    fn quests(&mut self) {
        let v = self.formular("quests.yaml");
        let mut gesehen = BTreeSet::new();
        for q in liste(&v, "quests") {
            let (kennung, titel) = (wort(q, "kennung"), wort(q, "titel"));
            if !self.einmalig(&kennung, &mut gesehen, "Eine Quest") {
                continue;
            }
            let artikel = self.artikel(&wort(q, "wikiartikel"), "");
            let felder = ["beschreibung", "auftraggeber", "notizen_spielleitung"].map(|f| wort(q, f));
            let (belohnung, offen) = (wort(&q["belohnung"], "text"), sicht(&q["belohnung"]).map(|s| !s.is_empty()));
            let art = if wort(q, "art") == "neben" { "neben" } else { "haupt" };
            let stand = Some(wort(q, "stand")).filter(|s| ["offen", "laeuft", "erledigt", "gescheitert"].contains(&s.as_str()));
            let schritte: Vec<(String, bool, bool)> = liste(q, "schritte").iter().map(|s| (wort(s, "text"), s["fertig"].as_bool() == Some(true), sicht(s).is_some_and(|x| x.is_empty()))).filter(|s| !s.0.is_empty()).collect();
            let (k1, sicht) = (kennung.clone(), sicht(q));
            self.dazu(Posten {
                id: format!("quest-{kennung}"),
                gruppe: "Quests",
                titel: titel.clone(),
                status: status(q),
                datei: false,
                zeige: Box::new(move |k| {
                    finde_quest(k, &k1).map(|i| &k.quests[i]).map(|q| zeilen(&[("", &q.titel), ("", sichtwort(&q.sicht)), ("Stand", &q.stand), ("", &q.text), ("Auftraggeber", &q.auftrag), ("Belohnung", &q.belohnung), ("Schritte", &q.schritte.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("; ")), ("Notiz", &q.notiz)])).unwrap_or_default()
                }),
                tu: Box::new(move |k, _| {
                    let i = finde_quest(k, &kennung).unwrap_or_else(|| {
                        k.quests.push(Quest { id: neue_id(), kennung: kennung.clone(), stand: "offen".into(), ..Default::default() });
                        k.quests.len() - 1
                    });
                    let x = &mut k.quests[i];
                    x.art = art.into();
                    setze(&mut x.titel, &titel);
                    setze(&mut x.text, &felder[0]);
                    setze(&mut x.auftrag, &felder[1]);
                    setze(&mut x.notiz, &felder[2]);
                    setze(&mut x.artikel, &artikel);
                    setze(&mut x.belohnung, &belohnung);
                    setze(&mut x.stand, stand.as_deref().unwrap_or_default());
                    x.belohnung_frei = offen.unwrap_or(x.belohnung_frei);
                    setze_sicht(&mut x.sicht, &sicht);
                    for (text, fertig, geheim) in &schritte {
                        if !x.schritte.iter().any(|s| s.text == *text) {
                            x.schritte.push(Schritt { id: neue_id(), text: text.clone(), fertig: *fertig, geheim: *geheim, ..Default::default() });
                        }
                    }
                    Ok(())
                }),
            });
        }
    }

    /// Alles aus `texte_spielleitung` wird zu Notizen, die nur sie sieht.
    fn texte(&mut self) {
        fn sammle(o: &Path, rel: &str, tiefe: usize, aus: &mut Vec<String>) {
            for e in std::fs::read_dir(o).into_iter().flatten().flatten() {
                let name = format!("{rel}/{}", e.file_name().to_string_lossy());
                let Ok(art) = e.file_type() else { continue };
                if art.is_dir() && tiefe < 4 {
                    sammle(&e.path(), &name, tiefe + 1, aus);
                } else if art.is_file() && name.to_lowercase().ends_with(".md") && aus.len() < 500 {
                    aus.push(name);
                }
            }
        }
        const GEHEIM: &str = "texte_spielleitung";
        let mut alle = vec![];
        sammle(&self.wurzel.join(GEHEIM), GEHEIM, 0, &mut alle);
        alle.sort();
        for rel in alle {
            let Some(t) = self.text(&rel) else { continue };
            // Was die App selbst dorthin schrieb, steht schon hier.
            if t.is_empty() || t.contains(crate::kampagnentexte::NUR_ZUM_LESEN) {
                continue;
            }
            let titel = rel[GEHEIM.len() + 1..rel.len() - 3].replace('/', ", ").replace('_', " ");
            self.dazu(notiz(format!("notiz-{rel}"), titel, t, "bestaetigt".into()));
        }
        for (datei, titel) in [("uebergabe.md", "Übergabe"), ("sonderwuensche.md", "Wünsche an die App")] {
            if self.wurzel.join(datei).is_file() {
                if let Some(text) = self.text(datei) {
                    self.aus.zettel.push(Zettel { titel: titel.into(), text });
                }
            }
        }
    }
}

impl Leser<'_> {
    /// Nennt jede Datei, die bis hierher niemand gelesen hat. Zuletzt rufen.
    fn ungelesene(&mut self) {
        fn sammle(o: &Path, tiefe: usize, aus: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(o).into_iter().flatten().flatten() {
                let Ok(art) = e.file_type() else { continue };
                if art.is_dir() && tiefe < 6 {
                    sammle(&e.path(), tiefe + 1, aus);
                } else if art.is_file() && aus.len() < 2_000 {
                    aus.push(e.path());
                }
            }
        }
        let mut alle = vec![];
        sammle(&self.wurzel, 0, &mut alle);
        alle.sort();
        for p in alle {
            let name = p.strip_prefix(&self.wurzel).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            let still = name.rsplit('/').next().is_some_and(|n| n.starts_with('.') || n.eq_ignore_ascii_case("desktop.ini") || n.eq_ignore_ascii_case("thumbs.db"));
            if !still && !self.gelesen.contains(&p) {
                self.aus.uebrig.push(Uebrig { datei: name, ..Default::default() });
            }
        }
    }
}

/// Liest den Ordner. Ein Fehler ist nur, dass er keine Lieferung ist.
pub fn lies(ordner: &Path, um: &Umfeld) -> Ergebnis<Lieferung> {
    let wurzel = ordner.canonicalize().map_err(Fehler::datei(ordner))?;
    if !["kampagne.yaml", "fraktionen.yaml", "gestaltung.yaml", "quests.yaml", "machtapparat.yaml", "reisen.yaml", "figuren_ohne_fraktion.yaml", "karte.yaml"].iter().any(|f| wurzel.join(f).is_file()) {
        return Err(abgelehnt("In diesem Ordner liegt keine Kampagne. Gesucht wird zum Beispiel „kampagne.yaml“."));
    }
    let aus = Lieferung { kennung: String::new(), fassung: String::new(), name: String::new(), posten: vec![], maengel: vec![], kaputt: false, zettel: vec![], uebrig: vec![] };
    let mut l = Leser { wurzel, gelesen: BTreeSet::new(), um, fraktionsnamen: vec![], aus };
    l.stammdaten();
    l.gestaltung();
    l.fraktionen();
    l.figuren();
    l.machtapparat();
    l.karte();
    l.reisen();
    l.quests();
    l.texte();
    l.ungelesene();
    Ok(l.aus)
}

impl Lieferung {
    pub fn kennung(&self) -> &str {
        &self.kennung
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Was sich an `k` ändern würde. Dabei wird nichts geschrieben.
    /// Der Stand, auf dem die Lieferung beruht. Leer: nicht genannt.
    pub fn fassung(&self) -> &str {
        &self.fassung
    }

    pub fn vorschau(&self, k: &Kampagne) -> Vorschau {
        self.vorschau_seit(k, None)
    }

    /// Wie [`Self::vorschau`]. Mit `damals`, dem Stand, den das Projekt gelesen
    /// hat, fällt jede Stelle auf, die sich seither in der App geändert hat:
    /// Sie ist nicht angehakt und zeigt alle drei Fassungen.
    pub fn vorschau_seit(&self, k: &Kampagne, damals: Option<&Kampagne>) -> Vorschau {
        let mut aus = Vorschau { name: self.name.clone(), kennung: self.kennung.clone(), maengel: self.maengel.clone(), geht: !self.kaputt, zettel: self.zettel.clone(), uebrig: self.uebrig.clone(), veraltet: !self.fassung.is_empty() && self.fassung != crate::kampagnentexte::fassung(k), ..Default::default() };
        let nur_so = |_: &str, _: &Path| Ok("neu".to_string());
        for p in &self.posten {
            let mut danach = k.clone();
            if (p.tu)(&mut danach, &nur_so).is_err() {
                continue;
            }
            if danach == *k {
                aus.gleich += 1;
                continue;
            }
            let vorher = (p.zeige)(k);
            let frueher = damals.map(|d| (p.zeige)(d)).filter(|d| *d != vorher);
            let an = p.status == "bestaetigt" && !((p.datei || p.gruppe == MACHT || p.gruppe == karte::KARTE) && !vorher.is_empty()) && frueher.is_none();
            let nachher = if p.datei { "aus der Lieferung".into() } else { (p.zeige)(&danach) };
            aus.zeilen.push(Zeile { id: p.id.clone(), gruppe: p.gruppe.into(), titel: p.titel.clone(), status: p.status.clone(), neu: vorher.is_empty(), vorher, nachher, an, geaendert: frueher.is_some(), damals: frueher.unwrap_or_default() });
        }
        aus
    }

    /// Übernimmt die angehakten Posten. Scheitert einer, gilt keiner.
    pub fn uebernimm(&self, k: &Kampagne, an: &[String], lege: Lege) -> Ergebnis<Kampagne> {
        if self.kaputt {
            return Err(abgelehnt("Diese Lieferung hat Fehler. Übernommen wurde nichts."));
        }
        let mut neu = k.clone();
        for p in self.posten.iter().filter(|p| an.contains(&p.id)) {
            (p.tu)(&mut neu, lege)?;
        }
        if !self.kennung.is_empty() {
            neu.kennung.clone_from(&self.kennung);
        }
        Ok(neu)
    }
}

#[cfg(test)]
#[path = "rueckgabe_tests.rs"]
mod tests;
