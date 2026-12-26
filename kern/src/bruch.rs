//! Exakte Brüche für die Rechnungen am Charakterbogen (0.6.0).
//!
//! Einfache Kommazahlen treffen eine Hälfte nicht immer genau: Aus 6,5 wird
//! 6,4999…, und das Runden liefert 6 statt 7. Hier bleibt jede Zahl ein
//! gekürzter Bruch, gerundet wird erst am Ende.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};
use std::str::FromStr;

use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Größer rechnet am Bogen niemand. Darüber bleibt der Wert stehen, statt
/// überzulaufen.
const GRENZE: i128 = 1_000_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bruch {
    oben: i64,
    /// Immer größer als null.
    unten: i64,
}

fn ggt(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { ggt(b, a % b) }
}

impl Bruch {
    pub const NULL: Bruch = Bruch { oben: 0, unten: 1 };

    pub const fn ganz(n: i32) -> Self {
        Bruch { oben: n as i64, unten: 1 }
    }

    /// `None` bei einem Nenner von null oder jenseits jeder sinnvollen Größe.
    pub fn neu(oben: i64, unten: i64) -> Option<Self> {
        Self::aus(i128::from(oben), i128::from(unten))
    }

    fn aus(oben: i128, unten: i128) -> Option<Self> {
        if unten == 0 {
            return None;
        }
        let t = ggt(oben, unten).max(1) * unten.signum();
        let (o, u) = (oben / t, unten / t);
        (o.abs() <= GRENZE && u <= GRENZE).then_some(Bruch { oben: o as i64, unten: u as i64 })
    }

    pub fn plus(self, b: Self) -> Option<Self> {
        let (a, c) = (i128::from(self.unten), i128::from(b.unten));
        Self::aus(i128::from(self.oben) * c + i128::from(b.oben) * a, a * c)
    }

    pub fn mal(self, b: Self) -> Option<Self> {
        Self::aus(i128::from(self.oben) * i128::from(b.oben), i128::from(self.unten) * i128::from(b.unten))
    }

    pub fn durch(self, b: Self) -> Option<Self> {
        Self::aus(i128::from(self.oben) * i128::from(b.unten), i128::from(self.unten) * i128::from(b.oben))
    }

    /// Kaufmännisch wie in der Tabelle: Die Hälfte geht von der Null weg.
    pub fn gerundet(self) -> i64 {
        let (o, u) = (i128::from(self.oben), i128::from(self.unten));
        let betrag = (2 * o.abs() + u) / (2 * u);
        (betrag * o.signum()) as i64
    }

    pub fn abgerundet(self) -> i64 {
        self.oben.div_euclid(self.unten)
    }

    pub fn aufgerundet(self) -> i64 {
        -(-self.oben).div_euclid(self.unten)
    }

    pub fn ist_ganz(self) -> bool {
        self.unten == 1
    }
}

impl Default for Bruch {
    fn default() -> Self {
        Self::NULL
    }
}

impl From<i32> for Bruch {
    fn from(n: i32) -> Self {
        Self::ganz(n)
    }
}

/// Bei unsinnig großen Zahlen bleibt der linke Wert stehen.
impl Add for Bruch {
    type Output = Bruch;
    fn add(self, b: Self) -> Self {
        self.plus(b).unwrap_or(self)
    }
}

impl Neg for Bruch {
    type Output = Bruch;
    fn neg(self) -> Self {
        Bruch { oben: -self.oben, unten: self.unten }
    }
}

impl Sub for Bruch {
    type Output = Bruch;
    fn sub(self, b: Self) -> Self {
        self + -b
    }
}

impl Mul for Bruch {
    type Output = Bruch;
    fn mul(self, b: Self) -> Self {
        self.mal(b).unwrap_or(self)
    }
}

impl PartialOrd for Bruch {
    fn partial_cmp(&self, b: &Self) -> Option<Ordering> {
        Some(self.cmp(b))
    }
}

impl Ord for Bruch {
    fn cmp(&self, b: &Self) -> Ordering {
        (i128::from(self.oben) * i128::from(b.unten)).cmp(&(i128::from(b.oben) * i128::from(self.unten)))
    }
}

impl fmt::Display for Bruch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ist_ganz() { write!(f, "{}", self.oben) } else { write!(f, "{}/{}", self.oben, self.unten) }
    }
}

/// Liest `13`, `13/2`, `6,5` und `6.5`.
impl FromStr for Bruch {
    type Err = ();
    fn from_str(text: &str) -> Result<Self, ()> {
        let t = text.trim();
        if let Some((o, u)) = t.split_once('/') {
            return Self::neu(o.trim().parse().map_err(|_| ())?, u.trim().parse().map_err(|_| ())?).ok_or(());
        }
        let Some((vorn, hinten)) = t.split_once([',', '.']) else {
            return Self::neu(t.parse().map_err(|_| ())?, 1).ok_or(());
        };
        if hinten.is_empty() || hinten.len() > 9 || !hinten.bytes().all(|b| b.is_ascii_digit()) {
            return Err(());
        }
        let ziffern: i64 = format!("{vorn}{hinten}").parse().map_err(|_| ())?;
        Self::neu(ziffern, 10i64.pow(hinten.len() as u32)).ok_or(())
    }
}

/// In der Datei steht eine ganze Zahl oder der Text `"13/2"`, nie eine Kommazahl.
impl Serialize for Bruch {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.ist_ganz() { s.serialize_i64(self.oben) } else { s.collect_str(self) }
    }
}

impl<'de> Deserialize<'de> for Bruch {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Leser;
        impl Visitor<'_> for Leser {
            type Value = Bruch;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("eine Zahl oder ein Bruch wie \"13/2\"")
            }
            fn visit_i64<E: Error>(self, n: i64) -> Result<Bruch, E> {
                Bruch::neu(n, 1).ok_or_else(|| E::custom("Die Zahl ist zu groß."))
            }
            fn visit_u64<E: Error>(self, n: u64) -> Result<Bruch, E> {
                i64::try_from(n).map_err(E::custom).and_then(|n| self.visit_i64(n))
            }
            fn visit_f64<E: Error>(self, n: f64) -> Result<Bruch, E> {
                self.visit_str(&n.to_string())
            }
            fn visit_str<E: Error>(self, t: &str) -> Result<Bruch, E> {
                t.parse().map_err(|()| E::custom("Das ist keine Zahl."))
            }
        }
        d.deserialize_any(Leser)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(o: i64, u: i64) -> Bruch {
        Bruch::neu(o, u).unwrap()
    }

    /// B4: Jede Summe dreier Zehntel-Anteile zweier Grundwerte, verglichen mit
    /// einer Rechnung nur in ganzen Zehnteln.
    #[test]
    fn rundet_bei_allen_wertepaaren_richtig() {
        let (mut geprueft, mut haelften) = (0, 0);
        for x in 1..=20i64 {
            for y in 1..=20i64 {
                for (p, q) in [(1, 9), (2, 8), (3, 7), (4, 6), (5, 5), (15, 5), (7, 10)] {
                    let zehntel = x * p + y * q;
                    let wert = Bruch::ganz(x as i32) * b(p, 10) + Bruch::ganz(y as i32) * b(q, 10);
                    assert_eq!(wert.gerundet(), (zehntel + 5) / 10, "{x} {y} {p} {q}");
                    geprueft += 1;
                    haelften += usize::from(zehntel % 10 == 5);
                }
            }
        }
        assert!(geprueft == 2800 && haelften > 200, "{haelften}");
    }

    #[test]
    fn die_haelfte_geht_von_der_null_weg() {
        assert_eq!([b(13, 2), b(-13, 2), b(64, 10), b(-64, 10), b(0, 5)].map(Bruch::gerundet), [7, -7, 6, -6, 0]);
        assert_eq!((b(-13, 2).abgerundet(), b(-13, 2).aufgerundet(), b(13, 2).abgerundet(), b(13, 2).aufgerundet()), (-7, -6, 6, 7));
    }

    #[test]
    fn liest_und_schreibt_ohne_kommazahlen() {
        for (text, soll) in [("7", "7"), ("\"13/2\"", "\"13/2\""), ("6.5", "\"13/2\""), ("0.1", "\"1/10\""), ("\"6,5\"", "\"13/2\""), ("\"-0,5\"", "\"-1/2\""), ("\"4/2\"", "2")] {
            let wert: Bruch = serde_json::from_str(text).unwrap();
            assert_eq!(serde_json::to_string(&wert).unwrap(), soll, "{text}");
        }
        for falsch in ["\"\"", "\"1/0\"", "\"sieben\"", "1e30", "\"6,\"", "null"] {
            assert!(serde_json::from_str::<Bruch>(falsch).is_err(), "{falsch}");
        }
    }

    #[test]
    fn zu_grosse_zahlen_laufen_nicht_ueber() {
        let gross = b(GRENZE as i64, 1);
        assert_eq!((gross * gross, gross + gross, Bruch::neu(i64::MIN, -1), Bruch::neu(1, 0)), (gross, gross, None, None));
        assert!(b(1, 3) < b(1, 2) && b(-1, 2) < Bruch::NULL);
        assert_eq!(b(1, 2).durch(Bruch::NULL), None);
    }
}
