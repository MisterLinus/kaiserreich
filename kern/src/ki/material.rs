//! Was aus einem Artikel hinausgeht.
//!
//! Bei [`Blick::NurOffenes`] kommen Text und Angaben aus der Sicht eines
//! Zuschauers. Woran eine spätere Annahme den Absatz wiedererkennt, stammt
//! immer aus der Datei: Die offene Fassung ist umgeschrieben und passt nie.

use std::collections::{BTreeMap, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::akte::Blick;
use super::entscheidungen::Entscheidung;
use super::kosten::Kostenbuch;
use super::plan::Welt;
use super::schutz::{ist_offen, sicht_von};
use super::{Auftrag, Bild, Material, Materialabsatz, Materialart};
use crate::artikel::{Artikel, entlinke};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::sicht::{Betrachter, Sicht};
use crate::wiki::absatz::{abdruck, fassung};
use crate::wiki::listen::ist_liste;

/// Ein mitgeschickter Artikel, dazu, was die App zum Prüfen der Antwort braucht.
#[derive(Debug, Clone, PartialEq)]
pub struct Gesendet {
    pub kennung: Kennung,
    pub titel: String,
    pub fassung: String,
    /// Etwas von dem, was hinausgeht, sieht ein Zuschauer nicht. Bei
    /// [`Blick::NurOffenes`] immer `false`.
    pub geheim: bool,
    pub angaben: Vec<String>,
    pub absaetze: Vec<Gesendeter>,
}

/// Ein mitgeschickter Absatz.
#[derive(Debug, Clone, PartialEq)]
pub struct Gesendeter {
    /// Ab 1. Bei [`Blick::NurOffenes`] ohne Lücke für Geheimes gezählt.
    pub nr: u32,
    pub id: Option<AbsatzId>,
    /// Jemand außer der Spielleitung sieht ihn, siehe [`ist_offen`].
    pub offen: bool,
    /// Nicht alle sehen ihn. Eine Freigabe für einzelne Spieler ist zugleich
    /// offen und geheim.
    pub geheim: bool,
    /// Was hinausgeht, aus der Sicht des Blicks.
    pub text: String,
    /// Wie in der Datei, immer aus `welt.voll`, ebenso `abdruck`.
    pub alt: String,
    pub abdruck: String,
}

/// Lebende Listen gehen nicht mit, sie entstehen erst beim Anzeigen.
pub(super) fn geht_mit(text: &str) -> bool {
    !ist_liste(text) && !text.trim().is_empty()
}

/// Ein Artikel, oder `None`, wenn es ihn in dieser Sicht nicht gibt.
pub(super) fn lies(wiki: &crate::wiki::Wiki, kennung: &Kennung) -> Ergebnis<Option<Artikel>> {
    match wiki.verzeichnis.lies(kennung) {
        Ok(a) => Ok(Some(a)),
        Err(Fehler::ArtikelFehlt(_)) => Ok(None),
        Err(f) => Err(f),
    }
}

/// `None`, wenn es den Artikel im gewählten Blick nicht gibt. Steht dort nur
/// die Zielstelle `ziel` nicht, etwa weil sie nur einzelnen Spielern
/// freigegeben ist, kommt sie als einzelner Absatz dazu.
pub fn sammle(welt: &Welt, kennung: &Kennung, blick: Blick, ziel: Option<&AbsatzId>) -> Ergebnis<Option<Gesendet>> {
    let Some(ganz) = lies(welt.voll, kennung)? else { return Ok(None) };
    let kennung = &ganz.kopf.id;
    // Zählt die Datei jetzt als geheim, gilt eine ältere offene Sicht nicht mehr.
    let offen = if ganz.kopf.sicht == Sicht::Alle { lies(welt.offen, kennung)? } else { None };
    let angaben = |wiki: &crate::wiki::Wiki| wiki.ki_angaben(kennung.als_str(), welt.einst);
    let offene_angaben = offen.as_ref().map(|_| angaben(welt.offen)).transpose()?;
    let absatz = |nr: u32, a: &crate::artikel::Absatz, text: String| {
        let sicht = sicht_von(&ganz, a.id.as_ref());
        Gesendeter {
            nr,
            id: a.id.clone(),
            offen: a.id.as_ref().map_or_else(|| super::schutz::sieht_jemand(&ganz.kopf.sicht), |id| ist_offen(&ganz, id)),
            geheim: ganz.kopf.sicht != Sicht::Alle || sicht != Sicht::Alle,
            text,
            alt: a.text.clone(),
            abdruck: abdruck(&ganz, a),
        }
    };
    let mut aus = Gesendet { kennung: kennung.clone(), titel: ganz.kopf.titel.clone(), fassung: fassung(&ganz)?, geheim: false, angaben: Vec::new(), absaetze: Vec::new() };
    if blick == Blick::Alles {
        aus.angaben = angaben(welt.voll)?;
        aus.geheim = offene_angaben.as_ref() != Some(&aus.angaben) || offen.as_ref().is_none_or(|o| text_weicht_ab(welt, &ganz, o));
        aus.absaetze = ganz.absaetze.iter().zip(1..).filter(|(a, _)| geht_mit(&a.text)).map(|(a, nr)| absatz(nr, a, a.text.clone())).collect();
        return Ok(Some(aus));
    }

    if offen.is_none() && ziel.is_none() {
        return Ok(None);
    }
    aus.angaben = offene_angaben.unwrap_or_default();
    let offene = offen.map(|o| o.absaetze).unwrap_or_default();
    let mut ohne_kennung = offene.iter().filter(|a| a.id.is_none());
    let mut nr = 0;
    for a in &ganz.absaetze {
        let sichtbar = match &a.id {
            Some(id) => offene.iter().find(|o| o.id.as_ref() == Some(id)).filter(|_| Betrachter::Zuschauer.darf_sehen(&sicht_von(&ganz, Some(id)))),
            None => ohne_kennung.next(),
        };
        let text = match sichtbar {
            Some(o) => o.text.clone(),
            None if a.id.is_some() && a.id.as_ref() == ziel => entlinke(&a.text, &|k| Some(welt.offen.verzeichnis.finde_str(k).is_some())),
            None => continue,
        };
        nr += 1;
        if geht_mit(&text) {
            aus.absaetze.push(absatz(nr, a, text));
        }
    }
    Ok(Some(aus))
}

/// Ob ein Zuschauer einen anderen Text sieht. Verweise ins Leere zählen
/// nicht: Die fehlen ihm auch, verraten aber nichts.
fn text_weicht_ab(welt: &Welt, ganz: &Artikel, offen: &Artikel) -> bool {
    let voll: Vec<(Option<&AbsatzId>, String)> =
        ganz.absaetze.iter().filter(|a| geht_mit(&a.text)).map(|a| (a.id.as_ref(), entlinke(&a.text, &|k| welt.voll.verzeichnis.finde_str(k).map(|_| true)))).collect();
    let sicht: Vec<(Option<&AbsatzId>, &str)> = offen.absaetze.iter().filter(|a| geht_mit(&a.text)).map(|a| (a.id.as_ref(), a.text.as_str())).collect();
    voll.len() != sicht.len() || voll.iter().zip(&sicht).any(|(v, s)| v.0 != s.0 || v.1 != s.1)
}

/// So steht der Artikel im Auftrag. Bei [`Blick::NurOffenes`] sagt nichts,
/// dass etwas fehlt oder nur einzelnen freigegeben ist.
pub fn material(g: &Gesendet, blick: Blick, geprueft: bool) -> Material {
    // Ohne Angaben ging nur die Zielstelle eines Artikels mit, den nicht alle
    // sehen. Dann bleibt auch sein Titel hier.
    let nur_ziel = blick == Blick::NurOffenes && g.angaben.is_empty();
    Material {
        art: Materialart::Artikel,
        kennung: g.kennung.als_str().to_string(),
        titel: if nur_ziel { String::new() } else { g.titel.clone() },
        geprueft,
        angaben: g.angaben.clone(),
        absaetze: g.absaetze.iter().map(|a| Materialabsatz { nr: a.nr, geheim: (blick == Blick::Alles).then_some(a.geheim), text: a.text.clone() }).collect(),
    }
}

/// Eine Entscheidung aus dem Archiv: Absatz 1 sagt, was gilt, Absatz 2, warum.
pub(super) fn material_entscheidung(e: &Entscheidung, blick: Blick) -> Material {
    let geheim = (blick == Blick::Alles).then_some(e.sicht != Sicht::Alle);
    let texte = [(1, &e.entscheidung), (2, &e.begruendung)];
    Material {
        art: Materialart::Entscheidung,
        kennung: e.id.als_str().to_string(),
        titel: e.thema.clone(),
        geprueft: false,
        angaben: e.weltjahr.map(|j| format!("Weltjahr: {j}")).into_iter().collect(),
        absaetze: texte.into_iter().filter(|(_, t)| !t.trim().is_empty()).map(|(nr, t)| Materialabsatz { nr, geheim, text: t.clone() }).collect(),
    }
}

/// Für jede Anfrage, was außer dem Text immer dazukommt.
const FEST: u64 = 500;
/// Zu einer verlangten Form legt Claude eine Anweisung, wie sie zu lesen ist.
/// Wie lang sie ist, sagt Anthropic nicht. Das Schema zählt extra.
const FORMRESERVE: u64 = 800;
/// Der Werkzeugblock, in dem das Material steht: laut Anthropic 285 Token
/// Anweisung, dazu unser Werkzeug, sein Aufruf und „Hier ist das Material.“
const WERKZEUGRESERVE: u64 = 700;
/// Der Rahmen um jeden Artikel und jedes Bild, samt „Bild 1“.
const JE_STUECK: u64 = 20;

/// Schätzt die Länge der ganzen Anfrage in Token, ohne sie zu senden. Eher
/// zu hoch: Zählt Claude mehr, wird die Antwort kürzer, oder der Auftrag geht
/// gar nicht hinaus. Hat Claude genau diesen Auftrag schon länger gezählt,
/// gilt seine Zahl, sonst die Schätzung mal [`Verhaeltnis`].
pub fn schaetze(auftrag: &Auftrag, verhaeltnis: Verhaeltnis) -> u64 {
    gemerkte_zaehlung(auftrag).unwrap_or_else(|| verhaeltnis.mal(geschaetzt(auftrag)))
}

/// Die Schätzung selbst, ohne Gemerktes und ohne [`Verhaeltnis`].
pub(super) fn geschaetzt(auftrag: &Auftrag) -> u64 {
    let material: usize = auftrag.material.iter().map(|m| serde_json::to_string(m).map_or(0, |s| s.len())).sum();
    // Deutscher Text braucht höchstens etwa ein Token je zwei Byte, dazu ein Viertel Reserve.
    let text = ((auftrag.anweisung.len() + auftrag.text.len() + material) as u64 * 5).div_ceil(8);
    // Ein Schema besteht fast nur aus Satzzeichen und kurzen Wörtern.
    let form = auftrag.form.as_ref().map_or(0, |f| FORMRESERVE + (f.name.len() + f.schema.to_string().len()) as u64);
    let stuecke = (auftrag.material.len() + auftrag.bilder.len()) as u64;
    let werkzeug = if stuecke > 0 { WERKZEUGRESERVE + stuecke * JE_STUECK } else { 0 };
    FEST + text + form + werkzeug + bildtoken(&auftrag.bilder)
}

/// So viele Zählungen merkt sich die App.
const GEMERKT: usize = 64;
/// Was Claude länger zählte als geschätzt, je Auftrag. Nur im Speicher und
/// ohne Text, das neueste hinten.
static ZAEHLUNGEN: Mutex<VecDeque<(u64, u64)>> = Mutex::new(VecDeque::new());

/// Derselbe Auftrag, egal wie lang die Antwort werden darf.
fn kennzahl(a: &Auftrag) -> u64 {
    let mut h = DefaultHasher::new();
    (&a.modell, &a.anweisung, &a.text, serde_json::to_string(&a.material).unwrap_or_default()).hash(&mut h);
    a.form.as_ref().map(|f| (f.name, f.schema.to_string())).hash(&mut h);
    for b in &a.bilder {
        (b.art, b.breite, b.hoehe, &b.daten).hash(&mut h);
    }
    h.finish()
}

/// Lag die Schätzung zu niedrig, rechnet die nächste Vorschau mit der
/// Zählung, und jeder andere Auftrag an dieses Modell mit dem Verhältnis.
pub(super) fn merke_zaehlung(buch: &Kostenbuch, auftrag: &Auftrag, gezaehlt: u64) {
    let geschaetzt = geschaetzt(auftrag);
    if gezaehlt <= geschaetzt {
        return;
    }
    merke_verhaeltnis(buch.ordner(), &auftrag.modell, Verhaeltnis::aus(gezaehlt, geschaetzt));
    let kennzahl = kennzahl(auftrag);
    let mut alle = ZAEHLUNGEN.lock().unwrap_or_else(|e| e.into_inner());
    alle.retain(|(k, _)| *k != kennzahl);
    alle.push_back((kennzahl, gezaehlt));
    if alle.len() > GEMERKT {
        alle.pop_front();
    }
}

fn gemerkte_zaehlung(auftrag: &Auftrag) -> Option<u64> {
    if ZAEHLUNGEN.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        return None;
    }
    let kennzahl = kennzahl(auftrag);
    ZAEHLUNGEN.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == kennzahl).map(|(_, n)| *n)
}

/// Wievielmal so viel Claude zählt, wie die App schätzt, in Tausendsteln.
/// Nie unter 1 und nie über [`Verhaeltnis::HOECHSTENS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Verhaeltnis(u64);

impl Verhaeltnis {
    /// Die Schätzung gilt, wie sie ist.
    pub const EINS: Self = Self(1000);
    /// Mehr als ein Token je Byte Text gibt es kaum. Ein einzelner Ausreißer
    /// soll nicht jeden späteren Auftrag unnötig klein machen.
    pub const HOECHSTENS: Self = Self(2000);

    fn begrenzt(tausendstel: u64) -> Self {
        Self(tausendstel).clamp(Self::EINS, Self::HOECHSTENS)
    }

    /// Aufgerundet, damit [`Verhaeltnis::mal`] nie unter dem Gezählten liegt.
    fn aus(gezaehlt: u64, geschaetzt: u64) -> Self {
        Self::begrenzt(gezaehlt.saturating_mul(1000).div_ceil(geschaetzt.max(1)))
    }

    fn mal(self, geschaetzt: u64) -> u64 {
        geschaetzt.saturating_mul(self.0).div_ceil(1000)
    }
}

/// Liegt neben dem Kostenbuch und übersteht damit einen Neustart. Darin steht
/// nur eine Zahl je Modell, nichts aus der Welt.
const VERHAELTNISSE: &str = "schaetzung.json";

#[derive(Debug, Serialize, Deserialize)]
struct Verhaeltnisse {
    format: u32,
    /// Je Modell das größte Verhältnis bisher, in Tausendsteln.
    modelle: BTreeMap<String, u64>,
}

/// Leer, wenn die Datei fehlt oder nicht zu gebrauchen ist: Dann gilt überall 1.
fn lies_verhaeltnisse(ordner: &Path) -> BTreeMap<String, u64> {
    let inhalt = std::fs::read(ordner.join(VERHAELTNISSE)).unwrap_or_default();
    serde_json::from_slice::<Verhaeltnisse>(&inhalt).ok().filter(|v| v.format == 1).map(|v| v.modelle).unwrap_or_default()
}

/// Womit die nächste Schätzung für dieses Modell zu rechnen hat.
pub fn verhaeltnis(buch: &Kostenbuch, modell: &str) -> Verhaeltnis {
    lies_verhaeltnisse(buch.ordner()).get(modell).map_or(Verhaeltnis::EINS, |v| Verhaeltnis::begrenzt(*v))
}

/// Behält das größte. Lässt sich die Datei nicht schreiben, hält das keinen
/// Auftrag auf: Der Preis bleibt auch ohne sie bindend.
fn merke_verhaeltnis(ordner: &Path, modell: &str, neu: Verhaeltnis) {
    static ZUGRIFF: Mutex<()> = Mutex::new(());
    let _allein = ZUGRIFF.lock().unwrap_or_else(|e| e.into_inner());
    let mut modelle = lies_verhaeltnisse(ordner);
    if modelle.get(modell).is_some_and(|v| *v >= neu.0) {
        return;
    }
    modelle.insert(modell.to_owned(), neu.0);
    if let Ok(inhalt) = serde_json::to_vec_pretty(&Verhaeltnisse { format: 1, modelle }) {
        let _ = crate::ablage::schreibe_atomar(&ordner.join(VERHAELTNISSE), &inhalt);
    }
}

/// So viele Token zählt Claude für Bilder dieser Größe.
pub(super) fn bildtoken(bilder: &[Bild]) -> u64 {
    bilder.iter().map(|b| (u64::from(b.breite).div_ceil(28) * u64::from(b.hoehe).div_ceil(28)).min(4784)).sum()
}

#[cfg(test)]
mod tests {
    use super::super::plan::tests::{id, k, mit_welt};
    use super::super::Gruendlichkeit;
    use super::*;
    use crate::wiki::tests::artikel;

    const KOPF: &str = "felder:\n  volk:\n  - eisvolk01\n  mitgliedschaft:\n  - wert: bund00001\n    rolle: Spitzel\nherkunft:\n  notiz: nurintern\nabsaetze:\n  ab0002:\n    sicht: spielleiter\n  ab0004:\n    sicht:\n      spieler: [konto0001]\n";
    const TEXT: &str = "<!--^ab0001-->\nVera kennt [die Leute](artikel:bund00001) und [Kurt](artikel:kurt00001).\n\n<!--^ab0002-->\nSie plant den Umsturz.\n\n<!--^ab0003-->\n```liste\nkategorie = \"welt\"\n```\n\n<!--^ab0004-->\nNur Anna kennt [den Dolch](artikel:bund00001).\n\n<!--^ab0005-->\nSchluss.\n\nOhne Kennung.";

    fn dateien() -> [(&'static str, String); 3] {
        [
            ("Vera.md", artikel("vera00001", "Vera", "lebewesen", "Held", KOPF, TEXT)),
            ("Bund.md", artikel("bund00001", "Schattenbund", "welt", "Orte", "", "<!--^bu0001-->\nEin Bund.").replace("sicht: alle", "sicht: spielleiter")),
            ("Frei.md", artikel("frei00001", "Freibund", "welt", "Orte", "", "<!--^fr0001-->\nNur für Anna, mit [Kurt](artikel:kurt00001).\n\n<!--^fr0002-->\nRest.").replace("sicht: alle", "sicht:\n  spieler: [konto0001]")),
        ]
    }

    #[test]
    fn alles_zeigt_geheimes_mit_vermerk() {
        mit_welt(&dateien(), |w| {
            let g = sammle(w, &k("vera00001"), Blick::Alles, None).unwrap().unwrap();
            assert!(g.geheim);
            assert_eq!(g.absaetze.iter().map(|a| (a.nr, a.offen, a.geheim)).collect::<Vec<_>>(), [(1, true, false), (2, false, true), (4, true, true), (5, true, false), (6, true, false)], "Nr. 3 ist eine Liste");
            assert_eq!(g.absaetze[4].id, None);
            assert!(g.absaetze.iter().all(|a| a.text == a.alt));
            assert!(g.angaben.iter().any(|z| z.contains("Schattenbund (Spitzel)")), "{:?}", g.angaben);
            let m = serde_json::to_string(&material(&g, Blick::Alles, true)).unwrap();
            assert!(m.contains(r#""geprueft":true"#) && m.contains(r#"{"nr":2,"geheim":true,"text":"Sie plant"#) && !m.contains("nurintern") && !m.contains("Altstand"), "{m}");
        });
    }

    #[test]
    fn nur_offenes_verraet_auch_nicht_dass_etwas_fehlt() {
        mit_welt(&dateien(), |w| {
            let g = sammle(w, &k("vera00001"), Blick::NurOffenes, None).unwrap().unwrap();
            assert!(!g.geheim);
            // Die geheimen Absätze hinterlassen keine Lücke, nur die offene Liste.
            assert_eq!(g.absaetze.iter().map(|a| (a.nr, a.text.as_str())).collect::<Vec<_>>(), [(1, "Vera kennt die Leute und [Kurt](artikel:kurt00001)."), (3, "Schluss."), (4, "Ohne Kennung.")]);
            let m = serde_json::to_string(&material(&g, Blick::NurOffenes, true)).unwrap();
            for wort in ["geheim", "Umsturz", "Dolch", "Schattenbund", "Spitzel", "bund00001", "konto0001", "Altstand", "nurintern"] {
                assert!(!m.contains(wort), "„{wort}“ steht in {m}");
            }
            // Zum Annehmen zählt die Datei, nicht die umgeschriebene Fassung.
            let ganz = w.voll.verzeichnis.lies(&k("vera00001")).unwrap();
            assert_eq!(g.fassung, fassung(&ganz).unwrap());
            assert_eq!((&g.absaetze[0].alt, &g.absaetze[0].abdruck), (&ganz.absaetze[0].text, &abdruck(&ganz, &ganz.absaetze[0])));
            assert_eq!(sammle(w, &k("bund00001"), Blick::NurOffenes, None).unwrap(), None);
            assert_eq!(sammle(w, &k("fehlt0001"), Blick::Alles, None).unwrap(), None);
        });
    }

    #[test]
    fn zielstelle_mit_freigabe_kommt_als_einzelner_absatz_dazu() {
        mit_welt(&dateien(), |w| {
            let g = sammle(w, &k("vera00001"), Blick::NurOffenes, Some(&id("ab0004"))).unwrap().unwrap();
            assert_eq!(g.absaetze.iter().map(|a| (a.nr, a.text.as_str())).collect::<Vec<_>>()[1], (3, "Nur Anna kennt den Dolch."));
            assert!(!g.absaetze.iter().any(|a| a.text.contains("Umsturz")));
            // Der ganze Artikel ist nur einzelnen freigegeben: Sonst geht nichts von ihm mit.
            let g = sammle(w, &k("frei00001"), Blick::NurOffenes, Some(&id("fr0001"))).unwrap().unwrap();
            assert_eq!((g.absaetze.len(), g.angaben.len()), (1, 0));
            let m = serde_json::to_string(&material(&g, Blick::NurOffenes, true)).unwrap();
            assert!(!m.contains("Freibund") && !m.contains("geheim") && m.contains("[Kurt](artikel:kurt00001)"), "{m}");
        });
    }

    #[test]
    fn verweis_ins_leere_macht_nicht_geheim() {
        let mut dateien = dateien().to_vec();
        dateien.push(("Leer.md", artikel("leer00001", "Leer", "welt", "Orte", "", "[Weg](artikel:gibtsnicht) und [Kurt](artikel:kurt00001).")));
        dateien.push(("Verrat.md", artikel("verrat001", "Verrat", "welt", "Orte", "", "[Dort](artikel:bund00001).")));
        mit_welt(&dateien, |w| {
            let geheim = |kennung: &str| sammle(w, &k(kennung), Blick::Alles, None).unwrap().unwrap().geheim;
            assert!(!geheim("leer00001"));
            assert!(geheim("verrat001"), "schon der Verweis verrät etwas");
            assert!(geheim("bund00001") && geheim("frei00001"));
        });
    }

    #[test]
    fn schaetzung_zaehlt_alles() {
        let mut a = Auftrag { modell: "claude-sonnet-5-6".into(), anweisung: "a".repeat(100), text: "b".repeat(100), material: Vec::new(), bilder: Vec::new(), form: None, gruendlichkeit: Gruendlichkeit::Mittel, merken: false, laengste_antwort: 1 };
        assert_eq!(geschaetzt(&a), 500 + 125);
        a.bilder = vec![Bild { name: "x".into(), art: "image/png", daten: Vec::new(), breite: 57, hoehe: 28 }, Bild { name: "y".into(), art: "image/png", daten: Vec::new(), breite: 9000, hoehe: 9000 }];
        assert_eq!(geschaetzt(&a), 625 + 700 + 2 * 20 + 3 + 4784, "zwei Bilder im Werkzeugblock");
        let ohne = geschaetzt(&a);
        a.form = Some(super::super::formen::form(super::super::akte::Art::Widerspruch));
        let schema = a.form.as_ref().unwrap().schema.to_string().len() as u64;
        assert!(schema > 500 && geschaetzt(&a) >= ohne + 800 + schema);
        let ohne = geschaetzt(&a);
        a.material = vec![Material { art: Materialart::Artikel, kennung: "x".into(), titel: "x".into(), geprueft: false, angaben: vec!["ä".repeat(1000)], absaetze: Vec::new() }];
        assert!(geschaetzt(&a) > ohne + 1000);
    }

    #[test]
    fn gemerkt_wird_nur_was_laenger_war_als_geschaetzt() {
        let tmp = tempfile::tempdir().unwrap();
        let buch = Kostenbuch::neu(tmp.path());
        let schaetze = |a: &Auftrag| schaetze(a, Verhaeltnis::EINS);
        let merke_zaehlung = |a: &Auftrag, n| merke_zaehlung(&buch, a, n);
        let a = Auftrag { text: "Nur in diesem Test.".into(), ..super::super::testfrage("claude-sonnet-5-6").unwrap() };
        let anfangs = schaetze(&a);
        merke_zaehlung(&a, anfangs);
        assert_eq!(gemerkte_zaehlung(&a), None);
        merke_zaehlung(&a, anfangs + 70);
        assert_eq!(schaetze(&a), anfangs + 70);
        assert_eq!(schaetze(&Auftrag { laengste_antwort: 5, ..a.clone() }), anfangs + 70, "die Länge der Antwort zählt nicht mit");
        assert_eq!(schaetze(&Auftrag { modell: "claude-opus-5-6".into(), ..a.clone() }), anfangs, "ein anderes Modell zählt anders");
        // Die neueste gilt.
        merke_zaehlung(&a, anfangs + 30);
        assert_eq!(schaetze(&a), anfangs + 30);
    }

    /// Was die App an einem Auftrag lernt, gilt für alle an dieses Modell und
    /// übersteht einen Neustart.
    #[test]
    fn das_groesste_verhaeltnis_je_modell_bleibt() {
        let tmp = tempfile::tempdir().unwrap();
        let buch = || Kostenbuch::neu(tmp.path());
        let auftrag = |modell: &str, text: &str| Auftrag { text: format!("Verhältnis: {text}"), ..super::super::testfrage(modell).unwrap() };
        let (sonnet, opus) = ("claude-sonnet-5-6", "claude-opus-5-6");
        let datei = tmp.path().join(VERHAELTNISSE);
        let a = auftrag(sonnet, "das geheime Wort");
        let g = geschaetzt(&a);

        merke_zaehlung(&buch(), &a, g);
        assert_eq!((verhaeltnis(&buch(), sonnet), datei.exists()), (Verhaeltnis::EINS, false), "ohne Anlass keine Datei");
        merke_zaehlung(&buch(), &a, g + g / 3);
        let gelernt = verhaeltnis(&buch(), sonnet);
        assert!(gelernt.mal(g) >= g + g / 3 && gelernt.mal(g) <= g + g / 3 + g / 1000 + 1, "{gelernt:?}");
        assert_eq!(verhaeltnis(&buch(), opus), Verhaeltnis::EINS, "jedes Modell zählt anders");
        // Ein anderer, viel größerer Auftrag profitiert, das Kleinere verdrängt nichts.
        let gross = auftrag(sonnet, &"Stein ".repeat(5000));
        assert!(schaetze(&gross, gelernt) >= geschaetzt(&gross) + geschaetzt(&gross) / 3);
        merke_zaehlung(&buch(), &gross, geschaetzt(&gross) + 1);
        assert_eq!(verhaeltnis(&buch(), sonnet), gelernt);
        assert_eq!(schaetze(&gross, gelernt), geschaetzt(&gross) + 1, "die eigene Zählung ist genauer");
        // Ein Ausreißer ist gedeckelt.
        merke_zaehlung(&buch(), &auftrag(opus, "x"), u64::MAX);
        assert_eq!((verhaeltnis(&buch(), opus), verhaeltnis(&buch(), sonnet)), (Verhaeltnis::HOECHSTENS, gelernt));
        // Nichts aus dem Auftrag steht darin.
        let inhalt = std::fs::read_to_string(&datei).unwrap();
        assert!(!inhalt.contains("Wort") && !inhalt.contains("Stein"), "{inhalt}");
        let frei: serde_json::Value = serde_json::from_str(&inhalt).unwrap();
        assert_eq!(frei, serde_json::json!({ "format": 1, "modelle": { sonnet: gelernt.0, opus: 2000 } }));
    }

    #[test]
    fn unbrauchbare_verhaeltnisse_gelten_als_eins() {
        let tmp = tempfile::tempdir().unwrap();
        let (buch, modell) = (Kostenbuch::neu(tmp.path()), "claude-sonnet-5-6");
        let a = Auftrag { text: "Unbrauchbares Verhältnis.".into(), ..super::super::testfrage(modell).unwrap() };
        let datei = tmp.path().join(VERHAELTNISSE);
        for (inhalt, soll) in [
            ("", 1000),
            ("{ kaputt", 1000),
            ("[]", 1000),
            (r#"{"format":2,"modelle":{"claude-sonnet-5-6":1500}}"#, 1000),
            (r#"{"format":1,"modelle":{"claude-sonnet-5-6":-5}}"#, 1000),
            (r#"{"format":1,"modelle":{"claude-sonnet-5-6":3}}"#, 1000),
            (r#"{"format":1,"modelle":{"claude-sonnet-5-6":1500}}"#, 1500),
            (r#"{"format":1,"modelle":{"claude-sonnet-5-6":99999999}}"#, 2000),
        ] {
            std::fs::write(&datei, inhalt).unwrap();
            assert_eq!(verhaeltnis(&buch, modell), Verhaeltnis(soll), "{inhalt}");
        }
        // Danach lernt die App trotzdem weiter.
        std::fs::write(&datei, "{ kaputt").unwrap();
        merke_zaehlung(&buch, &a, geschaetzt(&a) * 2);
        assert_eq!(verhaeltnis(&buch, modell), Verhaeltnis::HOECHSTENS);
        // Lässt sie sich nicht schreiben, stört das niemanden.
        std::fs::remove_file(&datei).unwrap();
        crate::ablage::scheitere_nach(Some(0));
        merke_zaehlung(&buch, &a, geschaetzt(&a) * 2);
        crate::ablage::scheitere_nach(None);
        assert_eq!(verhaeltnis(&buch, modell), Verhaeltnis::EINS);
    }

    /// Zwei Aufträge zugleich: Keiner überschreibt, was der andere gelernt hat.
    #[test]
    fn zugleich_gelerntes_geht_nicht_verloren() {
        let tmp = tempfile::tempdir().unwrap();
        let buch = Kostenbuch::neu(tmp.path());
        std::thread::scope(|s| {
            for i in 0..12u64 {
                let buch = &buch;
                s.spawn(move || {
                    let modell = super::super::preise::MODELLE[i as usize % 3].0;
                    let a = Auftrag { text: format!("Zugleich {i}"), ..super::super::testfrage(modell).unwrap() };
                    merke_zaehlung(buch, &a, geschaetzt(&a) * (110 + i) / 100);
                });
            }
        });
        for (i, (modell, _)) in super::super::preise::MODELLE.iter().enumerate() {
            let soll = 1000 + 10 * (10 + 9 + i as u64);
            let ist = verhaeltnis(&buch, modell).0;
            assert!((soll - 5..=soll).contains(&ist), "{modell}: {ist} statt {soll}");
        }
    }
}
