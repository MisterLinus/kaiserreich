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

use std::borrow::Cow;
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
/// Eine Zeile wie „```Code``` und Text“ ist keiner: Dort endet der Code schon
/// in derselben Zeile.
pub(crate) fn zaun_auf(zeile: &str) -> Option<(char, usize)> {
    let einzug = zeile.len() - zeile.trim_start_matches(' ').len();
    if einzug > 3 {
        return None;
    }
    let rest = &zeile[einzug..];
    let zeichen = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let laenge = rest.chars().take_while(|c| *c == zeichen).count();
    if zeichen == '`' && rest[laenge..].contains('`') {
        return None;
    }
    (laenge >= 3).then_some((zeichen, laenge))
}

fn zaun_zu(zeile: &str, zeichen: char, laenge: usize) -> bool {
    let rest = zeile.trim();
    rest.chars().all(|c| c == zeichen) && rest.chars().count() >= laenge
}

/// Bleibt in einem Absatz ein Codeblock offen, kommt seine schließende Zeile
/// dazu. In der Datei reicht er so nie über den eigenen Absatz hinaus.
pub fn schliesse_zaun(text: &str) -> Cow<'_, str> {
    let mut zaun: Option<(char, usize)> = None;
    for zeile in text.lines() {
        zaun = match zaun {
            Some((zeichen, laenge)) if zaun_zu(zeile, zeichen, laenge) => None,
            None => zaun_auf(zeile),
            offen => offen,
        };
    }
    match zaun {
        Some((zeichen, laenge)) => Cow::Owned(format!("{}\n{}", text.trim_end_matches('\n'), zeichen.to_string().repeat(laenge))),
        None => Cow::Borrowed(text),
    }
}

/// Zerlegt Markdown in Absätze. Leerzeilen trennen, außer in Codeblöcken.
pub fn zerlege(text: &str) -> Vec<Absatz> {
    zerlege_mit(text, &|_| false)
}

/// Wie [`zerlege`]; `bekannt` sagt, ob der Kopf etwas zu einer Absatz-ID weiß.
///
/// Ein Codeblock ohne schließende Zeile endet vor der nächsten ID-Zeile.
/// Dasselbe gilt, wenn die nächste passende Zeile erst hinter einem Absatz
/// steht, den der Kopf kennt: Dann gehört sie zu einem späteren Codeblock.
/// Sonst bleibt eine ID-Zeile in einem geschlossenen Codeblock Text.
pub fn zerlege_mit(text: &str, bekannt: &dyn Fn(&AbsatzId) -> bool) -> Vec<Absatz> {
    let alle: Vec<&str> = text.lines().collect();
    let mut absaetze = Vec::new();
    let mut vergeben = BTreeSet::new();
    let mut zeilen: Vec<&str> = Vec::new();

    let mut schliesse_ab = |zeilen: &mut Vec<&str>| {
        while zeilen.last().is_some_and(|z| z.trim().is_empty()) {
            zeilen.pop();
        }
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

    let mut i = 0;
    while i < alle.len() {
        if alle[i].trim().is_empty() {
            schliesse_ab(&mut zeilen);
            i += 1;
        } else if let Some((zeichen, laenge)) = zaun_auf(alle[i]) {
            let (ende, offen) = blockende(&alle, i, zeichen, laenge, bekannt);
            zeilen.extend(&alle[i..ende]);
            if offen {
                schliesse_ab(&mut zeilen);
            }
            i = ende;
        } else {
            zeilen.push(alle[i]);
            i += 1;
        }
    }
    schliesse_ab(&mut zeilen);
    absaetze
}

/// Die erste Zeile hinter dem Codeblock, der in Zeile `auf` beginnt, und ob
/// ihm die schließende Zeile fehlt.
fn blockende(alle: &[&str], auf: usize, zeichen: char, laenge: usize, bekannt: &dyn Fn(&AbsatzId) -> bool) -> (usize, bool) {
    let zu = (auf + 1..alle.len()).find(|j| zaun_zu(alle[*j], zeichen, laenge));
    let bis = zu.unwrap_or(alle.len());
    // Eine ID, die auch außerhalb steht, ist im Block nur zitiert.
    let ausserhalb = |id: &AbsatzId| alle[..auf].iter().chain(&alle[bis..]).any(|z| lies_marke(z).as_ref() == Some(id));
    let marke = (auf + 1..bis).find(|j| lies_marke(alle[*j]).is_some_and(|id| zu.is_none() || bekannt(&id) && !ausserhalb(&id)));
    match (marke, zu) {
        (Some(m), _) => (m, true),
        (None, Some(z)) => (z + 1, false),
        (None, None) => (alle.len(), true),
    }
}

/// Setzt Absätze wieder zu Markdown zusammen.
pub fn fuege_zusammen(absaetze: &[Absatz]) -> String {
    absaetze
        .iter()
        .map(|a| match &a.id {
            Some(id) => format!("{}\n{}", marke(id), schliesse_zaun(&a.text)),
            None => schliesse_zaun(&a.text).into_owned(),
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
    fn offener_codeblock_endet_vor_dem_naechsten_absatz() {
        // Ohne jede schließende Zeile.
        let a = zerlege("<!--^aaaa11-->\nText\n```\ncode\n\nmehr code\n\n<!--^bbbb22-->\nDanach.");
        assert_eq!(a.len(), 2);
        assert_eq!(a[0], Absatz { id: id("aaaa11"), text: "Text\n```\ncode\n\nmehr code".into() });
        assert_eq!(a[1], Absatz { id: id("bbbb22"), text: "Danach.".into() });

        // Die nächste passende Zeile gehört zu einem späteren Codeblock.
        let text = "<!--^aaaa11-->\n```\ncode\n\n<!--^bbbb22-->\nMitte.\n\n<!--^cccc33-->\n```\nzwei\n```\n\n<!--^dddd44-->\nEnde.";
        let kopf = |i: &AbsatzId| ["bbbb22", "dddd44"].contains(&i.als_str());
        let a = zerlege_mit(text, &kopf);
        assert_eq!(a.iter().map(|x| x.id.clone()).collect::<Vec<_>>(), [id("aaaa11"), id("bbbb22"), id("cccc33"), id("dddd44")]);
        assert_eq!(a[2].text, "```\nzwei\n```");

        // Beim Schreiben kommt die schließende Zeile dazu; dann ist es auch
        // ohne den Kopf eindeutig.
        let neu = fuege_zusammen(&a);
        assert_eq!(zerlege(&neu).len(), 4, "{neu}");
        assert_eq!(fuege_zusammen(&zerlege(&neu)), neu);
    }

    #[test]
    fn code_in_einer_zeile_beginnt_keinen_codeblock() {
        let a = zerlege("<!--^aaaa11-->\n```Code``` und Text\n\n<!--^bbbb22-->\nDanach.");
        assert_eq!(a.len(), 2);
        assert_eq!(schliesse_zaun("```Code``` und Text"), "```Code``` und Text");
        assert_eq!(schliesse_zaun("~~~~\na\n~~~"), "~~~~\na\n~~~\n~~~~");
        assert_eq!(schliesse_zaun("```\na\n```"), "```\na\n```");
    }

    #[test]
    fn zitierte_id_im_geschlossenen_codeblock_bleibt_text() {
        // Der Kopf kennt die ID, sie steht aber auch an ihrem eigenen Absatz.
        let text = "<!--^aaaa11-->\n```\nso:\n\n<!--^bbbb22-->\nx\n```\n\n<!--^bbbb22-->\nEcht.";
        let a = zerlege_mit(text, &|_| true);
        assert_eq!(a.len(), 2);
        assert_eq!(a[1], Absatz { id: id("bbbb22"), text: "Echt.".into() });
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
