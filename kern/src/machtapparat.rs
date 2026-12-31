//! Machtapparat, Tag der Handlung und Fälligliste (0.6.19).
//!
//! Alles hier ist nur für die Spielleitung. Es liegt an der Kampagne und an
//! ihren Fraktionen, und [`crate::kampagne::Sicht`] nennt nichts davon.
//!
//! **Gerechnet wird, entschieden nie.** Daten stehen so in der Kampagne, wie
//! man sie schreibt („4. Taumond 1252“). Erst [`lage`] rechnet sie mit einem
//! Kalender des Wikis um und sagt, was fällig ist. Hier hakt niemand etwas ab
//! und verschiebt niemand etwas.
//!
//! **Ein Plan** läuft Schritt für Schritt ab seinem Beginn: Jeder Schritt
//! beginnt, wo der vorige endet. Ein Schritt mit festem Termin endet an ihm,
//! und wird der vorige nicht rechtzeitig fertig, kommt der Plan zu spät.

use serde::{Deserialize, Serialize};

use crate::bogen::{Weitere, leer, teil};
use crate::kalender::{Kalender, genauigkeit};
use crate::kampagne::{Kampagne, Nennung};

/// So viele Tage schaut die Fälligliste höchstens voraus.
pub const VORAUS: i64 = 30;

teil!(
    /// Was eine Fraktion ahnt, weiß oder beweisen kann.
    Wissen {
        id: String,
        text: String,
        /// `ahnt`, `weiss` oder `beweise`.
        stufe: String,
        seit: String,
        woher: String,
    }
);

teil!(
    /// Worauf eine Fraktion zurückgreifen kann, Stufe 0 bis 5.
    Ressource {
        id: String,
        name: String,
        stufe: u32,
        /// Eine genaue Zahl, vor allem bei Truppen.
        zahl: Option<i64>,
        notiz: String,
    }
);

teil!(
    Planschritt {
        id: String,
        text: String,
        dauer: i64,
        /// Ein fester Tag, an dem er endet. Leer: Er endet nach seiner Dauer.
        termin: String,
        von: String,
        nach: String,
        wer: String,
        fertig: bool,
    }
);

teil!(
    Plan {
        id: String,
        /// Bleibt über mehrere Lieferungen gleich.
        kennung: String,
        titel: String,
        ziel: String,
        ausloeser: String,
        /// `idee`, `laeuft`, `ruht`, `erledigt` oder `gescheitert`.
        stand: String,
        /// Leer: Er wartet auf seinen Auslöser.
        beginn: String,
        /// Bis zu diesem Tag muss er fertig sein. Leer: egal.
        bis: String,
        schritte: Vec<Planschritt>,
        anzeichen: String,
        gegenmittel: String,
        folge: String,
    }
);

teil!(
    /// Ein fester Tag der Kampagne, etwa ein großes Treffen.
    Termin {
        id: String,
        datum: String,
        titel: String,
        fertig: bool,
    }
);

teil!(
    /// Eine Figur mit Bild: für eine Fraktion oder ohne eine. Name, Rolle und
    /// Bild werden einzeln aufgedeckt.
    Vertreter {
        id: String,
        kennung: String,
        name: String,
        rolle: String,
        volk: String,
        bild: String,
        artikel: String,
        /// Nur für die Spielleitung.
        notiz: String,
        name_sicht: String,
        /// Zählt erst, wenn auch der Name aufgedeckt ist.
        rolle_sicht: String,
        bild_sicht: String,
    }
);

teil!(
    /// Ein passiver Wert eines Gegners als Zahl.
    Passivwert {
        id: String,
        name: String,
        zahl: i64,
    }
);

teil!(
    Gegneraktion {
        id: String,
        /// 1, 2 oder 3. 0 ist eine einzigartige: einmal je Kampf, jederzeit.
        slot: u32,
        name: String,
        text: String,
        schaden: String,
    }
);

teil!(
    /// Einer von mehreren gleichen Gegnern, mit eigenem Leben.
    Stueck {
        id: String,
        name: String,
        /// Was gerade da ist. Fehlt es, ist es voll.
        leben: Option<i64>,
        /// Welche einzigartigen Aktionen in diesem Kampf schon dran waren.
        genutzt: Vec<Nennung>,
    }
);

teil!(
    Gegner {
        id: String,
        name: String,
        bild: String,
        /// Kennung eines Vertreters oder einer Figur dieser Kampagne.
        vertreter: String,
        /// `<Welt>/<Artikel>` (0.6.22).
        artikel: String,
        leben: i64,
        /// In Fuß.
        bewegung: i64,
        initiative: String,
        resistenzen: String,
        schwaechen: String,
        immunitaeten: String,
        passiv: String,
        passivwerte: Vec<Passivwert>,
        aktionen: Vec<Gegneraktion>,
        stuecke: Vec<Stueck>,
        notiz: String,
    }
);

// ---------- Rechnen ----------

/// Wann ein Schritt liegt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Schrittzeit {
    pub id: String,
    pub beginn: String,
    pub ende: String,
    /// So viele Tage nach seinem festen Termin wird er erst fertig.
    pub zu_spaet: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Planzeit {
    pub id: String,
    /// Leer, solange kein Beginn feststeht.
    pub ende: String,
    /// So viele Tage nach `bis` wird er erst fertig.
    pub zu_spaet: i64,
    pub schritte: Vec<Schrittzeit>,
    /// Daten darin, die der Kalender nicht versteht.
    pub fehler: Vec<String>,
}

/// Eine Zeile der Fälligliste.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Faellig {
    /// `heute`, `bald`, `spaet` oder `wartet`.
    pub gruppe: String,
    /// `schritt`, `beginn`, `plan` oder `termin`.
    pub art: String,
    /// Kennung der Fraktion, leer bei einem Termin.
    pub fraktion: String,
    pub plan: String,
    /// Kennung des Schritts oder Termins.
    pub eintrag: String,
    pub titel: String,
    pub zusatz: String,
    pub datum: String,
    /// Tage bis dahin, unter null seit wann. Bei `spaet`: um wie viele Tage.
    pub tage: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Terminzeit {
    pub id: String,
    pub datum: String,
    pub tage: Option<i64>,
    pub fehler: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Lage {
    /// Der heutige Tag, wie ihn der Kalender schreibt. Leer: keiner gesetzt.
    pub heute: String,
    /// Warum sich der heutige Tag nicht rechnen lässt.
    pub fehler: String,
    pub termine: Vec<Terminzeit>,
    pub plaene: Vec<Planzeit>,
    pub faellig: Vec<Faellig>,
}

/// Der Tag, den ein Text meint. Monat oder Jahr allein genügt nicht.
pub fn tag(kal: &Kalender, text: &str) -> Result<i64, String> {
    let d = kal.lies(text)?;
    kal.pruefe(&d)?;
    if genauigkeit(&d) < 2 {
        return Err(format!("In „{}“ fehlt der Tag. Schreib etwa „3. {} 788“.", text.trim(), kal.monatsname(1)));
    }
    kal.tageszahl(&d)
}

fn worte(kal: &Kalender, tag: i64) -> String {
    kal.datum(tag).map(|d| kal.in_worten(&d)).unwrap_or_default()
}

/// Ein Datum, um Tage verschoben und so geschrieben, wie der Kalender es schreibt.
pub fn verschoben(kal: &Kalender, text: &str, tage: i64) -> Result<String, String> {
    let ziel = tag(kal, text)?.checked_add(tage).filter(|z| z.abs() < 1_000_000_000).ok_or("So weit rechnet der Kalender nicht.")?;
    kal.datum(ziel).map(|d| kal.in_worten(&d)).ok_or_else(|| format!("So früh gibt es {} noch nicht.", kal.name))
}

/// Ein gerechneter Schritt, in Tageszahlen: Beginn, Ende, Verspätung.
type Zeit = Option<(i64, i64, i64)>;

/// Rechnet einen Plan durch. Ohne Beginn zählt erst ein fester Termin.
fn rechne(kal: &Kalender, p: &Plan, fehler: &mut Vec<String>) -> (Option<i64>, Vec<Zeit>) {
    let mut lies = |text: &str| if text.trim().is_empty() { None } else { tag(kal, text).map_err(|e| fehler.push(e)).ok() };
    let beginn = lies(&p.beginn);
    let mut hier = beginn;
    let zeiten = p
        .schritte
        .iter()
        .map(|s| {
            let dauer = s.dauer.max(0);
            let fertig = hier.map(|h| h + dauer);
            let (ende, zu_spaet) = match (lies(&s.termin), fertig) {
                (Some(t), Some(f)) => (t.max(f), (f - t).max(0)),
                (Some(t), None) => (t, 0),
                (None, Some(f)) => (f, 0),
                (None, None) => return None,
            };
            hier = Some(ende);
            Some((ende - dauer, ende, zu_spaet))
        })
        .collect();
    (beginn, zeiten)
}

/// Was fällig ist. Ändert nichts.
pub fn lage(k: &Kampagne, kal: Option<&Kalender>) -> Lage {
    let mut aus = Lage::default();
    let Some(kal) = kal else {
        aus.fehler = "In deinem Wiki gibt es noch keinen Kalender. Ohne ihn kann die App keine Tage rechnen.".into();
        return aus;
    };
    let heute = match k.heute.trim() {
        "" => None,
        t => tag(kal, t).map_err(|e| aus.fehler = e).ok(),
    };
    aus.heute = heute.map(|h| worte(kal, h)).unwrap_or_default();
    let wann = |t: i64| heute.map(|h| t - h);
    let gruppe = |tage: i64| if tage <= 0 { Some("heute") } else if tage <= VORAUS { Some("bald") } else { None };
    for t in &k.termine {
        let mut z = Terminzeit { id: t.id.clone(), ..Default::default() };
        match tag(kal, &t.datum) {
            Ok(x) => {
                (z.datum, z.tage) = (worte(kal, x), wann(x));
                if let Some((tage, g)) = z.tage.filter(|_| !t.fertig).and_then(|n| Some((n, gruppe(n)?))) {
                    aus.faellig.push(Faellig { gruppe: g.into(), art: "termin".into(), eintrag: t.id.clone(), titel: t.titel.clone(), datum: z.datum.clone(), tage, ..Default::default() });
                }
            }
            Err(e) => z.fehler = e,
        }
        aus.termine.push(z);
    }
    for f in &k.fraktionen {
        for p in &f.plaene {
            let mut fehler = vec![];
            let (beginn, zeiten) = rechne(kal, p, &mut fehler);
            let ende = zeiten.iter().flatten().last().map(|z| z.1).or(beginn);
            let bis = if p.bis.trim().is_empty() { None } else { tag(kal, &p.bis).map_err(|e| fehler.push(e)).ok() };
            let zu_spaet = ende.zip(bis).map_or(0, |(e, b)| (e - b).max(0));
            let zeile = |gruppe: &str, art: &str, tage: i64| Faellig { gruppe: gruppe.into(), art: art.into(), fraktion: f.id.clone(), plan: p.id.clone(), titel: p.titel.clone(), tage, ..Default::default() };
            let laeuft = p.stand == "laeuft";
            let offen = laeuft || p.stand == "idee" || p.stand.is_empty();
            let rest = p.schritte.iter().any(|s| !s.fertig) || p.schritte.is_empty();
            if offen && p.beginn.trim().is_empty() && (!laeuft || zeiten.iter().all(Option::is_none)) {
                aus.faellig.push(Faellig { zusatz: p.ausloeser.clone(), ..zeile("wartet", "plan", 0) });
            }
            // Was noch nicht läuft, meldet nur seinen Beginn.
            if let Some((b, tage)) = beginn.and_then(|b| Some((b, wann(b)?))).filter(|(_, tage)| offen && (!laeuft || *tage > 0)) {
                if let Some(g) = gruppe(tage) {
                    aus.faellig.push(Faellig { zusatz: p.ausloeser.clone(), datum: worte(kal, b), ..zeile(g, "beginn", tage) });
                }
            }
            if offen && rest && zu_spaet > 0 {
                aus.faellig.push(Faellig { zusatz: format!("Endet am {}, gebraucht wird er am {}.", worte(kal, ende.unwrap_or_default()), worte(kal, bis.unwrap_or_default())), datum: worte(kal, ende.unwrap_or_default()), ..zeile("spaet", "plan", zu_spaet) });
            }
            for (s, z) in p.schritte.iter().zip(&zeiten).filter(|(s, _)| offen && !s.fertig) {
                let Some((_, ende, spaet)) = *z else { continue };
                let schritt = |gruppe: &str, tage: i64| Faellig { eintrag: s.id.clone(), titel: s.text.clone(), zusatz: p.titel.clone(), datum: worte(kal, ende), ..zeile(gruppe, "schritt", tage) };
                if spaet > 0 {
                    aus.faellig.push(Faellig { zusatz: format!("{}: Fertig am {}, gebraucht wird es am {}.", p.titel, worte(kal, ende), worte(kal, ende - spaet)), ..schritt("spaet", spaet) });
                }
                if let Some((tage, g)) = wann(ende).filter(|_| laeuft).and_then(|n| Some((n, gruppe(n)?))) {
                    aus.faellig.push(schritt(g, tage));
                }
            }
            aus.plaene.push(Planzeit {
                id: p.id.clone(),
                ende: ende.map(|e| worte(kal, e)).unwrap_or_default(),
                zu_spaet,
                schritte: p.schritte.iter().zip(&zeiten).map(|(s, z)| z.map_or_else(|| Schrittzeit { id: s.id.clone(), ..Default::default() }, |(a, e, n)| Schrittzeit { id: s.id.clone(), beginn: worte(kal, a), ende: worte(kal, e), zu_spaet: n })).collect(),
                fehler,
            });
        }
    }
    aus.faellig.sort_by_key(|f| f.tage);
    aus
}

#[cfg(test)]
#[path = "machtapparat_tests.rs"]
mod tests;
