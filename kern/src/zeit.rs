//! Zeit in der Spielwelt.
//!
//! Die Welt hat eigene Kalender mit eigenen Monaten und Monatslängen (der
//! Augustiuskalender etwa zehn Monate mit 38 bis 41 Tagen, Tam Tam fünf).
//! Ein [`Weltdatum`] ist deshalb bewusst nur Jahr, Monat und Tag als Zahlen.
//! Welche Monate es gibt und wie lang sie sind, weiß der Kalender, auf den ein
//! [`Zeitraum`] verweisen kann. Fehlt der Verweis, gilt der Standardkalender
//! des Arbeitsbereichs.
//!
//! Ein Datum darf ungenau sein: nur Jahr, Jahr und Monat, oder vollständig.
//! Geschrieben wird es als `1215`, `1215-07` oder `1215-07-34`. Kalender mit
//! Epochen hängen die Epoche an: `425-03-22 3E`.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::fehler::Fehler;
use crate::kennung::Kennung;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Weltdatum {
    pub jahr: i32,
    pub monat: Option<u16>,
    pub tag: Option<u16>,
    /// Die Epoche bei Kalendern, die in Epochen zählen („3E“). Fehlt sie,
    /// gilt die Epoche, die der Kalender dafür nennt.
    pub epoche: Option<u16>,
}

impl Weltdatum {
    pub fn jahr(jahr: i32) -> Self {
        Self { jahr, monat: None, tag: None, epoche: None }
    }

    pub fn monat(jahr: i32, monat: u16) -> Self {
        Self { jahr, monat: Some(monat), tag: None, epoche: None }
    }

    pub fn tag(jahr: i32, monat: u16, tag: u16) -> Self {
        Self { jahr, monat: Some(monat), tag: Some(tag), epoche: None }
    }

    /// Dasselbe Datum in der genannten Epoche.
    pub fn in_epoche(self, epoche: Option<u16>) -> Self {
        Self { epoche, ..self }
    }

    /// Liest `1215`, `1215-07`, `1215-07-34`, `-200` sowie die deutsche
    /// Schreibweise `34.7.1215` und `7.1215`. Die Zeitrechnung darf dahinter
    /// stehen: `200 v.d.g.K` ist das Jahr -200, `1215 n.d.g.K` das Jahr 1215.
    pub fn parse(text: &str) -> Result<Self, Fehler> {
        let fehler = || Fehler::UngueltigesDatum(text.to_string());
        let (s, epoche) = epoche(text.trim());
        if epoche.is_some() {
            let d = Self::parse(s).map_err(|_| fehler())?;
            return if d.epoche.is_none() && d.jahr > 0 { Ok(d.in_epoche(epoche)) } else { Err(fehler()) };
        }
        let (s, vorher) = zeitrechnung(s);
        if vorher {
            let d = Self::parse(s).map_err(|_| fehler())?;
            return if d.jahr > 0 { Ok(Self { jahr: -d.jahr, ..d }) } else { Err(fehler()) };
        }
        let teile: Vec<i64> = if s.contains('.') {
            let mut t = s.split('.').map(|t| t.trim().parse::<i64>()).collect::<Result<Vec<_>, _>>().map_err(|_| fehler())?;
            t.reverse();
            t
        } else {
            let (vorzeichen, rest) = match s.strip_prefix('-') {
                Some(rest) => (-1, rest),
                None => (1, s),
            };
            let mut t = rest.split('-').map(|t| t.parse::<i64>()).collect::<Result<Vec<_>, _>>().map_err(|_| fehler())?;
            if let Some(j) = t.first_mut() {
                *j *= vorzeichen;
            }
            t
        };
        let klein = |z: i64| u16::try_from(z).ok().filter(|z| *z >= 1).ok_or_else(fehler);
        let jahr = |z: i64| i32::try_from(z).map_err(|_| fehler());
        match teile.as_slice() {
            [j] => Ok(Self::jahr(jahr(*j)?)),
            [j, m] => Ok(Self::monat(jahr(*j)?, klein(*m)?)),
            [j, m, t] => Ok(Self::tag(jahr(*j)?, klein(*m)?, klein(*t)?)),
            _ => Err(fehler()),
        }
    }

    /// Frühester Tag, den dieses (vielleicht ungenaue) Datum meinen kann.
    fn anfang(&self) -> (i32, u16, u16) {
        (self.jahr, self.monat.unwrap_or(1), self.tag.unwrap_or(1))
    }

    /// Spätester Tag, den dieses (vielleicht ungenaue) Datum meinen kann.
    fn ende(&self) -> (i32, u16, u16) {
        (self.jahr, self.monat.unwrap_or(u16::MAX), self.tag.unwrap_or(u16::MAX))
    }
}

/// Trennt eine angehängte Epoche wie „3E“ ab.
fn epoche(text: &str) -> (&str, Option<u16>) {
    let Some(ohne) = text.strip_suffix(['E', 'e']) else { return (text, None) };
    let ziffern = ohne.len() - ohne.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (rest, zahl) = ohne.split_at(ohne.len() - ziffern);
    match zahl.parse::<u16>() {
        Ok(e) if e >= 1 && rest.ends_with(char::is_whitespace) => (rest.trim_end(), Some(e)),
        _ => (text, None),
    }
}

/// Trennt eine angehängte Zeitrechnung ab. Liefert den Rest und ob das
/// Datum vor der Zeitenwende liegt.
fn zeitrechnung(text: &str) -> (&str, bool) {
    let klein: String = text.to_lowercase();
    for (endung, vorher) in [("v.d.g.k.", true), ("v.d.g.k", true), ("vdgk", true), ("n.d.g.k.", false), ("n.d.g.k", false), ("ndgk", false)] {
        if klein.ends_with(endung) && text.is_char_boundary(text.len() - endung.len()) {
            return (text[..text.len() - endung.len()].trim(), vorher);
        }
    }
    (text, false)
}

impl fmt::Display for Weltdatum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.jahr)?;
        if let Some(m) = self.monat {
            write!(f, "-{m:02}")?;
            if let Some(t) = self.tag {
                write!(f, "-{t:02}")?;
            }
        }
        if let Some(e) = self.epoche {
            write!(f, " {e}E")?;
        }
        Ok(())
    }
}

impl Serialize for Weltdatum {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // Ein reines Jahr steht als schlichte Zahl in der Datei: `von: 1230`.
        match (self.monat, self.epoche) {
            (None, None) => s.serialize_i32(self.jahr),
            _ => s.serialize_str(&self.to_string()),
        }
    }
}

impl<'de> Deserialize<'de> for Weltdatum {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Roh {
            Zahl(i32),
            Text(String),
        }
        match Roh::deserialize(d)? {
            Roh::Zahl(j) => Ok(Weltdatum::jahr(j)),
            Roh::Text(t) => Weltdatum::parse(&t).map_err(serde::de::Error::custom),
        }
    }
}

/// „Gültig von … bis …“. Beide Grenzen zählen mit, jede darf fehlen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zeitraum {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub von: Option<Weltdatum>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bis: Option<Weltdatum>,
    /// Kalender, in dem die Daten gemeint sind. Fehlt er, gilt der
    /// Standardkalender des Arbeitsbereichs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kalender: Option<Kennung>,
}

impl Zeitraum {
    pub fn von_bis(von: Option<Weltdatum>, bis: Option<Weltdatum>) -> Self {
        Self { von, bis, kalender: None }
    }

    /// Gilt die Angabe zum genannten Zeitpunkt? Bei ungenauen Daten wird
    /// großzügig gerechnet: „bis 1248“ gilt das ganze Jahr 1248.
    pub fn gilt_am(&self, zeitpunkt: &Weltdatum) -> bool {
        self.von.is_none_or(|v| v.anfang() <= zeitpunkt.ende())
            && self.bis.is_none_or(|b| zeitpunkt.anfang() <= b.ende())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesen_und_schreiben() {
        for (text, datum) in [
            ("1215", Weltdatum::jahr(1215)),
            ("1215-07", Weltdatum::monat(1215, 7)),
            ("1215-07-34", Weltdatum::tag(1215, 7, 34)),
            ("-200", Weltdatum::jahr(-200)),
            ("-200-03-41", Weltdatum::tag(-200, 3, 41)),
        ] {
            assert_eq!(Weltdatum::parse(text).unwrap(), datum);
            assert_eq!(datum.to_string(), text);
        }
        assert_eq!(Weltdatum::parse("34.7.1215").unwrap(), Weltdatum::tag(1215, 7, 34));
        assert_eq!(Weltdatum::parse("1252-3-22").unwrap(), Weltdatum::tag(1252, 3, 22));
        // Mit Zeitrechnung, ohne Minuszeichen.
        assert_eq!(Weltdatum::parse("200 v.d.g.K").unwrap(), Weltdatum::jahr(-200));
        assert_eq!(Weltdatum::parse("200 v.d.g.K.").unwrap(), Weltdatum::jahr(-200));
        assert_eq!(Weltdatum::parse("3.7.200 V.D.G.K").unwrap(), Weltdatum::tag(-200, 7, 3));
        assert_eq!(Weltdatum::parse("1215 n.d.g.K").unwrap(), Weltdatum::jahr(1215));
        assert!(Weltdatum::parse("-200 v.d.g.K").is_err(), "doppelt verneint");
        assert!(Weltdatum::parse("v.d.g.K").is_err());
    }

    #[test]
    fn epochen() {
        let d = Weltdatum::parse("425-03-22 3E").unwrap();
        assert_eq!(d, Weltdatum::tag(425, 3, 22).in_epoche(Some(3)));
        assert_eq!(d.to_string(), "425-03-22 3E");
        assert_eq!(Weltdatum::parse("22.3.425 3E").unwrap(), d);
        assert_eq!(Weltdatum::parse("425 1e").unwrap(), Weltdatum::jahr(425).in_epoche(Some(1)));
        assert_eq!(serde_json::to_string(&Weltdatum::jahr(425).in_epoche(Some(1))).unwrap(), r#""425 1E""#);
        assert_eq!(serde_json::from_str::<Weltdatum>(r#""425 1E""#).unwrap(), Weltdatum::jahr(425).in_epoche(Some(1)));
        for falsch in ["425 0E", "425 3E 2E", "200 v.d.g.K 3E", "3E", "4253E"] {
            assert!(Weltdatum::parse(falsch).is_err(), "{falsch}");
        }
    }

    #[test]
    fn unsinn_wird_abgelehnt() {
        for falsch in ["", "abc", "1215-00", "1215-07-00", "1-2-3-4", "12.x.1215", "1215-"] {
            assert!(Weltdatum::parse(falsch).is_err(), "{falsch}");
        }
    }

    #[test]
    fn weltkalender_mit_41_tagen_ist_erlaubt() {
        assert!(Weltdatum::parse("1215-10-41").is_ok());
    }

    #[test]
    fn reihenfolge() {
        let mut daten = vec![Weltdatum::tag(1215, 7, 34), Weltdatum::jahr(1186), Weltdatum::monat(1215, 2), Weltdatum::jahr(-5)];
        daten.sort();
        assert_eq!(daten.iter().map(|d| d.to_string()).collect::<Vec<_>>(), ["-5", "1186", "1215-02", "1215-07-34"]);
    }

    #[test]
    fn gueltigkeit() {
        let herzog = Zeitraum::von_bis(Some(Weltdatum::jahr(1230)), Some(Weltdatum::jahr(1248)));
        assert!(!herzog.gilt_am(&Weltdatum::jahr(1229)));
        assert!(herzog.gilt_am(&Weltdatum::jahr(1230)));
        assert!(herzog.gilt_am(&Weltdatum::tag(1248, 10, 41)));
        assert!(!herzog.gilt_am(&Weltdatum::jahr(1249)));

        let genau = Zeitraum::von_bis(Some(Weltdatum::tag(1211, 3, 5)), None);
        assert!(genau.gilt_am(&Weltdatum::jahr(1211)), "im Jahr 1211 gilt es zumindest zeitweise");
        assert!(!genau.gilt_am(&Weltdatum::tag(1211, 3, 4)));
        assert!(genau.gilt_am(&Weltdatum::tag(1211, 3, 5)));
        assert!(Zeitraum::default().gilt_am(&Weltdatum::jahr(1)));
    }

    #[test]
    fn in_dateien() {
        let z: Zeitraum = serde_json::from_str(r#"{"von": 1230, "bis": "34.7.1248"}"#).unwrap();
        assert_eq!(z.von, Some(Weltdatum::jahr(1230)));
        assert_eq!(serde_json::to_string(&z).unwrap(), r#"{"von":1230,"bis":"1248-07-34"}"#);
    }
}
