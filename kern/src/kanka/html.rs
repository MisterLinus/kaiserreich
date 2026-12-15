//! Einfache Zerlegung des Kanka-Textes: HTML-Marken und Kanka-Verweise.
//!
//! Das ist kein vollständiger HTML-Leser. Er reicht, um zu zählen, welche
//! Marken, Attribute und Verweise vorkommen.

/// Eine HTML-Marke wie `<span style="color: red">` oder `</p>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marke {
    pub name: String,
    pub schliessend: bool,
    pub attribute: Vec<(String, String)>,
}

impl Marke {
    pub fn attribut(&self, name: &str) -> Option<&str> {
        self.attribute.iter().find(|(n, _)| n == name).map(|(_, w)| w.as_str())
    }
}

/// Alle Marken eines Textes, in ihrer Reihenfolge. Kommentare entfallen.
pub fn marken(html: &str) -> Vec<Marke> {
    let mut aus = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        // Ein „<“ im Fließtext, etwa „3 < 4“, ist keine Marke.
        if !rest.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!') {
            continue;
        }
        if let Some(nach) = rest.strip_prefix("!--") {
            rest = nach.find("-->").map(|e| &nach[e + 3..]).unwrap_or("");
            continue;
        }
        // Bis zum schließenden „>“, Anführungszeichen beachten.
        let mut ende = None;
        let mut zeichen: Option<char> = None;
        for (i, c) in rest.char_indices() {
            match (zeichen, c) {
                (None, '"' | '\'') => zeichen = Some(c),
                (Some(z), c) if c == z => zeichen = None,
                (None, '>') => {
                    ende = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let Some(ende) = ende else { break };
        let inhalt = &rest[..ende];
        rest = &rest[ende + 1..];
        if let Some(marke) = lies_marke(inhalt) {
            aus.push(marke);
        }
    }
    aus
}

fn lies_marke(inhalt: &str) -> Option<Marke> {
    let inhalt = inhalt.trim().trim_end_matches('/');
    let (schliessend, inhalt) = match inhalt.strip_prefix('/') {
        Some(r) => (true, r.trim_start()),
        None => (false, inhalt),
    };
    let name_ende = inhalt.find(|c: char| c.is_whitespace()).unwrap_or(inhalt.len());
    let name = inhalt[..name_ende].to_ascii_lowercase();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut attribute = Vec::new();
    let mut rest = inhalt[name_ende..].trim_start();
    while !rest.is_empty() {
        let n_ende = rest.find(|c: char| c.is_whitespace() || c == '=').unwrap_or(rest.len());
        let attr = rest[..n_ende].to_ascii_lowercase();
        rest = rest[n_ende..].trim_start();
        let mut wert = String::new();
        if let Some(r) = rest.strip_prefix('=') {
            let r = r.trim_start();
            if let Some(q) = r.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let r = &r[1..];
                let e = r.find(q).unwrap_or(r.len());
                wert = r[..e].to_string();
                rest = r.get(e + 1..).unwrap_or("").trim_start();
            } else {
                let e = r.find(char::is_whitespace).unwrap_or(r.len());
                wert = r[..e].to_string();
                rest = r[e..].trim_start();
            }
        }
        if !attr.is_empty() {
            attribute.push((attr, wert));
        }
    }
    Some(Marke { name, schliessend, attribute })
}

/// Die Namen der Eigenschaften in einem `style`-Attribut, etwa `color`.
pub fn stil_eigenschaften(stil: &str) -> Vec<String> {
    stil.split(';')
        .filter_map(|teil| teil.split_once(':'))
        .map(|(name, _)| name.trim().to_ascii_lowercase())
        .filter(|n| !n.is_empty())
        .collect()
}

/// Ein Kanka-Verweis wie `[character:123]` oder `[location:45|Anzeigetext]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verweis {
    /// Der Name vor dem Doppelpunkt, etwa `character`.
    pub art: String,
    pub id: u64,
    /// Der Text hinter dem senkrechten Strich, falls es einen gibt.
    pub anzeige: Option<String>,
}

/// Alle Kanka-Verweise eines Textes, in ihrer Reihenfolge.
pub fn verweise(text: &str) -> Vec<Verweis> {
    let mut aus = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        rest = &rest[start + 1..];
        let Some(ende) = rest.find(']') else { break };
        let inhalt = &rest[..ende];
        let Some((art, nach)) = inhalt.split_once(':') else { continue };
        if art.is_empty() || !art.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            continue;
        }
        let (nummer, anzeige) = match nach.split_once('|') {
            Some((n, a)) => (n, Some(a.to_string())),
            None => (nach, None),
        };
        if let Ok(id) = nummer.trim().parse::<u64>() {
            aus.push(Verweis { art: art.to_string(), id, anzeige });
            rest = &rest[ende + 1..];
        }
    }
    aus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zerlegt_marken_mit_attributen() {
        let m = marken(r#"<p dir="ltr">Text <span style="color: red; font-size: 12px">rot</span><br/><!-- weg --> <a href='https://x.y/?a=1>2'>x</a> 3 < 4</p>"#);
        let namen: Vec<String> = m.iter().map(|m| format!("{}{}", if m.schliessend { "/" } else { "" }, m.name)).collect();
        assert_eq!(namen, ["p", "span", "/span", "br", "a", "/a", "/p"]);
        assert_eq!(m[0].attribut("dir"), Some("ltr"));
        assert_eq!(stil_eigenschaften(m[1].attribut("style").unwrap()), ["color", "font-size"]);
        assert_eq!(m[4].attribut("href"), Some("https://x.y/?a=1>2"));
    }

    #[test]
    fn findet_kanka_verweise() {
        let v = verweise("Im [location:12|Hafen von Aster] wohnt [character:7]. [Fußnote] [race:x] [Tag:3] [event:5|]");
        assert_eq!(
            v,
            [
                Verweis { art: "location".into(), id: 12, anzeige: Some("Hafen von Aster".into()) },
                Verweis { art: "character".into(), id: 7, anzeige: None },
                Verweis { art: "event".into(), id: 5, anzeige: Some(String::new()) },
            ]
        );
    }
}
