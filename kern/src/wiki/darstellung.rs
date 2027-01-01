//! Macht aus dem Markdown eines Absatzes sicheres HTML für die Leseansicht.
//!
//! Es gilt nur der Teil von Markdown, den die App selbst schreibt:
//! Überschriften, Fett, Kursiv, Durchgestrichen, Code, Listen, Zitate,
//! Tabellen, Trennlinien, Zeilenumbrüche und Verweise. Eigenes HTML im Text
//! wird nie ausgeführt, sondern als Text gezeigt. Verweise auf Artikel
//! (`[Text](artikel:kennung)`) werden zu Links mit `data-artikel`; ob das
//! Ziel existiert, entscheidet der Aufrufer.

use std::collections::HashMap;

/// Merkt im Inneren eines Absatzes, wo ein Zeilenumbruch hingehört.
const UMBRUCH: char = '\u{E000}';

/// Was über das Ziel eines Verweises bekannt ist.
pub struct Ziel {
    pub titel: String,
    /// Der Artikel liegt im Papierkorb.
    pub geloescht: bool,
}

/// Ein Eintrag im Inhaltsverzeichnis.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Ueberschrift {
    pub ebene: u8,
    pub text: String,
    pub anker: String,
}

/// Wandelt die Absätze eines Artikels um. Merkt sich die vergebenen Anker,
/// damit gleiche Überschriften verschiedene Sprungziele bekommen.
pub struct Darsteller<'a> {
    ziel: &'a dyn Fn(&str) -> Option<Ziel>,
    anker: HashMap<String, usize>,
    /// Überschriften mitten in einem Block, etwa im Fließtext.
    pub darin: Vec<Ueberschrift>,
}

impl<'a> Darsteller<'a> {
    pub fn neu(ziel: &'a dyn Fn(&str) -> Option<Ziel>) -> Self {
        Self { ziel, anker: HashMap::new(), darin: Vec::new() }
    }

    /// Ein Absatz als HTML, dazu seine Überschrift, wenn er eine ist.
    pub fn absatz(&mut self, text: &str) -> (String, Option<Ueberschrift>) {
        let zeilen: Vec<&str> = text.lines().collect();
        let erste = zeilen.first().map(|z| z.trim_end()).unwrap_or("");
        if zeilen.len() == 1
            && let Some((ebene, inhalt)) = ueberschrift(erste)
        {
            let anker = self.anker_fuer(&klartext(inhalt));
            let html = format!("<h{ebene} id=\"{anker}\">{}</h{ebene}>", self.inline(inhalt));
            return (html, Some(Ueberschrift { ebene, text: klartext(inhalt), anker }));
        }
        (self.bloecke(&zeilen), None)
    }

    fn anker_fuer(&mut self, text: &str) -> String {
        let mut basis: String = text
            .to_lowercase()
            .chars()
            .map(|c| match c {
                'ä' => "ae".to_string(),
                'ö' => "oe".to_string(),
                'ü' => "ue".to_string(),
                'ß' => "ss".to_string(),
                c if c.is_ascii_alphanumeric() => c.to_string(),
                _ => "-".to_string(),
            })
            .collect::<String>()
            .split('-')
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        if basis.is_empty() {
            basis = "abschnitt".into();
        }
        let basis = format!("a-{basis}");
        let zahl = self.anker.entry(basis.clone()).or_insert(0);
        *zahl += 1;
        if *zahl == 1 { basis } else { format!("{basis}-{zahl}") }
    }

    /// Mehrere Zeilen, die zusammen einen oder mehrere Blöcke bilden.
    fn bloecke(&mut self, zeilen: &[&str]) -> String {
        let mut aus = String::new();
        let mut i = 0;
        while i < zeilen.len() {
            let zeile = zeilen[i];
            let roh = zeile.trim();
            if roh.is_empty() {
                i += 1;
                continue;
            }
            if let Some(zaun) = zaun(roh) {
                let mut code = Vec::new();
                i += 1;
                while i < zeilen.len() && !zeilen[i].trim().starts_with(zaun) {
                    code.push(zeilen[i]);
                    i += 1;
                }
                i += 1;
                aus.push_str(&format!("<pre><code>{}</code></pre>", esc(&code.join("\n"))));
                continue;
            }
            if ist_linie(roh) {
                aus.push_str("<hr>");
                i += 1;
                continue;
            }
            if let Some((ebene, inhalt)) = ueberschrift(roh) {
                let anker = self.anker_fuer(&klartext(inhalt));
                aus.push_str(&format!("<h{ebene} id=\"{anker}\">{}</h{ebene}>", self.inline(inhalt)));
                self.darin.push(Ueberschrift { ebene, text: klartext(inhalt), anker });
                i += 1;
                continue;
            }
            if roh.starts_with('>') {
                let mut innen = Vec::new();
                while i < zeilen.len() && zeilen[i].trim_start().starts_with('>') {
                    let z = zeilen[i].trim_start()[1..].strip_prefix(' ').unwrap_or(&zeilen[i].trim_start()[1..]);
                    innen.push(z);
                    i += 1;
                }
                let innen: Vec<String> = innen.iter().map(|s| s.to_string()).collect();
                let refs: Vec<&str> = innen.iter().map(String::as_str).collect();
                aus.push_str(&format!("<blockquote>{}</blockquote>", self.bloecke(&refs)));
                continue;
            }
            if roh.starts_with('|') && zeilen.get(i + 1).is_some_and(|z| ist_trenner(z.trim())) {
                let mut tabelle = vec![roh];
                i += 2;
                while i < zeilen.len() && zeilen[i].trim().starts_with('|') {
                    tabelle.push(zeilen[i].trim());
                    i += 1;
                }
                aus.push_str(&self.tabelle(&tabelle));
                continue;
            }
            if marke(zeile).is_some() {
                let anfang = i;
                i += 1;
                while i < zeilen.len() && !zeilen[i].trim().is_empty() && (marke(zeilen[i]).is_some() || einzug(zeilen[i]) > 0) {
                    i += 1;
                }
                aus.push_str(&self.liste(&zeilen[anfang..i]));
                continue;
            }
            // Mittige Zeilen (0.5.8): Aufeinanderfolgende bilden einen Absatz,
            // jede bleibt eine eigene Zeile.
            if mittig(roh).is_some() {
                let mut text = Vec::new();
                while let Some(t) = zeilen.get(i).and_then(|z| mittig(z.trim())) {
                    text.push(format!("{}\\", t.trim_end_matches('\\')));
                    i += 1;
                }
                let refs: Vec<&str> = text.iter().map(String::as_str).collect();
                aus.push_str(&format!("<p class=\"mittig\">{}</p>", self.zeilen(&refs)));
                continue;
            }
            // Ein Textabsatz läuft bis zur nächsten Leerzeile oder bis ein anderer Block beginnt.
            let mut text: Vec<&str> = Vec::new();
            while i < zeilen.len() {
                let z = zeilen[i].trim();
                if z.is_empty() || (!text.is_empty() && (ist_linie(z) || ueberschrift(z).is_some() || z.starts_with('>') || mittig(z).is_some() || marke(zeilen[i]).is_some())) {
                    break;
                }
                // Im Fließtext endet die Zeile davor mit `\`: Dann beginnt hier
                // eine Tabelle oder ein Codeblock auch ohne Leerzeile.
                if text.last().is_some_and(|v| v.ends_with('\\')) && (zaun(z).is_some() || z.starts_with('|') && zeilen.get(i + 1).is_some_and(|n| ist_trenner(n.trim()))) {
                    break;
                }
                text.push(zeilen[i]);
                i += 1;
            }
            aus.push_str(&format!("<p>{}</p>", self.zeilen(&text)));
        }
        aus
    }

    /// Zeilen eines Absatzes: `\` oder zwei Leerzeichen am Ende brechen um.
    fn zeilen(&mut self, zeilen: &[&str]) -> String {
        // Hervorhebungen dürfen über mehrere Zeilen reichen, darum wird der
        // ganze Absatz auf einmal umgewandelt; ein Zeichen merkt die Umbrüche.
        let mut ganz = String::new();
        for (n, z) in zeilen.iter().enumerate() {
            let umbruch = z.ends_with('\\') && !z.ends_with("\\\\") || z.ends_with("  ");
            let inhalt = if z.ends_with('\\') && umbruch { &z[..z.len() - 1] } else { z };
            ganz.push_str(&inhalt.trim().replace(UMBRUCH, "\u{FFFD}"));
            if n + 1 < zeilen.len() {
                if umbruch {
                    ganz.push(UMBRUCH);
                }
                ganz.push('\n');
            }
        }
        self.inline(&ganz).replace(&format!("{UMBRUCH}\n"), "<br>")
    }

    fn tabelle(&mut self, zeilen: &[&str]) -> String {
        let mut aus = String::from("<div class=\"tabelle\"><table>");
        for (n, z) in zeilen.iter().enumerate() {
            let zellen = zellen(z);
            let (tag, offen) = if n == 0 { ("th", "<thead><tr>") } else { ("td", "<tr>") };
            if n == 1 {
                aus.push_str("<tbody>");
            }
            aus.push_str(offen);
            for zelle in zellen {
                aus.push_str(&format!("<{tag}>{}</{tag}>", self.inline(zelle.trim())));
            }
            aus.push_str(if n == 0 { "</tr></thead>" } else { "</tr>" });
        }
        if zeilen.len() > 1 {
            aus.push_str("</tbody>");
        }
        aus.push_str("</table></div>");
        aus
    }

    /// Eine Liste, auch verschachtelt. Unterpunkte sind tiefer eingerückt.
    fn liste(&mut self, zeilen: &[&str]) -> String {
        // Punkte mit Einzug, Art und Text; Folgezeilen hängen am Punkt davor.
        let mut punkte: Vec<(usize, bool, Option<u32>, Vec<String>)> = Vec::new();
        for z in zeilen {
            match marke(z) {
                Some((einzug, geordnet, nummer, rest)) => punkte.push((einzug, geordnet, nummer, vec![rest.to_string()])),
                None => {
                    if let Some(p) = punkte.last_mut() {
                        p.3.push(z.trim().to_string());
                    }
                }
            }
        }
        let mut pos = 0;
        self.liste_ab(&punkte, &mut pos, 0)
    }

    fn liste_ab(&mut self, punkte: &[(usize, bool, Option<u32>, Vec<String>)], pos: &mut usize, mindest: usize) -> String {
        let Some(erster) = punkte.get(*pos) else {
            return String::new();
        };
        let ebene = erster.0;
        let geordnet = erster.1;
        let mut aus = match (geordnet, erster.2) {
            (true, Some(n)) if n != 1 => format!("<ol start=\"{n}\">"),
            (true, _) => "<ol>".to_string(),
            _ => "<ul>".to_string(),
        };
        while let Some(p) = punkte.get(*pos) {
            if p.0 < ebene || p.0 < mindest {
                break;
            }
            if p.0 > ebene {
                // Tiefer eingerückt ohne Elternpunkt davor: gehört zum vorigen Punkt.
                let unter = self.liste_ab(punkte, pos, ebene + 1);
                aus.push_str(&unter);
                continue;
            }
            *pos += 1;
            let refs: Vec<&str> = p.3.iter().map(String::as_str).collect();
            aus.push_str("<li>");
            aus.push_str(&self.zeilen(&refs));
            if punkte.get(*pos).is_some_and(|n| n.0 > ebene) {
                let unter = self.liste_ab(punkte, pos, ebene + 1);
                aus.push_str(&unter);
            }
            aus.push_str("</li>");
        }
        aus.push_str(if geordnet { "</ol>" } else { "</ul>" });
        aus
    }

    /// Hervorhebungen, Code und Verweise innerhalb einer Zeile.
    pub fn inline(&mut self, text: &str) -> String {
        let z: Vec<char> = text.chars().collect();
        let mut aus = String::new();
        let mut i = 0;
        while i < z.len() {
            let c = z[i];
            if c == '\\' && i + 1 < z.len() && z[i + 1].is_ascii_punctuation() {
                aus.push_str(&esc(&z[i + 1].to_string()));
                i += 2;
                continue;
            }
            // Mehrere ` hintereinander enden erst bei ebenso vielen.
            let striche = z[i..].iter().take_while(|c| **c == '`').count();
            if striche > 1
                && let Some(ende) = (i + striche..z.len()).find(|j| z[*j] == '`' && z[j - 1] != '`' && z[*j..].iter().take_while(|c| **c == '`').count() == striche)
            {
                aus.push_str(&format!("<code>{}</code>", esc(z[i + striche..ende].iter().collect::<String>().trim())));
                i = ende + striche;
                continue;
            }
            if c == '`'
                && let Some(ende) = finde(&z, i + 1, &['`'])
            {
                aus.push_str(&format!("<code>{}</code>", esc(&z[i + 1..ende].iter().collect::<String>())));
                i = ende + 1;
                continue;
            }
            if c == '!'
                && z.get(i + 1) == Some(&'[')
                && let Some((text_ende, ziel, ende)) = link(&z, i + 1)
            {
                let alt: String = z[i + 2..text_ende].iter().collect();
                aus.push_str(&format!("<img class=\"bild\" data-medien=\"{}\" alt=\"{}\">", esc(&ziel), esc(&klartext(&alt))));
                i = ende;
                continue;
            }
            if c == '['
                && let Some((text_ende, ziel, ende)) = link(&z, i)
            {
                let innen: String = z[i + 1..text_ende].iter().collect();
                let innen_html = self.inline(&innen);
                aus.push_str(&self.verweis(&ziel, &innen_html));
                i = ende;
                continue;
            }
            if let Some((tag, laenge, ende)) = hervorhebung(&z, i) {
                let innen: String = z[i + laenge..ende].iter().collect();
                let html = self.inline(&innen);
                if tag == "***" {
                    aus.push_str(&format!("<strong><em>{html}</em></strong>"));
                } else {
                    aus.push_str(&format!("<{tag}>{html}</{tag}>"));
                }
                i = ende + laenge;
                continue;
            }
            aus.push_str(&esc(&c.to_string()));
            i += 1;
        }
        aus
    }

    fn verweis(&self, ziel: &str, innen: &str) -> String {
        // Vorschläge der Auto-Verlinkung im Editor: markiert, noch kein Verweis.
        if let Some(nr) = ziel.strip_prefix("vorschlag:").filter(|n| n.chars().all(|c| c.is_ascii_digit())) {
            return format!("<span class=\"vorschlag\" data-vorschlag=\"{nr}\">{innen}</span>");
        }
        if let Some(kennung) = ziel.strip_prefix("artikel:") {
            let kennung = esc(kennung.trim());
            return match (self.ziel)(&kennung) {
                Some(z) if z.geloescht => format!("<a class=\"verweis fehlt im-papierkorb\" href=\"#\" data-artikel=\"{kennung}\" title=\"„{}“ liegt im Papierkorb\">{innen}</a>", esc(&z.titel)),
                Some(z) => format!("<a class=\"verweis\" href=\"#\" data-artikel=\"{kennung}\" title=\"{}\">{innen}</a>", esc(&z.titel)),
                None => format!("<a class=\"verweis fehlt\" href=\"#\" data-artikel=\"{kennung}\">{innen}</a>"),
            };
        }
        let klein = ziel.to_ascii_lowercase();
        if klein.starts_with("https://") || klein.starts_with("http://") || klein.starts_with("mailto:") {
            return format!("<a class=\"extern\" href=\"{}\" data-extern=\"1\" rel=\"noopener noreferrer\">{innen}</a>", esc(ziel));
        }
        innen.to_string()
    }
}

/// Beginnt an Stelle `i` eine Hervorhebung mit passendem Ende? Liefert
/// das HTML-Element, die Länge der Marke und die Stelle des Endes.
fn hervorhebung(z: &[char], i: usize) -> Option<(&'static str, usize, usize)> {
    // Wird für jedes Zeichen gefragt, deshalb zuerst das Billigste.
    if !matches!(z[i], '*' | '_' | '~') {
        return None;
    }
    for (marke, tag) in [("***", "***"), ("**", "strong"), ("__", "strong"), ("~~", "del"), ("*", "em"), ("_", "em")] {
        let m: Vec<char> = marke.chars().collect();
        if !z[i..].starts_with(&m) {
            continue;
        }
        let davor = if i == 0 { ' ' } else { z[i - 1] };
        // „_“ mitten im Wort ist kein Kursiv.
        if m[0] == '_' && davor.is_alphanumeric() {
            return None;
        }
        // Ein einzelnes „*“ vor einem zweiten gehört zu „**“.
        if m.len() == 1 && z.get(i + 1) == Some(&m[0]) {
            continue;
        }
        if z.get(i + m.len()).is_none_or(|n| n.is_whitespace()) {
            return None;
        }
        if let Some(ende) = schliesser(z, i + m.len(), &m) {
            return Some((tag, m.len(), ende));
        }
    }
    None
}

/// Der Text einer mittigen Zeile `-> Text <-`, sonst nichts (0.5.8).
pub fn mittig(zeile: &str) -> Option<&str> {
    let innen = zeile.trim().strip_prefix("->")?.strip_suffix("<-")?;
    (innen.starts_with(' ') && innen.ends_with(' ') && !innen.trim().is_empty()).then(|| innen.trim())
}

/// Der Text ohne die Zeichen für mittige Zeilen.
pub fn ohne_mitte(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains("<-") {
        return text.into();
    }
    text.split('\n').map(|z| mittig(z).unwrap_or(z)).collect::<Vec<_>>().join("\n").into()
}

/// Klartext einer Zeile: ohne Markdown-Zeichen, für Anker und Inhaltsverzeichnis.
pub fn klartext(text: &str) -> String {
    let z: Vec<char> = ohne_mitte(text).chars().collect();
    let mut aus = String::new();
    let mut i = 0;
    while i < z.len() {
        let c = z[i];
        if c == '\\' && i + 1 < z.len() && z[i + 1].is_ascii_punctuation() {
            aus.push(z[i + 1]);
            i += 2;
            continue;
        }
        // Ein `\` am Zeilenende ist ein Umbruch, kein Zeichen.
        if c == '\\' && z.get(i + 1) == Some(&'\n') {
            i += 1;
            continue;
        }
        if c == '['
            && let Some((text_ende, _, ende)) = link(&z, i)
        {
            aus.push_str(&klartext(&z[i + 1..text_ende].iter().collect::<String>()));
            i = ende;
            continue;
        }
        if matches!(c, '*' | '_' | '~' | '`') {
            i += 1;
            continue;
        }
        aus.push(c);
        i += 1;
    }
    aus.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn ueberschrift(zeile: &str) -> Option<(u8, &str)> {
    let rauten = zeile.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&rauten) {
        return None;
    }
    let rest = &zeile[rauten..];
    if !rest.starts_with(' ') && !rest.is_empty() {
        return None;
    }
    Some((rauten as u8, rest.trim().trim_end_matches('#').trim()))
}

fn ist_linie(zeile: &str) -> bool {
    let ohne: String = zeile.chars().filter(|c| !c.is_whitespace()).collect();
    ohne.len() >= 3 && (ohne.chars().all(|c| c == '-') || ohne.chars().all(|c| c == '*') || ohne.chars().all(|c| c == '_'))
}

fn zaun(zeile: &str) -> Option<&'static str> {
    if zeile.starts_with("```") {
        // „```Code``` und Text“ ist Code in der Zeile, kein Codeblock.
        crate::artikel::text::zaun_auf(zeile).map(|_| "```")
    } else if zeile.starts_with("~~~") {
        Some("~~~")
    } else {
        None
    }
}

fn ist_trenner(zeile: &str) -> bool {
    zeile.starts_with('|') && zeile.contains('-') && zeile.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Zerlegt `| a | b \| c |` in seine Zellen. `\|` gehört in die Zelle.
fn zellen(zeile: &str) -> Vec<String> {
    let innen = zeile.trim().strip_prefix('|').unwrap_or(zeile.trim());
    let innen = innen.strip_suffix('|').filter(|r| !r.ends_with('\\')).unwrap_or(innen);
    let mut aus = vec![String::new()];
    let mut z = innen.chars().peekable();
    while let Some(c) = z.next() {
        if c == '\\' && z.peek() == Some(&'|') {
            aus.last_mut().unwrap().push_str("\\|");
            z.next();
        } else if c == '|' {
            aus.push(String::new());
        } else {
            aus.last_mut().unwrap().push(c);
        }
    }
    aus
}

fn einzug(zeile: &str) -> usize {
    zeile.len() - zeile.trim_start_matches(' ').len()
}

/// Ein Listenpunkt: Einzug, geordnet, Nummer und der Text danach.
fn marke(zeile: &str) -> Option<(usize, bool, Option<u32>, &str)> {
    let einzug = einzug(zeile);
    let rest = &zeile[einzug..];
    for m in ["- ", "* ", "+ "] {
        if let Some(text) = rest.strip_prefix(m) {
            return Some((einzug, false, None, text));
        }
    }
    let ziffern = rest.chars().take_while(char::is_ascii_digit).count();
    if (1..=9).contains(&ziffern) {
        let nach = &rest[ziffern..];
        if let Some(text) = nach.strip_prefix(". ").or_else(|| nach.strip_prefix(") ")) {
            return Some((einzug, true, rest[..ziffern].parse().ok(), text));
        }
    }
    None
}

/// Nächste Stelle ab `von`, an der eines der Zeichen steht, ohne `\` davor.
fn finde(z: &[char], von: usize, zeichen: &[char]) -> Option<usize> {
    let mut i = von;
    while i < z.len() {
        if z[i] == '\\' {
            i += 2;
            continue;
        }
        if zeichen.contains(&z[i]) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Die schließende Marke ab `von`. Sie darf nicht direkt nach einem
/// Leerzeichen stehen. Code und Verweise dazwischen werden übersprungen.
fn schliesser(z: &[char], von: usize, m: &[char]) -> Option<usize> {
    let mut i = von;
    while i < z.len() {
        match z[i] {
            '\\' => {
                i += 2;
                continue;
            }
            '`' => {
                i = finde(z, i + 1, &['`']).map_or(i + 1, |e| e + 1);
                continue;
            }
            '[' => {
                if let Some((_, _, ende)) = link(z, i) {
                    i = ende;
                    continue;
                }
            }
            _ => {}
        }
        if i > von && z[i..].starts_with(m) && !z[i - 1].is_whitespace() {
            // Bei „*“ zählt kein „**“ als Ende.
            if m.len() == 1 && (z.get(i + 1) == Some(&m[0]) || (i > 0 && z[i - 1] == m[0])) {
                i += 1;
                continue;
            }
            if m[0] == '_' && z.get(i + m.len()).is_some_and(|n| n.is_alphanumeric()) {
                i += 1;
                continue;
            }
            return Some(i);
        }
        i += 1;
    }
    None
}

/// `[Text](ziel)` ab der öffnenden Klammer: Ende des Textes, Ziel und die
/// Stelle nach der schließenden runden Klammer.
pub(super) fn link(z: &[char], von: usize) -> Option<(usize, String, usize)> {
    let mut tiefe = 0;
    let mut i = von;
    let text_ende = loop {
        if i >= z.len() {
            return None;
        }
        match z[i] {
            '\\' => {
                i += 2;
                continue;
            }
            '[' => tiefe += 1,
            ']' => {
                tiefe -= 1;
                if tiefe == 0 {
                    break i;
                }
            }
            _ => {}
        }
        i += 1;
    };
    if z.get(text_ende + 1) != Some(&'(') {
        return None;
    }
    // Runde Klammern im Ziel dürfen paarweise vorkommen.
    let mut offen = 0;
    let mut j = text_ende + 2;
    let ende = loop {
        match z.get(j)? {
            '\\' => j += 1,
            '(' => offen += 1,
            ')' if offen == 0 => break j,
            ')' => offen -= 1,
            _ => {}
        }
        j += 1;
    };
    let ziel: String = z[text_ende + 2..ende].iter().collect();
    if ziel.trim().contains(char::is_whitespace) {
        return None;
    }
    Some((text_ende, ziel.trim().to_string(), ende + 1))
}

/// Maskiert alles, was in HTML eine Bedeutung hat.
pub fn esc(text: &str) -> String {
    let mut aus = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => aus.push_str("&amp;"),
            '<' => aus.push_str("&lt;"),
            '>' => aus.push_str("&gt;"),
            '"' => aus.push_str("&quot;"),
            '\'' => aus.push_str("&#39;"),
            _ => aus.push(c),
        }
    }
    aus
}

/// Die Kennungen aller Artikel, auf die ein Text verweist (`[…](artikel:kennung)`),
/// in der Reihenfolge ihres ersten Auftretens. Codeblöcke zählen nicht mit,
/// weil sie auch in der Ansicht keine Verweise zeigen.
pub fn verweisziele(text: &str) -> Vec<String> {
    let mut ziele: Vec<String> = Vec::new();
    let mut im_code = false;
    for zeile in text.lines() {
        let roh = zeile.trim_start();
        if if im_code { roh.starts_with("```") } else { zaun(roh) == Some("```") } {
            im_code = !im_code;
            continue;
        }
        if im_code {
            continue;
        }
        let mut rest = zeile;
        while let Some(stelle) = rest.find("](artikel:") {
            rest = &rest[stelle + "](artikel:".len()..];
            let Some(ende) = rest.find(')') else { break };
            let kennung = rest[..ende].trim();
            if !kennung.is_empty() && !ziele.iter().any(|z| z == kennung) {
                ziele.push(kennung.to_string());
            }
            rest = &rest[ende..];
        }
    }
    ziele
}

/// Ob die App eine Adresse im Standard-Browser oder E-Mail-Programm öffnen
/// darf: nur Webseiten und E-Mail-Adressen, ohne Leer- und Steuerzeichen.
/// So kann kein Verweis eine Datei oder ein Programm auf dem PC starten.
pub fn adresse_erlaubt(adresse: &str) -> bool {
    if adresse.len() > 2000 || adresse.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let klein = adresse.to_ascii_lowercase();
    if let Some(rest) = klein.strip_prefix("https://").or_else(|| klein.strip_prefix("http://")) {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        return !host.is_empty() && !host.contains('\\');
    }
    klein.strip_prefix("mailto:").is_some_and(|r| r.contains('@'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mittige_zeilen_bleiben_eigene_zeilen() {
        let keine = |_: &str| None;
        let html = |t: &str| Darsteller::neu(&keine).absatz(t).0;
        assert_eq!(html("-> Am *Morgen* <-\n-> kam der Schnee, <-"), "<p class=\"mittig\">Am <em>Morgen</em><br>kam der Schnee,</p>");
        assert_eq!(html("Davor\n-> Mitte <-\ndanach"), "<p>Davor</p><p class=\"mittig\">Mitte</p><p>danach</p>");
        // Fließtext (0.6.5): Leerzeilen, Tabelle und Code mitten im Block.
        let mut d = Darsteller::neu(&keine);
        assert_eq!(
            d.absatz("Eins\\\n\\\nZwei\\\n## Beet\nDrei\\\n| a | b |\n|---|---|\n| 1 | 2 |\nVier\\\n```\nx\n```").0,
            "<p>Eins<br><br>Zwei</p><h2 id=\"a-beet\">Beet</h2><p>Drei</p><div class=\"tabelle\"><table><thead><tr><th>a</th><th>b</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table></div><p>Vier</p><pre><code>x</code></pre>"
        );
        assert_eq!(d.darin.iter().map(|u| u.anker.as_str()).collect::<Vec<_>>(), ["a-beet"]);
        // Ohne `\\` davor bleibt es bei bestehenden Artikeln, wie es war.
        assert_eq!(html("Drei\n| a |\n|---|"), "<p>Drei\n| a |\n|---|</p>");
        // Pfeile im Text bleiben, was sie waren.
        for t in ["A -> B <- C", "->x<-", "-> nur ein Pfeil", "->  <-"] {
            assert_eq!(html(t), format!("<p>{}</p>", esc(t)), "{t}");
        }
        assert_eq!(klartext("-> Am **Morgen** <-\n-> kam Schnee <-"), "Am Morgen kam Schnee");
        assert_eq!(klartext("Zeile eins\\\nZeile zwei"), "Zeile eins Zeile zwei");
    }
}
