//! Der Textteil eines Artikels: Markdown, zerlegt in Absätze mit festen IDs.
//!
//! Ein Absatz ist ein Block ohne Leerzeile: ein Textabsatz, eine Überschrift,
//! eine Liste, eine Tabelle oder ein Codeblock. Seine ID steht unsichtbar in
//! einer eigenen Zeile direkt davor:
//!
//! ```text
//! <!--^k3x9ab-->
//! Abel Vollach wurde im Jahr 1186 geboren.
//! ```
//!
//! Das ist ein gewöhnlicher Markdown-Kommentar. Jedes andere Programm zeigt
//! ihn nicht an, der Text bleibt also überall lesbar.

use std::collections::BTreeSet;

use crate::kennung::AbsatzId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Absatz {
    /// Fehlt bei Text, der außerhalb der App entstanden ist, bis zum
    /// nächsten Speichern.
    pub id: Option<AbsatzId>,
    pub text: String,
}

impl Absatz {
    pub fn neu(text: impl Into<String>) -> Self {
        Self { id: Some(AbsatzId::neu()), text: text.into() }
    }
}

fn marke(id: &AbsatzId) -> String {
    format!("<!--^{id}-->")
}

fn lies_marke(zeile: &str) -> Option<AbsatzId> {
    let innen = zeile.trim().strip_prefix("<!--")?.strip_suffix("-->")?.trim();
    AbsatzId::parse(innen.strip_prefix('^')?).ok()
}

/// Beginnt hier ein Codeblock mit ``` oder ~~~? Liefert Zeichen und Länge.
fn zaun_auf(zeile: &str) -> Option<(char, usize)> {
    let einzug = zeile.len() - zeile.trim_start_matches(' ').len();
    if einzug > 3 {
        return None;
    }
    let rest = &zeile[einzug..];
    let zeichen = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let laenge = rest.chars().take_while(|c| *c == zeichen).count();
    (laenge >= 3).then_some((zeichen, laenge))
}

fn zaun_zu(zeile: &str, zeichen: char, laenge: usize) -> bool {
    let rest = zeile.trim();
    rest.chars().all(|c| c == zeichen) && rest.chars().count() >= laenge
}

/// Zerlegt Markdown in Absätze. Leerzeilen trennen, außer in Codeblöcken.
pub fn zerlege(text: &str) -> Vec<Absatz> {
    let mut absaetze = Vec::new();
    let mut vergeben = BTreeSet::new();
    let mut zeilen: Vec<&str> = Vec::new();
    let mut zaun: Option<(char, usize)> = None;

    let mut schliesse_ab = |zeilen: &mut Vec<&str>| {
        if zeilen.is_empty() {
            return;
        }
        let mut id = lies_marke(zeilen[0]);
        let inhalt = if id.is_some() { &zeilen[1..] } else { &zeilen[..] };
        if !inhalt.is_empty() {
            // Eine doppelt vorkommende ID gilt nur beim ersten Absatz.
            if id.as_ref().is_some_and(|i| !vergeben.insert(i.clone())) {
                id = None;
            }
            absaetze.push(Absatz { id, text: inhalt.join("\n") });
        }
        zeilen.clear();
    };

    for zeile in text.lines() {
        if let Some((zeichen, laenge)) = zaun {
            zeilen.push(zeile);
            if zaun_zu(zeile, zeichen, laenge) {
                zaun = None;
            }
        } else if zeile.trim().is_empty() {
            schliesse_ab(&mut zeilen);
        } else {
            zaun = zaun_auf(zeile);
            zeilen.push(zeile);
        }
    }
    schliesse_ab(&mut zeilen);
    absaetze
}

/// Setzt Absätze wieder zu Markdown zusammen.
pub fn fuege_zusammen(absaetze: &[Absatz]) -> String {
    absaetze
        .iter()
        .map(|a| match &a.id {
            Some(id) => format!("{}\n{}", marke(id), a.text),
            None => a.text.clone(),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Gibt jedem Absatz ohne ID eine neue. Liefert, wie viele vergeben wurden.
pub fn vergib_ids(absaetze: &mut [Absatz]) -> usize {
    let mut vergeben: BTreeSet<AbsatzId> = absaetze.iter().filter_map(|a| a.id.clone()).collect();
    let mut neu = 0;
    for absatz in absaetze.iter_mut().filter(|a| a.id.is_none()) {
        let id = loop {
            let kandidat = AbsatzId::neu();
            if vergeben.insert(kandidat.clone()) {
                break kandidat;
            }
        };
        absatz.id = Some(id);
        neu += 1;
    }
    neu
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> Option<AbsatzId> {
        Some(AbsatzId::parse(s).unwrap())
    }

    #[test]
    fn absaetze_mit_und_ohne_id() {
        let text = "<!--^aaaa11-->\n## Frühes Leben\n\n<!-- ^bbbb22 -->\nGeboren in Süßwäldchen,\ngrößer als gedacht.\n\n\n\nOhne Kennung.";
        let a = zerlege(text);
        assert_eq!(a.len(), 3);
        assert_eq!(a[0], Absatz { id: id("aaaa11"), text: "## Frühes Leben".into() });
        assert_eq!(a[1], Absatz { id: id("bbbb22"), text: "Geboren in Süßwäldchen,\ngrößer als gedacht.".into() });
        assert_eq!(a[2], Absatz { id: None, text: "Ohne Kennung.".into() });
    }

    #[test]
    fn codeblock_mit_leerzeilen_bleibt_ein_absatz() {
        let text = "<!--^code01-->\n```\nerste\n\n<!--^falsch-->\nzweite\n```\n\nDanach.";
        let a = zerlege(text);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].id, id("code01"));
        assert!(a[0].text.contains("<!--^falsch-->"));
        assert_eq!(a[1].text, "Danach.");

        let tilden = zerlege("~~~~\na\n\n~~~\nb\n~~~~\n\nc");
        assert_eq!(tilden.len(), 2);
    }

    #[test]
    fn tabellen_und_listen_behalten_ihre_id() {
        let text = "<!--^tab001-->\n| Jahr | Ereignis |\n| --- | --- |\n| 1211 | Krieg |\n\n<!--^lst001-->\n- eins\n- zwei\n  - zwei a";
        let a = zerlege(text);
        assert_eq!(a.len(), 2);
        assert!(a[0].text.starts_with("| Jahr"));
        assert!(a[1].text.ends_with("  - zwei a"));
        assert_eq!(fuege_zusammen(&a), text);
    }

    #[test]
    fn windows_zeilenenden_und_harte_umbrueche() {
        let a = zerlege("<!--^aaaa11-->\r\nErste Zeile  \r\nzweite\r\n\r\nDritte\r\n");
        assert_eq!(a[0].text, "Erste Zeile  \nzweite");
        assert_eq!(a[1].text, "Dritte");
    }

    #[test]
    fn doppelte_und_verwaiste_marken() {
        let a = zerlege("<!--^aaaa11-->\nEins\n\n<!--^aaaa11-->\nZwei\n\n<!--^cccc33-->\n\nDrei");
        assert_eq!(a.iter().map(|x| x.id.clone()).collect::<Vec<_>>(), [id("aaaa11"), None, None]);
        assert_eq!(a[2].text, "Drei");
    }

    #[test]
    fn ids_nachtragen() {
        let mut a = zerlege("<!--^aaaa11-->\nEins\n\nZwei\n\nDrei");
        assert_eq!(vergib_ids(&mut a), 2);
        assert_eq!(a[0].id, id("aaaa11"));
        let alle: BTreeSet<_> = a.iter().map(|x| x.id.clone().unwrap()).collect();
        assert_eq!(alle.len(), 3);
        assert_eq!(vergib_ids(&mut a), 0);
        assert_eq!(zerlege(&fuege_zusammen(&a)), a, "Speichern und Lesen ergibt dasselbe");
    }

    #[test]
    fn leerer_text() {
        assert!(zerlege("").is_empty());
        assert!(zerlege("\n\n  \n").is_empty());
        assert_eq!(fuege_zusammen(&[]), "");
    }
}
