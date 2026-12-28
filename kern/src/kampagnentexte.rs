//! Kampagnen als lesbare Dateien für KI-Projekte (0.6.9).
//!
//! Der Ordner „Kampagnen-Texte“ liegt neben dem Datenordner und wird wie
//! „Wiki-Texte“ geführt ([`crate::wikitexte::Schreiber`]). Je Kampagne steht
//! dort ein Ordner mit denselben Formularen, die [`crate::rueckgabe`] liest:
//! Ein KI-Projekt liest den Stand und antwortet in derselben Form.
//!
//! Darin steht auch Geheimes. Kontonamen der Spieler stehen nie darin.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::bogen::Bogen;
use crate::fehler::Ergebnis;
use crate::kampagne::{Kampagne, Nennung, blogs};
use crate::regelwerk::Regelwerk;

pub const ORDNER: &str = "Kampagnen-Texte";
/// Steht in Dateien, die beim Einlesen übergangen werden.
pub const NUR_ZUM_LESEN: &str = "<!-- Von der App geschrieben, nur zum Lesen. -->";
pub const BEIGABEN: &[(&str, &str)] = &[("LIESMICH.md", LIESMICH)];

const LIESMICH: &str = "# Kampagnen-Texte

Die App „Kaiserreich“ schreibt diesen Ordner und hält ihn aktuell. Änderungen
hier gehen verloren.

**Achtung: Hier steht auch Geheimes.** Nichts davon ist für Spieler bestimmt,
außer dem Ordner `texte_spieler` und Angaben mit `sichtbar: alle`.

## Je Kampagne ein Ordner

- `kampagne.yaml`: Name, Stand, Plätze, Charaktere, Völker, Seite der Spieler
- `gestaltung.yaml`: Farbtöne
- `fraktionen.yaml`: Fraktionen, Ziele, Sympathien
- `quests.yaml`: Quests und ihre Schritte
- `ereignisse.yaml`: was geschah und noch nicht im Wiki steht
- `werkzeuge.yaml`: Fächer, Siegel, Bücher und Tabellen, samt dem, was die Spieler hineingeschrieben haben (nur zum Lesen)
- `charaktere/`: je Charakter alle Werte, wie die App sie rechnet (nur zum Lesen)
- `bilder.yaml` und `bilder/`: die Bilder der Kampagne als Kopie (nur zum Ansehen)
- `texte_spieler/`: was die Spieler lesen, auch ihre Blogs

In `geaendert.txt` ganz oben im Ordner steht, wann die App welche Datei
zuletzt geändert hat, das Neueste zuerst. So siehst du, was seit deinem
letzten Lesen neu ist.
- `texte_spielleitung/`: geheime Notizen, Vorbereitung und Protokolle

`sichtbar` ist `niemand`, `zugeordnet` oder `alle`.

## Änderungen vorschlagen

Lege einen eigenen Ordner `Rueckgabe` mit denselben Formularen an, nie hier.
Am einfachsten liegt er unter `Eingang/` in diesem Ordner: Dort sieht die App
von selbst nach und meldet eine neue Lieferung. In `Eingang/` schreibt nur das
Projekt, überall sonst nur die App.
Übernimm die Zeile `fassung` aus `kampagne.yaml` unverändert in deine Lieferung.
Daran erkennt die App, ob sich seit deinem Lesen etwas geändert hat.
Lass jede `kennung` unverändert, dann erkennt die App den Eintrag wieder. Es
genügt, was sich ändern soll. Setze `status` auf `vorschlag`, oder auf
`bestaetigt`, wenn die Spielleitung es gesagt hat. Gelöscht wird beim Einlesen
nie etwas. `ereignisse.yaml` und die Sitzungen liest die App nicht ein.
";

/// Ein Fingerabdruck des Standes (0.6.12). Eine Lieferung nennt den, auf dem
/// sie beruht: So fällt auf, wenn sich inzwischen etwas geändert hat.
pub fn fassung(k: &Kampagne) -> String {
    use sha2::{Digest, Sha256};
    let mut h = crate::schutz::hex(&Sha256::digest(serde_json::to_vec(k).unwrap_or_default()));
    h.truncate(16);
    h
}

/// Der Ordner, in den nur das Kampagnenprojekt schreibt.
pub const EINGANG: &str = "Eingang";

/// Wo der Ordner für diesen Datenordner liegt: daneben, nie darin.
pub fn ordner_neben(datenordner: &Path) -> Ergebnis<PathBuf> {
    crate::wikitexte::platz_neben(datenordner, ORDNER)
}

fn sichtbar(s: &str) -> &str {
    if s.is_empty() { "niemand" } else { s }
}

fn kennung<'a>(kennung: &'a str, id: &'a str) -> &'a str {
    if kennung.is_empty() { id } else { kennung }
}

/// Ein Dateiname, der sich auf jedem Gerät schreiben lässt, höchstens einmal.
fn dateiname(titel: &str, sonst: &str, benutzt: &mut BTreeSet<String>) -> String {
    let sauber: String = titel.chars().map(|c| if c.is_alphanumeric() || " -,()".contains(c) { c } else { ' ' }).collect();
    let sauber: String = sauber.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect();
    let anfang = if sauber.trim().is_empty() { sonst.to_string() } else { crate::dateiname::dateiname(sauber.trim()) };
    let mut name = anfang.clone();
    let mut n = 2;
    while !benutzt.insert(name.to_lowercase()) {
        name = format!("{anfang} {n}");
        n += 1;
    }
    name
}

fn formular(kopf: &str, wert: &Value) -> String {
    format!("# {kopf}\n{}", serde_saphyr::to_string(wert).unwrap_or_default())
}

/// Alle Dateien der genannten Kampagnen: Pfad im Ordner und Inhalt.
pub fn texte(kampagnen: &[Kampagne], boegen: &BTreeMap<String, Bogen>, r: &Regelwerk) -> BTreeMap<String, String> {
    texte_mit_bildern(kampagnen, boegen, r, &|_, _| None)
}

/// Wie [`texte`], dazu je Kampagne `bilder.yaml` (0.6.12): wo ihre Bilder und
/// Dateien auf diesem PC liegen. Kopiert wird nichts, ein Projekt öffnet sie
/// dort zum Ansehen.
pub fn texte_mit_bildern(kampagnen: &[Kampagne], boegen: &BTreeMap<String, Bogen>, r: &Regelwerk, pfad: &dyn Fn(&Kampagne, &str) -> Option<std::path::PathBuf>) -> BTreeMap<String, String> {
    let mut aus = BTreeMap::new();
    let mut benutzt = BTreeSet::new();
    for k in kampagnen {
        let ordner = dateiname(&k.name, "Kampagne ohne Namen", &mut benutzt);
        for (rel, text) in eine(k, boegen, r) {
            aus.insert(format!("{ordner}/{rel}"), text);
        }
        let bilder: Vec<Value> = k.dateien().iter().filter_map(|d| pfad(k, d).map(|p| json!({ "datei": d, "liegt_in": p.to_string_lossy() }))).collect();
        if !bilder.is_empty() {
            aus.insert(format!("{ordner}/bilder.yaml"), formular("Bilder und Dateien der Kampagne, als Kopie. Nur zum Ansehen", &json!({ "bilder": bilder })));
        }
    }
    aus
}

fn eine(k: &Kampagne, boegen: &BTreeMap<String, Bogen>, r: &Regelwerk) -> BTreeMap<String, String> {
    let mut aus = BTreeMap::new();
    let regel = |id: &str| r.eintrag(id).map_or(id.to_string(), |e| e.name.clone());
    let wahl = |b: &Bogen, art: &str| b.wahl.iter().find(|w| w.art == art).map(|w| r.eintrag(&w.vorlage).map_or(w.name.clone(), |e| e.name.clone())).unwrap_or_default();
    let charakter = |id: &str| boegen.get(id).map(|b| b.name.clone()).unwrap_or_default();
    let charaktere = |l: &[Nennung]| l.iter().map(|n| charakter(&n.id)).filter(|n| !n.is_empty()).collect::<Vec<_>>();
    // Artikel stehen in den Formularen nur mit ihrer Kennung.
    let artikel = |a: &str| a.rsplit('/').next().unwrap_or_default().to_string();

    // Die Seite der Spieler, Texte als eigene Dateien.
    let mut namen = BTreeSet::new();
    let mut seite = vec![];
    for b in &k.bloecke {
        seite.push(match b.art.as_str() {
            "text" => {
                let datei = format!("texte_spieler/{}.md", dateiname(&b.titel, "Text", &mut namen));
                aus.insert(datei.clone(), format!("{}\n", b.text));
                json!({ "art": "text", "titel": b.titel, "datei": datei, "status": "bestaetigt" })
            }
            "artikel" => json!({ "art": "wikiartikel", "titel": b.titel, "kennung": artikel(&b.ziel), "status": "bestaetigt" }),
            "bild" => continue,
            art => json!({ "art": art, "status": "bestaetigt" }),
        });
    }
    let sitzt: Vec<&Bogen> = k.plaetze.iter().filter_map(|p| boegen.get(&p.bogen)).collect();
    aus.insert(
        "kampagne.yaml".into(),
        formular(
            "Stammdaten der Kampagne",
            &json!({
                "kampagne": { "kennung": kennung(&k.kennung, k.id.als_str()), "fassung": fassung(k), "name": k.name, "kurzbeschreibung": k.kurz, "stand": k.stand, "status": "bestaetigt" },
                "plaetze": { "anzahl": k.plaetze.len(), "status": "bestaetigt" },
                "charaktere": sitzt.iter().map(|b| json!({ "name": b.name, "volk": wahl(b, "volk"), "klasse": wahl(b, "unterklasse"), "level": b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0) })).collect::<Vec<_>>(),
                "erlaubte_voelker": { "alle": !k.nur_voelker, "auswahl": k.voelker.iter().map(|v| regel(&v.id)).collect::<Vec<_>>(), "status": "bestaetigt" },
                "freigaben": k.freigaben.iter().map(|f| (regel(&f.id), Value::Bool(true))).chain([("status".to_string(), "bestaetigt".into())]).collect::<serde_json::Map<_, _>>(),
                "fraktionen_anzeigen": k.mit_fraktionen,
                "kampagnenseite": seite,
            }),
        ),
    );
    aus.insert("gestaltung.yaml".into(), formular("Aussehen der Kampagne", &json!({ "farbton": { "hell": k.aussehen.hell, "dunkel": k.aussehen.dunkel, "status": "bestaetigt" } })));
    let fremd = |id: &str| k.fraktionen.iter().find(|f| f.id == id).map(|f| kennung(&f.kennung, &f.id));
    if !k.fraktionen.is_empty() {
        let alle: Vec<Value> = k
            .fraktionen
            .iter()
            .map(|f| {
                json!({
                    "kennung": kennung(&f.kennung, &f.id),
                    "name": f.name,
                    "wikiartikel": artikel(&f.artikel),
                    "farbe": f.farbe,
                    "darstellung": if f.stichpunkte { "stichpunkte" } else { "ausfuehrlich" },
                    "charaktere": charaktere(&f.charaktere),
                    "sichtbar": sichtbar(&f.sicht),
                    "status": "bestaetigt",
                    "beschreibung": { "text": f.text, "sichtbar": sichtbar(&f.text_sicht) },
                    "ziele": f.ziele.iter().map(|z| json!({ "kennung": kennung(&z.kennung, &z.id), "art": z.art, "text": z.text, "erreicht_wenn": z.erreicht_wenn, "teilweise_wenn": z.teilweise_wenn, "stand": z.stand, "sichtbar": sichtbar(&z.sicht), "status": "bestaetigt" })).collect::<Vec<_>>(),
                    "sympathien": f.sympathien.iter().filter_map(|s| Some(json!({ "zu": fremd(&s.id)?, "wert": s.wert, "grund": s.grund, "sichtbar": sichtbar(&s.sicht), "status": "bestaetigt" }))).collect::<Vec<_>>(),
                    "notizen_spielleitung": f.notiz,
                })
            })
            .collect();
        aus.insert("fraktionen.yaml".into(), formular("Fraktionen. sichtbar: niemand, zugeordnet oder alle", &json!({ "fraktionen": alle })));
    }
    if !k.quests.is_empty() {
        let alle: Vec<Value> = k
            .quests
            .iter()
            .map(|q| {
                json!({
                    "kennung": kennung(&q.kennung, &q.id),
                    "titel": q.titel,
                    "art": if q.art.is_empty() { "haupt" } else { &q.art },
                    "beschreibung": q.text,
                    "auftraggeber": q.auftrag,
                    "wikiartikel": artikel(&q.artikel),
                    "belohnung": { "text": q.belohnung, "sichtbar": if q.belohnung_frei { "alle" } else { "niemand" } },
                    "stand": q.stand,
                    "sichtbar": sichtbar(&q.sicht),
                    "charaktere": charaktere(&q.charaktere),
                    "schritte": q.schritte.iter().map(|s| json!({ "text": s.text, "fertig": s.fertig, "sichtbar": if s.geheim { "niemand" } else { "alle" } })).collect::<Vec<_>>(),
                    "notizen_spielleitung": q.notiz,
                    "status": "bestaetigt",
                })
            })
            .collect();
        aus.insert("quests.yaml".into(), formular("Quests. sichtbar: niemand, zugeordnet oder alle", &json!({ "quests": alle })));
    }
    let nummer = |id: &str| k.sitzungen.iter().find(|s| s.id == id).map(|s| s.nummer);
    let offen: Vec<Value> = k
        .ereignisse
        .iter()
        .filter(|e| e.weg == 0 && e.wohin.is_empty())
        .map(|e| json!({ "text": e.text, "sitzung": nummer(&e.sitzung), "weltdatum": e.welt, "charaktere": charaktere(&e.charaktere), "wikiartikel": e.artikel.iter().map(|a| artikel(&a.id)).collect::<Vec<_>>() }))
        .collect();
    if !offen.is_empty() {
        aus.insert("ereignisse.yaml".into(), formular("GEHEIM. Was geschah und noch nicht im Wiki steht. Nur zum Lesen", &json!({ "ereignisse": offen })));
    }

    let mut geheim = BTreeSet::new();
    for s in k.seiten.iter().filter(|s| !s.text.trim().is_empty()) {
        aus.insert(format!("texte_spielleitung/{}.md", dateiname(&s.titel, "Notiz", &mut geheim)), format!("{}\n", s.text));
    }
    let (mut abende, mut fuer_spieler) = (BTreeSet::new(), BTreeSet::new());
    for s in &k.sitzungen {
        let titel = format!("Sitzung {}{}", s.nummer, if s.titel.is_empty() { String::new() } else { format!(", {}", s.titel) });
        let kapitel = k.kapitel.iter().find(|x| x.id == s.kapitel).map(|x| x.titel.as_str()).unwrap_or_default();
        let kopf = [("Datum", s.datum.clone()), ("In der Welt von", s.welt_von.clone()), ("bis", s.welt_bis.clone()), ("Kapitel", kapitel.into()), ("Stand", s.stand.clone()), ("Dabei", charaktere(&s.charaktere).join(", "))];
        let mut t = format!("# {titel}\n\n{NUR_ZUM_LESEN}\n\n");
        kopf.iter().filter(|(_, w)| !w.is_empty()).for_each(|(n, w)| t.push_str(&format!("- {n}: {w}\n")));
        for (n, w) in [("Vorbereitung", &s.plan), ("Protokoll", &s.protokoll), ("Zusammenfassung", &s.zusammenfassung)] {
            if !w.trim().is_empty() {
                t.push_str(&format!("\n## {n}\n\n{w}\n"));
            }
        }
        let ereignisse: Vec<&str> = k.ereignisse.iter().filter(|e| e.sitzung == s.id && e.weg == 0).map(|e| e.text.as_str()).collect();
        if !ereignisse.is_empty() {
            t.push_str(&format!("\n## Ereignisse\n\n- {}\n", ereignisse.join("\n- ")));
        }
        aus.insert(format!("texte_spielleitung/Sitzungen/{}.md", dateiname(&titel, "Sitzung", &mut abende)), t);
        if s.frei && !s.zusammenfassung.trim().is_empty() {
            aus.insert(format!("texte_spieler/Sitzungen/{}.md", dateiname(&titel, "Sitzung", &mut fuer_spieler)), format!("# {titel}\n\n{NUR_ZUM_LESEN}\n\n{}\n", s.zusammenfassung));
        }
    }
    // Werkzeuge und volle Bogenwerte (0.6.12): Ein Kampagnenprojekt liest sie,
    // ohne dass jemand etwas kopiert. Beides ist nur zum Lesen.
    if !k.werkzeuge.is_empty() {
        let id = k.id.als_str();
        let werkzeuge: Vec<Value> = k
            .werkzeuge
            .iter()
            .map(|w| {
                let buch = format!("{id}/{}", w.id);
                let eintraege: Vec<Value> = sitzt
                    .iter()
                    .flat_map(|b| b.bucheintraege.iter().filter(|e| e.buch == buch).map(move |e| (b, e)))
                    .map(|(b, e)| {
                        let (gut, schlecht) = (e.versuche.iter().filter(|v| v.gut).count(), e.versuche.iter().filter(|v| !v.gut).count());
                        json!({ "von": b.name, "register": e.register, "titel": e.name, "angaben": e.felder.iter().map(|f| (f.id.clone(), Value::String(f.wert.clone()))).collect::<serde_json::Map<_, _>>(), "versuche": { "gelungen": gut, "misslungen": schlecht } })
                    })
                    .collect();
                json!({
                    "kennung": w.id, "art": w.art, "name": w.name, "unterzeile": w.text, "stand": w.stand, "gehoert_zu": charakter(&w.bogen), "sichtbar": sichtbar(&w.sicht), "faecher": w.anzahl,
                    "spalten": w.spalten.iter().map(|s| s.id.clone()).collect::<Vec<_>>(),
                    "register": w.register.iter().map(|r| json!({ "name": r.id, "felder": r.felder.iter().map(|f| f.id.clone()).collect::<Vec<_>>() })).collect::<Vec<_>>(),
                    "eintraege": w.zeilen.iter().map(|z| json!({ "kennung": z.id, "fach": z.platz, "gruppe": z.gruppe, "name": z.name, "text": z.text, "zusatz": z.spaeter, "stand": z.status, "nur_spielleitung": z.verdeckt, "angaben": z.felder.iter().map(|f| (f.id.clone(), Value::String(f.wert.clone()))).collect::<serde_json::Map<_, _>>() })).collect::<Vec<_>>(),
                    "eintraege_der_spieler": eintraege,
                })
            })
            .collect();
        aus.insert("werkzeuge.yaml".into(), formular("GEHEIM. Werkzeuge der Kampagne mit allem, auch dem Verborgenen. Nur zum Lesen", &json!({ "werkzeuge": werkzeuge })));
    }
    let eigene = r.mit_schicht(&k.regeln);
    let mut bogennamen = BTreeSet::new();
    for b in &sitzt {
        let e = crate::rechner::rechne(&eigene, b);
        let werte: serde_json::Map<String, Value> = e.uebersicht().into_iter().filter(|(id, ..)| !id.starts_with("wahl:") && !id.starts_with("budget:")).map(|(_, name, wert)| (name, Value::String(wert))).collect();
        let gewaehlt: Vec<Value> = b.wahl.iter().filter(|w| !w.entfallen).map(|w| json!({ "art": w.art, "name": r.eintrag(&w.vorlage).map_or(w.name.clone(), |x| x.name.clone()) })).collect();
        let wert = json!({ "name": b.name, "level": e.level, "gewaehlt": gewaehlt, "werte": werte, "merkmale": e.merkmale.iter().map(|m| if m.quellen.len() > 1 { format!("{} ({}×)", m.name, m.quellen.len()) } else { m.name.clone() }).collect::<Vec<_>>() });
        aus.insert(format!("charaktere/{}.yaml", dateiname(&b.name, "Ohne Namen", &mut bogennamen)), formular("GEHEIM. Alle Werte dieses Charakters, wie die App sie rechnet. Nur zum Lesen", &wert));
    }
    let mut blognamen = BTreeSet::new();
    for b in blogs(k, boegen, "") {
        let mut t = format!("# Blog von {}\n\n{NUR_ZUM_LESEN}\n", b.name);
        for x in b.beitraege.iter().rev() {
            t.push_str(&format!("\n## {}\n\n{}\n", if x.titel.is_empty() { "Ohne Titel" } else { &x.titel }, x.text));
        }
        aus.insert(format!("texte_spieler/Blogs/{}.md", dateiname(&b.name, "Ohne Namen", &mut blognamen)), t);
    }
    aus
}

#[cfg(test)]
#[path = "kampagnentexte_tests.rs"]
mod tests;
