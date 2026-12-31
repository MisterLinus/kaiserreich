//! Schaden, wie man ihn hinschreibt (0.6.22): `3W10+LVL` oder `1W6+0,3×MB+LVL`.
//!
//! Würfel bleiben stehen, alles andere wird zu einer fertigen Zahl. Was sich
//! nicht lesen lässt, bleibt genau, wie es dasteht.

use crate::bruch::Bruch;

#[derive(Debug, Clone, PartialEq)]
enum Glied {
    /// `3W10` oder `-1W4`.
    Wuerfel(String),
    /// Faktor mal ein benannter Wert. Ohne Namen eine feste Zahl.
    Zahl(Bruch, String),
}

/// Ein gelesener Schaden und was dahinter noch steht, etwa die Schadensart.
#[derive(Debug, Clone, PartialEq)]
pub struct Schaden {
    glieder: Vec<Glied>,
    rest: String,
}

/// Eine Zahl am Anfang und was danach kommt.
fn zahl(t: &str) -> (Option<Bruch>, &str) {
    let ziffern = |t: &str| t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    let mut ende = ziffern(t);
    if ende == 0 {
        return (None, t);
    }
    if let Some(nach) = t[ende..].strip_prefix([',', '.']) {
        let n = ziffern(nach);
        if n > 0 {
            ende += 1 + n;
        }
    }
    (t[..ende].parse().ok(), &t[ende..])
}

/// `None`, wenn es kein Schaden ist.
pub fn lies(text: &str) -> Option<Schaden> {
    let mut rest = text.trim();
    let mut glieder = Vec::new();
    loop {
        let (minus, t) = match rest.strip_prefix(['-', '−']) {
            Some(t) => (true, t),
            None => (false, rest.strip_prefix('+').unwrap_or(rest)),
        };
        let t = t.trim_start();
        let (n, nach) = zahl(t);
        if let (Some(_), Some(seiten)) = (n, nach.strip_prefix(['W', 'w', 'D', 'd'])) {
            let ende = seiten.find(|c: char| !c.is_ascii_digit()).unwrap_or(seiten.len());
            if ende > 0 {
                let anzahl = &t[..t.len() - nach.len()];
                glieder.push(Glied::Wuerfel(format!("{}{anzahl}W{}", if minus { "−" } else { "" }, &seiten[..ende])));
                rest = &seiten[ende..];
                if !weiter(&mut rest) {
                    break;
                }
                continue;
            }
        }
        // Ohne Malzeichen muss der Name unmittelbar folgen: „4 Feuer“ ist keine Rechnung.
        let mal = nach.trim_start().strip_prefix(['*', '×', '·']).map(str::trim_start);
        let name = mal.or(Some(nach)).filter(|_| n.is_some()).unwrap_or(t);
        let ende = name.find(|c: char| !c.is_alphabetic()).unwrap_or(name.len());
        let faktor = n.unwrap_or(Bruch::ganz(1));
        let faktor = if minus { -faktor } else { faktor };
        if ende > 0 {
            glieder.push(Glied::Zahl(faktor, name[..ende].to_string()));
            rest = &name[ende..];
        } else if n.is_some() && mal.is_none() {
            glieder.push(Glied::Zahl(faktor, String::new()));
            rest = nach;
        } else {
            return None;
        }
        if !weiter(&mut rest) {
            break;
        }
    }
    let rest = rest.trim();
    // „1W8/2W8“ ist eine Auswahl und keine Summe.
    (rest.is_empty() || rest.starts_with(|c: char| c.is_alphabetic() || c == '(' || c == ',')).then(|| Schaden { glieder, rest: rest.into() })
}

/// Ob noch ein Glied folgt.
fn weiter(rest: &mut &str) -> bool {
    let t = rest.trim_start();
    let ja = t.starts_with(['+', '-', '−']);
    if ja {
        *rest = t;
    }
    ja
}

impl Schaden {
    /// Setzt die Werte ein. `None`, wenn ein Name darin nichts bedeutet.
    pub fn rechne(&self, wert: impl Fn(&str) -> Option<Bruch>) -> Option<String> {
        let mut summe = Bruch::NULL;
        let mut text = String::new();
        for g in &self.glieder {
            match g {
                Glied::Wuerfel(w) => {
                    if !text.is_empty() && !w.starts_with('−') {
                        text.push('+');
                    }
                    text.push_str(w);
                }
                Glied::Zahl(f, name) if name.is_empty() => summe = summe + *f,
                Glied::Zahl(f, name) => summe = summe + *f * wert(name)?,
            }
        }
        let n = summe.gerundet();
        if text.is_empty() {
            text = n.to_string();
        } else if n != 0 {
            text.push_str(&if n < 0 { format!("−{}", -n) } else { format!("+{n}") });
        }
        if !self.rest.is_empty() {
            if !self.rest.starts_with(',') {
                text.push(' ');
            }
            text.push_str(&self.rest);
        }
        Some(text)
    }

    /// Ob ein Wert des Charakters darin vorkommt.
    pub fn rechnet(&self) -> bool {
        self.glieder.iter().any(|g| matches!(g, Glied::Zahl(_, n) if !n.is_empty()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mit(text: &str) -> Option<String> {
        lies(text)?.rechne(|n| match n.to_lowercase().as_str() {
            "lvl" => Some(Bruch::ganz(5)),
            "mb" => Some(Bruch::ganz(15)),
            _ => None,
        })
    }

    #[test]
    fn wuerfel_bleiben_und_der_rest_wird_eine_zahl() {
        for (text, soll) in [
            ("3W10+LVL", "3W10+5"),
            ("1W6+0,3×MB+LvL", "1W6+10"),
            ("1W6 + 0,3MB + LvL", "1W6+10"),
            ("2W4+0,5LvL", "2W4+3"),
            ("4W8+LVL Feuerschaden", "4W8+5 Feuerschaden"),
            ("LVL+2W8", "2W8+5"),
            ("1W8+4", "1W8+4"),
            ("2W6-1", "2W6−1"),
            ("7", "7"),
            ("2*LVL", "10"),
        ] {
            assert_eq!(mit(text).as_deref(), Some(soll), "{text}");
        }
    }

    #[test]
    fn was_keine_rechnung_ist_wird_nicht_angefasst() {
        for text in ["", "1W8/2W8", "je nach Waffe", "4 Feuer", "+", "1W6+"] {
            assert!(mit(text).is_none() || !lies(text).unwrap().rechnet(), "{text}: {:?}", mit(text));
        }
        assert!(!lies("3W4+4 Klingenschaden (x3)").unwrap().rechnet());
    }
}
