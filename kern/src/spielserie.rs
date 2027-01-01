//! Spieltermine, die sich wiederholen (0.6.27).
//!
//! Bei der Spielleitung steht eine Serie als eine einzige Regel. Zu den
//! Spielern reisen fertige Abende, damit auch eine ältere App sie als
//! gewöhnliche Termine zeigt. Gerechnet wird nur mit Kalendertagen: Die Uhrzeit
//! steht so da, wie sie in Deutschland auf der Uhr steht, und bleibt es auch
//! nach einer Zeitumstellung. Dieselbe Rechnung steht in `spieltermine.ts`.

use jiff::ToSpan;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::bogen::{Weitere, leer};
use crate::spielerwelt::{Spieltermin, Verweis};

/// So viele Monate im Voraus reisen die Abende zu den Spielern.
const VORAUS: i32 = 6;
/// Und so viele zurück, damit gerade Gespieltes nicht sofort verschwindet.
const ZURUECK: i32 = 3;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spielserie {
    #[serde(default)]
    pub id: String,
    /// Der erste Abend, `JJJJ-MM-TT`. Sein Wochentag gilt für alle.
    #[serde(default)]
    pub beginn: String,
    /// Alle wie viele Wochen: 1 oder 2.
    #[serde(default)]
    pub takt: u32,
    /// Der letzte mögliche Tag, leer ohne Ende.
    #[serde(default, skip_serializing_if = "leer")]
    pub bis: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub zeit: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub text: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub kampagne: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub fuer: Vec<Verweis>,
    /// Nur die Abende, die anders sind als die Regel.
    #[serde(default, skip_serializing_if = "leer")]
    pub abende: Vec<Abend>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Ein Abend, der ausfällt oder anders ist.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Abend {
    /// Der Tag, an dem er nach der Regel wäre.
    #[serde(default)]
    pub id: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub aus: bool,
    /// Ist er gesetzt, gilt für diesen Abend alles von hier.
    #[serde(default, skip_serializing_if = "leer")]
    pub eigen: bool,
    #[serde(default, skip_serializing_if = "leer")]
    pub datum: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub zeit: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub text: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub kampagne: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub fuer: Vec<Verweis>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

fn tag(t: &str) -> Option<Date> {
    (t.len() == 10).then(|| t.parse().ok()).flatten()
}

impl Spielserie {
    /// Ob Tage, Uhrzeiten und Takt so sind, wie die App sie anlegt.
    pub(crate) fn stimmt(&self) -> bool {
        let uhr = |zeit: &str, datum: &str| Spieltermin { zeit: zeit.into(), datum: datum.into(), ..Default::default() }.stimmt();
        tag(&self.beginn).is_some()
            && [1, 2].contains(&self.takt)
            && uhr(&self.zeit, &self.bis)
            && self.abende.iter().all(|a| tag(&a.id).is_some() && uhr(&a.zeit, &a.datum) && (!a.eigen || !a.datum.is_empty()))
    }

    /// Alle Abende zwischen zwei Tagen, beide eingeschlossen, mit der Angabe,
    /// ob er ausfällt. Ein verschobener zählt an seinem neuen Tag.
    pub fn abende_zwischen(&self, von: Date, bis: Date) -> Vec<(bool, Spieltermin)> {
        let Some(beginn) = tag(&self.beginn).filter(|_| [1, 2].contains(&self.takt)) else { return vec![] };
        let schritt = i64::from(self.takt) * 7;
        let ende = tag(&self.bis).unwrap_or(Date::MAX);
        let in_der_regel = |d: Date| d >= beginn && d <= ende && (d - beginn).get_days() as i64 % schritt == 0;
        let fertig = |tag: String, a: Option<&Abend>| {
            let id = format!("{}:{}", self.id, a.map_or(&tag, |a| &a.id));
            let t = match a.filter(|a| a.eigen) {
                Some(a) => Spieltermin { datum: a.datum.clone(), zeit: a.zeit.clone(), text: a.text.clone(), kampagne: a.kampagne.clone(), fuer: a.fuer.clone(), ..Default::default() },
                None => Spieltermin { datum: tag, zeit: self.zeit.clone(), text: self.text.clone(), kampagne: self.kampagne.clone(), fuer: self.fuer.clone(), ..Default::default() },
            };
            (a.is_some_and(|a| a.aus), Spieltermin { id, serie: self.id.clone(), ..t })
        };
        let mut aus: Vec<(bool, Spieltermin)> = self
            .abende
            .iter()
            .filter(|a| tag(&a.id).is_some_and(in_der_regel))
            .map(|a| fertig(a.id.clone(), Some(a)))
            .filter(|(_, t)| tag(&t.datum).is_some_and(|d| d >= von && d <= bis))
            .collect();
        let mut d = beginn;
        if von > beginn {
            let n = (von - beginn).get_days() as i64;
            d = beginn.saturating_add(((n + schritt - 1) / schritt * schritt).days());
        }
        while d <= bis && d <= ende {
            let t = d.to_string();
            if !self.abende.iter().any(|a| a.id == t) {
                aus.push(fertig(t, None));
            }
            match d.checked_add(schritt.days()) {
                Ok(n) => d = n,
                Err(_) => break,
            }
        }
        aus.sort_by(|(_, a), (_, b)| (&a.datum, &a.zeit).cmp(&(&b.datum, &b.zeit)));
        aus
    }
}

/// Die fertigen Abende aller Serien um `heute`: erst die geltenden, dann die
/// ausgefallenen. Das Fenster rückt monatsweise vor, damit nicht jeden Tag
/// wieder etwas zu verschicken ist.
pub(crate) fn fertige(serien: &[Spielserie], heute: Date) -> (Vec<Spieltermin>, Vec<Spieltermin>) {
    let von = heute.first_of_month().saturating_sub(ZURUECK.months());
    let bis = heute.saturating_add(VORAUS.months()).last_of_month();
    let (aus, da): (Vec<_>, Vec<_>) = serien.iter().flat_map(|s| s.abende_zwischen(von, bis)).partition(|(aus, _)| *aus);
    let nur = |l: Vec<(bool, Spieltermin)>| l.into_iter().map(|(_, t)| t).collect();
    (nur(da), nur(aus))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn donnerstags() -> Spielserie {
        Spielserie { id: "s1".into(), beginn: "2027-01-07".into(), takt: 1, zeit: "19:00".into(), text: "Runde".into(), ..Default::default() }
    }
    fn tage(s: &Spielserie, von: Date, bis: Date) -> Vec<String> {
        s.abende_zwischen(von, bis).into_iter().map(|(aus, t)| format!("{}{} {}", if aus { "-" } else { "" }, t.datum, t.zeit)).collect()
    }

    /// M4, M5: jede Woche, über die Zeitumstellung und den Jahreswechsel.
    #[test]
    fn jeden_donnerstag_zur_selben_uhrzeit() {
        let s = donnerstags();
        assert_eq!(tage(&s, date(2027, 3, 18), date(2027, 4, 1)), ["2027-03-18 19:00", "2027-03-25 19:00", "2027-04-01 19:00"]);
        assert_eq!(tage(&s, date(2027, 12, 28), date(2028, 1, 7)), ["2027-12-30 19:00", "2028-01-06 19:00"]);
        assert_eq!(tage(&s, date(2026, 12, 1), date(2027, 1, 8)), ["2027-01-07 19:00"], "nicht vor dem Beginn");
        // Der 29. Februar 2028 zählt mit.
        assert_eq!(tage(&s, date(2028, 2, 24), date(2028, 3, 3)), ["2028-02-24 19:00", "2028-03-02 19:00"]);
        let zwei = Spielserie { takt: 2, bis: "2027-02-10".into(), ..s };
        assert_eq!(tage(&zwei, date(2027, 1, 8), date(2027, 12, 31)), ["2027-01-21 19:00", "2027-02-04 19:00"]);
    }

    /// M6: Ausfallen, verschieben und ändern betrifft nur den einen Abend.
    #[test]
    fn eine_ausnahme_laesst_alle_anderen_stehen() {
        let mut s = donnerstags();
        s.abende = vec![
            Abend { id: "2027-01-14".into(), aus: true, ..Default::default() },
            Abend { id: "2027-01-21".into(), eigen: true, datum: "2027-01-23".into(), zeit: "18:00".into(), ..Default::default() },
            Abend { id: "2027-01-22".into(), aus: true, ..Default::default() },
        ];
        assert_eq!(tage(&s, date(2027, 1, 1), date(2027, 1, 31)), ["2027-01-07 19:00", "-2027-01-14 19:00", "2027-01-23 18:00", "2027-01-28 19:00"]);
        assert!(tage(&s, date(2027, 1, 21), date(2027, 1, 22)).is_empty(), "am alten Tag steht er nicht mehr");
        assert!(s.stimmt());
        assert!(!Spielserie { takt: 3, ..s.clone() }.stimmt() && !Spielserie { beginn: "".into(), ..s.clone() }.stimmt() && !Spielserie { zeit: "25:00".into(), ..s }.stimmt());
    }

    #[test]
    fn ein_halbes_jahr_reist_voraus_und_ausgefallene_getrennt() {
        let mut s = donnerstags();
        s.abende = vec![Abend { id: "2027-01-14".into(), aus: true, ..Default::default() }];
        let (da, aus) = fertige(&[s], date(2027, 1, 31));
        assert_eq!((da[0].datum.as_str(), da.last().unwrap().datum.as_str()), ("2027-01-07", "2027-07-29"));
        assert_eq!(aus.iter().map(|t| t.datum.as_str()).collect::<Vec<_>>(), ["2027-01-14"]);
        assert!(da.iter().all(|t| t.serie == "s1" && t.datum != "2027-01-14"));
    }
}
