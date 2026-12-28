//! Unterschriften in einer Kampagne (0.6.14): Räte, Verträge, Abstimmungen.
//!
//! Ein [`Blatt`] trägt einen Wortlaut und zu jeder Fraktion, die mitstimmt,
//! eine [`Stimme`]. Die App zeigt nur den Stand. Ob etwas gelingt und was
//! daraus folgt, entscheidet allein die Spielleitung.
//!
//! **Verdeckt.** Ein Spieler gibt seine Entscheidung am eigenen Bogen ab
//! ([`crate::bogen::Abgabe`]). Der reist nur zur Spielleitung, und erst ihre
//! App trägt sie in der Kampagne ein ([`uebernimm`]). Zu den anderen Spielern
//! geht bis zum Aufdecken gar nichts: kein Name, keine Zahl, kein Zeitpunkt.
//! Die Vormerkungen der Spielleitung gehen nie hinaus.
//!
//! **Welche Entscheidung gilt.** Die letzte, die bei der Spielleitung ankam,
//! ob vom Spieler oder von ihr selbst. Jede Stimme merkt sich, welche Abgabe
//! sie von welchem Bogen schon kennt (`gezaehlt`): Eine alte überschreibt nie
//! wieder, was die Spielleitung danach eintrug, und keine Uhr wird verglichen,
//! außer mit der desselben Spielers. Eine Abgabe gilt nur für die Fraktion, für
//! die sie abgegeben wurde: Ein neuer Platz erbt sie nicht.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bogen::{Antrag, Bogen, Weitere, leer, teil};
use crate::kampagne::{Kampagne, Platz};

pub const UNTERSCHRIEBEN: &str = "unterschrieben";
pub const ABGELEHNT: &str = "abgelehnt";
pub const BEDINGUNG: &str = "bedingung";
pub const GESTRICHEN: &str = "gestrichen";
pub const AUSGELEGT: &str = "ausgelegt";
pub const AUFGEDECKT: &str = "aufgedeckt";
/// Länger darf ein Wortlaut von einem Spieler nicht sein.
pub const LAENGSTER_TEXT: usize = 6_000;
pub const LAENGSTER_NAME: usize = 200;
/// So viele eigene Vorlagen hebt ein Bogen höchstens auf.
pub const HOECHSTENS_ANTRAEGE: usize = 40;

teil!(
    /// Welche Abgabe dieses Bogens schon angekommen ist. Die `id` ist seine Kennung.
    Gezaehlt {
        id: String,
        am: i64,
    }
);

teil!(
    /// Wie eine Fraktion zu einem Blatt steht. Die `id` ist ihre Kennung.
    Stimme {
        id: String,
        /// Nur für die Spielleitung: womit sie rechnet. `sofort`,
        /// `zu_gewinnen`, `kaum` oder eigener Text.
        vormerkung: String,
        /// Leer für offen, sonst `unterschrieben`, `abgelehnt`, `bedingung`
        /// oder `gestrichen`.
        stand: String,
        /// Bei `bedingung`: der Wortlaut, zu dem sie unterschriebe.
        text: String,
        /// Für welche Fassung des Wortlauts das gilt.
        fassung: u32,
        am: i64,
        /// Von welchem Bogen das kommt. Leer, wenn die Spielleitung es eintrug.
        bogen: String,
        gezaehlt: Vec<Gezaehlt>,
    }
);

teil!(
    /// Ein früherer Wortlaut.
    Fassung {
        id: String,
        nummer: u32,
        text: String,
        am: i64,
    }
);

teil!(
    Blatt {
        id: String,
        /// Bleibt über mehrere Lieferungen gleich.
        kennung: String,
        /// Frei, etwa „12“.
        nummer: String,
        /// Zu welchem Tag der Startseite es gehört, freiwillig.
        tag: String,
        name: String,
        text: String,
        /// Zählt mit jeder Änderung des Wortlauts, die Spieler schon kannten.
        fassung: u32,
        fassungen: Vec<Fassung>,
        /// Welche Fassung die Spieler zuletzt vor sich hatten. Ein Entwurf, den
        /// nie jemand sah, wird nicht zum früheren Wortlaut.
        gezeigt: u32,
        /// Bei einem Nachtrag: das Blatt, zu dem er gehört.
        zu: String,
        /// Leer: nur die Spielleitung. `ausgelegt`: Spieler entscheiden
        /// verdeckt. `aufgedeckt`: Alle sehen das Ergebnis.
        stand: String,
        /// Von einem Spieler eingebracht: die Kennung seiner Vorlage.
        antrag: String,
        /// Welche Fraktion es einbrachte. Das sehen alle.
        von: String,
        /// Nur für die Spielleitung.
        notiz: String,
        stimmen: Vec<Stimme>,
    }
);

teil!(
    /// Was aus der Vorlage eines Spielers wurde. Die `id` ist ihre Kennung.
    Antwort {
        id: String,
        /// `ausgelegt` oder `zurueck`.
        stand: String,
        text: String,
        /// Welcher Fassung der Vorlage sie galt. Eine spätere ist wieder offen.
        am: i64,
    }
);

/// Der Zeitstempel für eine neue Entscheidung: jetzt, aber nach der letzten
/// desselben Bogens, auch wenn die Uhr inzwischen zurückgestellt wurde.
pub fn naechstes(jetzt: i64, letzte: i64) -> i64 {
    jetzt.max(letzte.saturating_add(1))
}

fn kuerze(text: &str) -> String {
    text.trim().chars().take(LAENGSTER_TEXT).collect()
}

/// Ob ein Spieler von `bisher` zu `stand` wechseln darf. Verdeckt darf er alles
/// ändern und zurücknehmen. Offen verschwindet eine Unterschrift nur noch
/// sichtbar, als gestrichen.
pub fn erlaubt(stand: &str, text: &str, bisher: &str, aufgedeckt: bool) -> bool {
    match stand {
        UNTERSCHRIEBEN => true,
        BEDINGUNG => !text.trim().is_empty(),
        ABGELEHNT => !aufgedeckt || !matches!(bisher, UNTERSCHRIEBEN | GESTRICHEN),
        "" => !aufgedeckt,
        GESTRICHEN => aufgedeckt && bisher == UNTERSCHRIEBEN,
        _ => false,
    }
}

/// Trägt ein, was Spieler an ihren Bögen entschieden haben. Läuft nur bei der
/// Spielleitung. Ein zweiter Lauf ändert nichts.
pub fn uebernimm(k: &mut Kampagne, boegen: &BTreeMap<String, Bogen>, jetzt: i64) {
    let sitze: Vec<Platz> = k.plaetze.iter().filter(|p| !p.bogen.is_empty() && !p.fraktion.is_empty()).cloned().collect();
    for p in sitze {
        let Some(bogen) = boegen.get(&p.bogen) else { continue };
        if !k.fraktionen.iter().any(|f| f.id == p.fraktion && f.stimmt) {
            continue;
        }
        for a in bogen.abgaben.iter().filter(|a| a.kampagne == k.id.als_str() && a.fraktion == p.fraktion) {
            let Some(blatt) = k.blaetter.iter_mut().find(|b| b.id == a.id && !b.stand.is_empty()) else { continue };
            let (hoechste, aufgedeckt) = (blatt.fassung, blatt.stand == AUFGEDECKT);
            let i = blatt.stimmen.iter().position(|s| s.id == p.fraktion).unwrap_or_else(|| {
                blatt.stimmen.push(Stimme { id: p.fraktion.clone(), ..Default::default() });
                blatt.stimmen.len() - 1
            });
            let s = &mut blatt.stimmen[i];
            match s.gezaehlt.iter_mut().find(|g| g.id == p.bogen) {
                Some(g) if a.am <= g.am => continue,
                Some(g) => g.am = a.am,
                None => s.gezaehlt.push(Gezaehlt { id: p.bogen.clone(), am: a.am, ..Default::default() }),
            }
            // Auch was nicht mehr geht, ist damit angekommen: Beim Spieler steht
            // dann wieder, was gilt, und später greift es nicht doch noch.
            if !erlaubt(&a.stand, &a.text, &s.stand, aufgedeckt) {
                continue;
            }
            s.stand = a.stand.clone();
            s.text = if a.stand == BEDINGUNG { kuerze(&a.text) } else { String::new() };
            s.fassung = a.fassung.min(hoechste);
            (s.am, s.bogen) = (jetzt, p.bogen.clone());
        }
    }
}

// ---------- Was ein Spieler sieht ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stimmsicht {
    pub fraktion: String,
    pub name: String,
    pub stand: String,
    pub text: String,
    /// Galt einem früheren Wortlaut.
    pub alt: bool,
    /// Nur an der eigenen: welche Abgabe dieses Bogens schon eingetragen ist.
    #[serde(skip_serializing_if = "leer")]
    pub gezaehlt: i64,
    /// Nur an der eigenen, verdeckt: Es ist etwas eingetragen, aber nicht von
    /// diesem Bogen. Was es ist, erfährt er nicht.
    #[serde(skip_serializing_if = "leer")]
    pub fremd: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Blattsicht {
    pub id: String,
    pub nummer: String,
    pub tag: String,
    pub name: String,
    pub text: String,
    pub fassung: u32,
    /// Frühere Wortlaute, der älteste zuerst.
    #[serde(skip_serializing_if = "leer")]
    pub frueher: Vec<String>,
    pub zu: String,
    pub von: String,
    pub aufgedeckt: bool,
    pub mein: Option<Stimmsicht>,
    /// Leer, solange das Blatt verdeckt liegt.
    #[serde(skip_serializing_if = "leer")]
    pub stimmen: Vec<Stimmsicht>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Antwortsicht {
    pub id: String,
    pub stand: String,
    pub text: String,
}

/// Die Blätter für einen Spieler. `meine` ist die Fraktion seines Platzes,
/// `sichtbar` sagt, welche Fraktionen es für ihn gibt. Eine verborgene, die
/// mitstimmt, fehlt auch im Ergebnis.
pub fn sicht(k: &Kampagne, meine: &str, mein_bogen: &str, sichtbar: &dyn Fn(&str) -> bool) -> Vec<Blattsicht> {
    let stimmt = |id: &str| k.fraktionen.iter().any(|f| f.id == id && f.stimmt);
    let zeige = |b: &Blatt, s: &Stimme| Stimmsicht {
        fraktion: s.id.clone(),
        name: k.fraktionen.iter().find(|f| f.id == s.id).map(|f| f.name.clone()).unwrap_or_default(),
        stand: s.stand.clone(),
        text: if s.stand == BEDINGUNG { s.text.clone() } else { String::new() },
        alt: !s.stand.is_empty() && s.fassung < b.fassung,
        ..Default::default()
    };
    // Ein Nachtrag zu einem Blatt, das noch niemand sieht, verrät dessen Kennung nicht.
    let liegt = |id: &str| k.blaetter.iter().any(|b| b.id == id && !b.verdeckt && !b.stand.is_empty());
    k.blaetter
        .iter()
        .filter(|b| !b.verdeckt && matches!(b.stand.as_str(), AUSGELEGT | AUFGEDECKT))
        .map(|b| {
            let aufgedeckt = b.stand == AUFGEDECKT;
            let leere = Stimme::default();
            let mut frueher: Vec<&Fassung> = b.fassungen.iter().filter(|f| !f.verdeckt).collect();
            frueher.sort_by_key(|f| f.nummer);
            Blattsicht {
                id: b.id.clone(),
                nummer: b.nummer.clone(),
                tag: b.tag.clone(),
                name: b.name.clone(),
                text: b.text.clone(),
                fassung: b.fassung,
                frueher: frueher.into_iter().map(|f| f.text.clone()).collect(),
                zu: if liegt(&b.zu) { b.zu.clone() } else { String::new() },
                von: if sichtbar(&b.von) { b.von.clone() } else { String::new() },
                aufgedeckt,
                mein: (!meine.is_empty() && stimmt(meine)).then(|| {
                    let s = b.stimmen.iter().find(|s| s.id == meine).unwrap_or(&leere);
                    let fremd = !aufgedeckt && !s.stand.is_empty() && s.bogen != mein_bogen;
                    let mut z = if fremd { Stimmsicht { fremd, ..Default::default() } } else { zeige(b, s) };
                    // Der Name kommt nie aus der Stimme: Ob es schon eine gibt, verriete eine Vormerkung.
                    z.name = k.fraktionen.iter().find(|f| f.id == meine && sichtbar(meine)).map(|f| f.name.clone()).unwrap_or_default();
                    z.gezaehlt = s.gezaehlt.iter().find(|g| g.id == mein_bogen).map_or(0, |g| g.am);
                    z.fraktion = meine.to_string();
                    z
                }),
                stimmen: if aufgedeckt {
                    k.fraktionen
                        .iter()
                        .filter(|f| f.stimmt && sichtbar(&f.id))
                        .map(|f| match b.stimmen.iter().find(|s| s.id == f.id) {
                            Some(s) => zeige(b, s),
                            None => Stimmsicht { fraktion: f.id.clone(), name: f.name.clone(), ..Default::default() },
                        })
                        .collect()
                } else {
                    vec![]
                },
            }
        })
        .collect()
}

/// Ob Spieler gerade eigene Vorlagen einbringen dürfen.
pub fn antraege_offen(k: &Kampagne) -> bool {
    if !k.antraege {
        return false;
    }
    let tag = |id: &str| k.start.tage.iter().position(|t| t.id == id);
    match (tag(&k.antraege_ab), tag(&k.start.heute)) {
        (None, _) => k.antraege_ab.is_empty(),
        (Some(ab), Some(heute)) => heute >= ab,
        (Some(_), None) => false,
    }
}

/// Eine Vorlage, wie sie die Spielleitung sieht.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Vorlage {
    pub id: String,
    pub bogen: String,
    pub charakter: String,
    pub fraktion: String,
    pub name: String,
    pub text: String,
    pub am: i64,
}

/// Was Spieler eingebracht haben und noch niemand beantwortet hat. Sagt der
/// Spieler nach einer Rückgabe etwas anderes, ist das eine neue Vorlage.
pub fn vorlagen(k: &Kampagne, boegen: &BTreeMap<String, Bogen>) -> Vec<Vorlage> {
    let mut aus: Vec<Vorlage> = k
        .plaetze
        .iter()
        .filter_map(|p| Some((p, boegen.get(&p.bogen)?)))
        .flat_map(|(p, b)| b.antraege.iter().filter(|a| a.kampagne == k.id.als_str()).take(HOECHSTENS_ANTRAEGE).map(move |a| (p, b, a)))
        .filter(|(_, _, a)| match k.antworten.iter().find(|x| x.id == a.id) {
            Some(x) => x.am < a.am,
            None => !k.blaetter.iter().any(|x| x.antrag == a.id),
        })
        .map(|(p, b, a)| Vorlage { id: a.id.clone(), bogen: b.id.to_string(), charakter: b.name.clone(), fraktion: p.fraktion.clone(), name: a.name.trim().chars().take(LAENGSTER_NAME).collect(), text: kuerze(&a.text), am: a.am })
        .collect();
    aus.sort_by(|a, b| a.am.cmp(&b.am).then_with(|| a.id.cmp(&b.id)));
    aus
}

/// Die Antworten auf die Vorlagen dieses Bogens.
pub fn antworten(k: &Kampagne, bogen: Option<&Bogen>) -> Vec<Antwortsicht> {
    let seine = |id: &str| bogen.is_some_and(|b| b.antraege.iter().any(|a: &Antrag| a.id == id && a.kampagne == k.id.als_str()));
    k.antworten.iter().filter(|a| !a.verdeckt && seine(&a.id)).map(|a| Antwortsicht { id: a.id.clone(), stand: a.stand.clone(), text: a.text.clone() }).collect()
}

#[cfg(test)]
#[path = "unterschriften_tests.rs"]
mod tests;
