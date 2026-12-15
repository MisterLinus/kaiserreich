//! Umwandlung des Kanka-Textes (HTML) in Markdown.
//!
//! Erhalten bleiben Absätze, Überschriften, fett, kursiv, durchgestrichen,
//! Listen, Zitate, Tabellen, Trennlinien und Zeilenumbrüche. Fremde
//! Formatierung aus kopierten Texten (Schrift, Farbe, Größe, Klassen) fällt
//! weg. Kanka-Verweise wie `[character:123|Text]` ersetzt eine mitgegebene
//! Funktion, damit der Import entscheidet, was aus ihnen wird.

use super::html::{self, Verweis};

/// Platzhalter für einen Verweis während der Umwandlung. Zeichen aus dem
/// privaten Bereich von Unicode kommen in Kanka-Texten nicht vor.
const AUF: char = '\u{E000}';
const ZU: char = '\u{E001}';

/// Wandelt HTML in Markdown-Blöcke (Absätze, Listen, Tabellen …). `verweis`
/// liefert für jeden Kanka-Verweis den fertigen Markdown-Text, in der
/// Reihenfolge, in der die Verweise im Text stehen.
pub fn zu_markdown(html_text: &str, verweis: &mut dyn FnMut(&Verweis) -> String) -> Vec<String> {
    let mut ersatz: Vec<String> = Vec::new();
    let mit_platzhaltern = ersetze_verweise(html_text, &mut |v| {
        ersatz.push(verweis(v));
        format!("{AUF}{}{ZU}", ersatz.len() - 1)
    });
    let mut w = Wandler::default();
    for teil in zerlege(&mit_platzhaltern) {
        match teil {
            Teil::Text(t) => w.text(&t),
            Teil::Marke(m) => w.marke(&m),
        }
    }
    w.beende_block();
    while !w.behaelter.is_empty() {
        w.schliesse_behaelter();
    }
    w.beende_tabelle();
    // Ein leerer Verweis zwischen zwei fetten Stellen hinterlässt sonst „****“.
    w.bloecke.into_iter().map(|b| setze_ein(&b, &ersatz).replace("****", "")).filter(|b| !b.trim().is_empty()).collect()
}

/// Reiner Text eines HTML-Schnipsels, etwa für Titel und Anzeigetexte.
pub fn klartext(html_text: &str) -> String {
    let mut aus = String::new();
    for teil in zerlege(html_text) {
        if let Teil::Text(t) = teil {
            aus.push_str(&entschluessle(&t));
        }
    }
    aus.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Ersetzt HTML-Zeichenreferenzen wie `&amp;`, `&nbsp;` oder `&#228;`.
pub fn entschluessle(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut aus = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        aus.push_str(&rest[..start]);
        rest = &rest[start..];
        let ende = rest[1..].find(|c: char| c == ';' || c == '&' || c.is_whitespace()).map(|e| e + 1);
        let ersetzt = ende.filter(|e| rest.as_bytes()[*e] == b';').and_then(|e| zeichen_fuer(&rest[1..e]).map(|z| (z, e + 1)));
        match ersetzt {
            Some((z, laenge)) => {
                aus.push_str(&z);
                rest = &rest[laenge..];
            }
            None => {
                aus.push('&');
                rest = &rest[1..];
            }
        }
    }
    aus.push_str(rest);
    aus
}

fn zeichen_fuer(name: &str) -> Option<String> {
    if let Some(zahl) = name.strip_prefix('#') {
        let wert = match zahl.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => zahl.parse::<u32>().ok()?,
        };
        let z = char::from_u32(wert)?;
        return Some(if z == '\u{a0}' { " ".into() } else { z.to_string() });
    }
    let z = match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => " ",
        "shy" => "",
        "auml" => "ä",
        "ouml" => "ö",
        "uuml" => "ü",
        "Auml" => "Ä",
        "Ouml" => "Ö",
        "Uuml" => "Ü",
        "szlig" => "ß",
        "euro" => "€",
        "hellip" => "…",
        "ndash" => "–",
        "mdash" => "—",
        "lsquo" => "‘",
        "rsquo" => "’",
        "sbquo" => "‚",
        "ldquo" => "“",
        "rdquo" => "”",
        "bdquo" => "„",
        "laquo" => "«",
        "raquo" => "»",
        "middot" => "·",
        "bull" => "•",
        "deg" => "°",
        "times" => "×",
        "copy" => "©",
        "reg" => "®",
        "eacute" => "é",
        "egrave" => "è",
        "aacute" => "á",
        "agrave" => "à",
        _ => return None,
    };
    Some(z.to_string())
}

/// Ersetzt jeden Kanka-Verweis durch das, was `f` liefert.
pub fn ersetze_verweise(text: &str, f: &mut dyn FnMut(&Verweis) -> String) -> String {
    let mut aus = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        aus.push_str(&rest[..start]);
        rest = &rest[start..];
        let gefunden = rest.find(']').and_then(|ende| html::verweise(&rest[..=ende]).into_iter().next().filter(|_| erster_verweis_beginnt_vorn(&rest[..=ende])).map(|v| (v, ende)));
        match gefunden {
            Some((v, ende)) => {
                aus.push_str(&f(&v));
                rest = &rest[ende + 1..];
            }
            None => {
                aus.push('[');
                rest = &rest[1..];
            }
        }
    }
    aus.push_str(rest);
    aus
}

/// Ob `[…]` genau ein Verweis ist und nicht etwa `[Fußnote [character:1]]`.
fn erster_verweis_beginnt_vorn(schnipsel: &str) -> bool {
    !schnipsel[1..].contains('[')
}

fn setze_ein(block: &str, ersatz: &[String]) -> String {
    if !block.contains(AUF) {
        return block.to_string();
    }
    let mut aus = String::with_capacity(block.len());
    let mut rest = block;
    while let Some(start) = rest.find(AUF) {
        aus.push_str(&rest[..start]);
        rest = &rest[start + AUF.len_utf8()..];
        let ende = rest.find(ZU).unwrap_or(rest.len());
        if let Some(e) = rest[..ende].parse::<usize>().ok().and_then(|n| ersatz.get(n)) {
            aus.push_str(e);
        }
        rest = rest.get(ende + ZU.len_utf8()..).unwrap_or("");
    }
    aus.push_str(rest);
    aus
}

enum Teil {
    Text(String),
    Marke(html::Marke),
}

/// Zerlegt HTML in Text und Marken. Kommentare entfallen.
fn zerlege(text: &str) -> Vec<Teil> {
    let mut aus = Vec::new();
    let mut rest = text;
    let mut puffer = String::new();
    while let Some(start) = rest.find('<') {
        puffer.push_str(&rest[..start]);
        let nach = &rest[start + 1..];
        if !nach.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!') {
            puffer.push('<');
            rest = nach;
            continue;
        }
        if let Some(kommentar) = nach.strip_prefix("!--") {
            rest = kommentar.find("-->").map(|e| &kommentar[e + 3..]).unwrap_or("");
            continue;
        }
        let Some(ende) = ende_der_marke(nach) else {
            puffer.push('<');
            rest = nach;
            continue;
        };
        if !puffer.is_empty() {
            aus.push(Teil::Text(std::mem::take(&mut puffer)));
        }
        if let Some(m) = html::marken(&format!("<{}>", &nach[..ende])).into_iter().next() {
            aus.push(Teil::Marke(m));
        }
        rest = &nach[ende + 1..];
    }
    puffer.push_str(rest);
    if !puffer.is_empty() {
        aus.push(Teil::Text(puffer));
    }
    aus
}

fn ende_der_marke(rest: &str) -> Option<usize> {
    let mut zeichen: Option<char> = None;
    for (i, c) in rest.char_indices() {
        match (zeichen, c) {
            (None, '"' | '\'') => zeichen = Some(c),
            (Some(z), c) if c == z => zeichen = None,
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

#[derive(Debug)]
enum Behaelter {
    Liste { geordnet: bool, erster: bool },
    Zitat,
}

#[derive(Debug)]
struct Inline {
    marke: String,
    zeichen: &'static str,
    /// Steht schon im Text. Sonst wird es erst vor dem nächsten Wort gesetzt.
    gesetzt: bool,
    /// Wiederholt ein schon offenes Zeichen und bleibt deshalb unsichtbar.
    stumm: bool,
}

#[derive(Default)]
struct Tabelle {
    zeilen: Vec<Vec<String>>,
    zelle: Option<String>,
}

#[derive(Default)]
struct Wandler {
    bloecke: Vec<String>,
    zeile: String,
    inline: Vec<Inline>,
    behaelter: Vec<Behaelter>,
    /// Zeilen des äußersten offenen Behälters (Liste oder Zitat).
    gesammelt: Vec<String>,
    ueberschrift: Option<usize>,
    tabelle: Option<Tabelle>,
    umbruch: bool,
    /// Wo im Text zuletzt ein Zeichen geschlossen wurde, um `**a****b**` zu vermeiden.
    zuletzt_zu: Option<(&'static str, usize)>,
}

fn inline_zeichen(name: &str) -> Option<&'static str> {
    match name {
        "strong" | "b" => Some("**"),
        "em" | "i" => Some("*"),
        "s" | "strike" | "del" => Some("~~"),
        _ => None,
    }
}

impl Wandler {
    fn ziel(&mut self) -> &mut String {
        match self.tabelle.as_mut().and_then(|t| t.zelle.as_mut()) {
            Some(zelle) => zelle,
            None => &mut self.zeile,
        }
    }

    fn text(&mut self, roh: &str) {
        let text = entschluessle(roh);
        let mut erstes = true;
        for wort in text.split(|c: char| c.is_whitespace()) {
            if !erstes {
                self.leerzeichen();
            }
            erstes = false;
            if !wort.is_empty() {
                self.wort(wort);
            }
        }
    }

    fn leerzeichen(&mut self) {
        let ziel = self.ziel();
        if !ziel.is_empty() && !ziel.ends_with([' ', '\n']) {
            ziel.push(' ');
        }
    }

    fn wort(&mut self, wort: &str) {
        if self.umbruch {
            self.umbruch = false;
            let ziel = self.ziel();
            let ohne = ziel.trim_end().len();
            ziel.truncate(ohne);
            if !ziel.is_empty() {
                ziel.push_str("\\\n");
            }
        }
        self.setze_offene();
        let escaped = maskiere(wort);
        self.ziel().push_str(&escaped);
        self.zuletzt_zu = None;
    }

    fn setze_offene(&mut self) {
        for i in 0..self.inline.len() {
            if self.inline[i].gesetzt || self.inline[i].stumm {
                continue;
            }
            let zeichen = self.inline[i].zeichen;
            let zuletzt = self.zuletzt_zu;
            let ziel = self.ziel();
            // Direkt wieder geöffnet, was gerade geschlossen wurde: zusammenziehen.
            let ohne_leer = ziel.trim_end_matches(' ').len();
            if let Some((_, pos)) = zuletzt.filter(|(z, pos)| *z == zeichen && pos + z.len() == ohne_leer && ziel[*pos..ohne_leer] == *zeichen) {
                let leer = ohne_leer != ziel.len();
                ziel.truncate(pos);
                if leer {
                    ziel.push(' ');
                }
            } else {
                ziel.push_str(zeichen);
            }
            self.inline[i].gesetzt = true;
        }
        self.zuletzt_zu = None;
    }

    fn schliesse_inline(&mut self, i: usize) {
        let eintrag = self.inline.remove(i);
        if !eintrag.gesetzt || eintrag.stumm {
            return;
        }
        let ziel = self.ziel();
        let hatte_leer = ziel.ends_with(' ');
        let ohne = ziel.trim_end_matches(' ').len();
        ziel.truncate(ohne);
        let pos = ziel.len();
        ziel.push_str(eintrag.zeichen);
        if hatte_leer {
            ziel.push(' ');
        }
        self.zuletzt_zu = Some((eintrag.zeichen, pos));
    }

    /// Schließt am Blockende die gesetzten Zeichen. Noch offene Marken
    /// setzen sie im nächsten Block wieder.
    fn schliesse_alle_inline(&mut self) {
        for i in (0..self.inline.len()).rev() {
            if self.inline[i].gesetzt && !self.inline[i].stumm {
                let zeichen = self.inline[i].zeichen;
                let ziel = self.ziel();
                let ohne = ziel.trim_end().len();
                ziel.truncate(ohne);
                ziel.push_str(zeichen);
                self.inline[i].gesetzt = false;
            }
        }
        self.zuletzt_zu = None;
    }

    fn marke(&mut self, m: &html::Marke) {
        let name = m.name.as_str();
        if let Some(zeichen) = inline_zeichen(name) {
            if m.schliessend {
                if let Some(i) = self.inline.iter().rposition(|x| inline_zeichen(&x.marke) == Some(zeichen)) {
                    self.schliesse_inline(i);
                }
            } else {
                let stumm = self.inline.iter().any(|x| x.zeichen == zeichen) || (zeichen == "**" && self.ueberschrift.is_some());
                self.inline.push(Inline { marke: name.to_string(), zeichen, gesetzt: false, stumm });
            }
            return;
        }
        match (name, m.schliessend) {
            ("br", _) => {
                if self.umbruch {
                    // Zwei Umbrüche hintereinander trennen Absätze.
                    self.umbruch = false;
                    self.beende_block();
                } else if !self.ziel().trim().is_empty() {
                    self.umbruch = true;
                }
            }
            ("hr", _) => {
                self.beende_block();
                if self.behaelter.is_empty() && self.tabelle.is_none() && self.bloecke.last().is_none_or(|b| b != "---") {
                    self.bloecke.push("---".into());
                }
            }
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", zu) => {
                self.beende_block();
                self.ueberschrift = (!zu).then(|| name[1..].parse().unwrap_or(2));
                // Fett in Überschriften entfällt: Sie sind schon hervorgehoben.
                for x in &mut self.inline {
                    if x.zeichen == "**" && !zu {
                        x.stumm = true;
                    }
                }
            }
            ("p" | "div" | "pre" | "section" | "article" | "center", _) => self.beende_block(),
            ("ul" | "ol", false) => {
                self.beende_block();
                self.behaelter.push(Behaelter::Liste { geordnet: name == "ol", erster: false });
            }
            ("ul" | "ol", true) => {
                self.beende_block();
                if matches!(self.behaelter.last(), Some(Behaelter::Liste { .. })) {
                    self.schliesse_behaelter();
                }
            }
            ("li", false) => {
                self.beende_block();
                if let Some(Behaelter::Liste { erster, .. }) = self.behaelter.iter_mut().rev().find(|b| matches!(b, Behaelter::Liste { .. })) {
                    *erster = true;
                }
            }
            ("li", true) => self.beende_block(),
            ("blockquote", false) => {
                self.beende_block();
                if !self.gesammelt.is_empty() && self.behaelter.iter().any(|b| matches!(b, Behaelter::Zitat)) {
                    let p = self.praefix(false);
                    self.gesammelt.push(p.trim_end().to_string());
                }
                self.behaelter.push(Behaelter::Zitat);
            }
            ("blockquote", true) => {
                self.beende_block();
                if matches!(self.behaelter.last(), Some(Behaelter::Zitat)) {
                    self.schliesse_behaelter();
                }
            }
            ("table", false) => {
                self.beende_block();
                self.beende_tabelle();
                self.tabelle = Some(Tabelle::default());
            }
            ("table", true) => {
                self.beende_block();
                self.beende_tabelle();
            }
            ("tr", false) => {
                if let Some(t) = self.tabelle.as_mut() {
                    t.zelle = None;
                    t.zeilen.push(Vec::new());
                }
            }
            ("td" | "th", false) => {
                if let Some(t) = self.tabelle.as_mut() {
                    if t.zeilen.is_empty() {
                        t.zeilen.push(Vec::new());
                    }
                    t.zelle = Some(String::new());
                }
            }
            ("td" | "th", true) => self.beende_zelle(),
            _ => {}
        }
    }

    fn beende_zelle(&mut self) {
        self.schliesse_alle_inline();
        if let Some(t) = self.tabelle.as_mut()
            && let Some(zelle) = t.zelle.take()
        {
            let inhalt = zelle.replace("\\\n", " ").replace('\n', " ").trim().to_string();
            if let Some(zeile) = t.zeilen.last_mut() {
                zeile.push(inhalt);
            }
        }
        self.umbruch = false;
    }

    fn beende_tabelle(&mut self) {
        let Some(mut t) = self.tabelle.take() else { return };
        if t.zelle.is_some() {
            self.tabelle = Some(t);
            self.beende_zelle();
            t = self.tabelle.take().unwrap_or_default();
        }
        t.zeilen.retain(|z| z.iter().any(|c| !c.is_empty()));
        let spalten = t.zeilen.iter().map(Vec::len).max().unwrap_or(0);
        if spalten == 0 {
            return;
        }
        let zeile = |z: &[String]| {
            let mut zellen: Vec<String> = z.to_vec();
            zellen.resize(spalten, String::new());
            format!("| {} |", zellen.join(" | "))
        };
        let mut aus = vec![zeile(&t.zeilen[0]), format!("|{}", " --- |".repeat(spalten))];
        aus.extend(t.zeilen[1..].iter().map(|z| zeile(z)));
        self.bloecke.push(aus.join("\n"));
    }

    /// Was vor einer Zeile im aktuellen Behälter steht. `erste` gilt für die
    /// erste Zeile eines Listenpunkts.
    fn praefix(&self, erste: bool) -> String {
        let letzte_liste = self.behaelter.iter().rposition(|b| matches!(b, Behaelter::Liste { .. }));
        let mut p = String::new();
        for (i, b) in self.behaelter.iter().enumerate() {
            match b {
                Behaelter::Zitat => p.push_str("> "),
                Behaelter::Liste { geordnet, .. } => {
                    let marke = if *geordnet { "1. " } else { "- " };
                    if Some(i) == letzte_liste && erste {
                        p.push_str(marke);
                    } else {
                        p.push_str(&" ".repeat(marke.len()));
                    }
                }
            }
        }
        p
    }

    fn beende_block(&mut self) {
        if self.tabelle.as_ref().is_some_and(|t| t.zelle.is_some()) {
            // Absätze in einer Tabellenzelle bleiben in der Zelle.
            let ziel = self.ziel();
            if !ziel.trim().is_empty() && !ziel.ends_with(' ') {
                ziel.push(' ');
            }
            return;
        }
        self.schliesse_alle_inline();
        self.umbruch = false;
        let text = std::mem::take(&mut self.zeile);
        let text = text.trim().trim_end_matches('\\').trim_end();
        let ueberschrift = self.ueberschrift.take();
        if text.is_empty() {
            if ueberschrift.is_some() {
                self.ueberschrift = ueberschrift;
            }
            return;
        }
        let mut zeilen: Vec<String> = text.split('\n').map(|z| zeilenanfang_maskieren(z.trim_start())).collect();
        if let Some(stufe) = ueberschrift {
            let eine = zeilen.iter().map(|z| z.trim_end_matches('\\').trim()).collect::<Vec<_>>().join(" ");
            zeilen = vec![format!("{} {}", "#".repeat(stufe.clamp(1, 6)), eine)];
        }
        if self.behaelter.is_empty() {
            self.bloecke.push(zeilen.join("\n"));
            return;
        }
        let liste_erster = match self.behaelter.iter_mut().rev().find(|b| matches!(b, Behaelter::Liste { .. })) {
            Some(Behaelter::Liste { erster, .. }) => std::mem::replace(erster, false),
            _ => false,
        };
        let in_zitat = self.behaelter.iter().any(|b| matches!(b, Behaelter::Zitat));
        if in_zitat && !self.gesammelt.is_empty() && !liste_erster {
            let leer = self.praefix(false).trim_end().to_string();
            self.gesammelt.push(leer);
        }
        for (i, z) in zeilen.into_iter().enumerate() {
            let p = self.praefix(i == 0 && liste_erster);
            self.gesammelt.push(format!("{p}{z}"));
        }
    }

    fn schliesse_behaelter(&mut self) {
        self.behaelter.pop();
        if self.behaelter.is_empty() {
            let zeilen = std::mem::take(&mut self.gesammelt);
            let zeilen: Vec<String> = zeilen.into_iter().filter(|z| !z.trim().is_empty() || z.contains('>')).collect();
            if zeilen.iter().any(|z| !z.trim().trim_start_matches('>').trim().is_empty()) {
                self.bloecke.push(zeilen.join("\n"));
            }
        }
    }
}

/// Zeichen, die in Markdown etwas bedeuten, als gewöhnliche Zeichen.
pub fn maskiere(wort: &str) -> String {
    let mut aus = String::with_capacity(wort.len());
    for c in wort.chars() {
        if matches!(c, '\\' | '*' | '_' | '`' | '[' | ']' | '<' | '>' | '~' | '|') {
            aus.push('\\');
        }
        aus.push(c);
    }
    aus
}

/// Ein Zeilenanfang, der sonst als Überschrift, Liste oder Trennlinie gälte.
fn zeilenanfang_maskieren(zeile: &str) -> String {
    let erstes = zeile.chars().next();
    if matches!(erstes, Some('#' | '-' | '+' | '=')) {
        return format!("\\{zeile}");
    }
    let ziffern = zeile.chars().take_while(char::is_ascii_digit).count();
    if ziffern > 0 && matches!(zeile[ziffern..].chars().next(), Some('.' | ')')) {
        return format!("{}\\{}", &zeile[..ziffern], &zeile[ziffern..]);
    }
    zeile.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn md(html_text: &str) -> Vec<String> {
        zu_markdown(html_text, &mut |v| format!("[{}](artikel:k{})", v.anzeige.clone().unwrap_or_default(), v.id))
    }

    #[test]
    fn absaetze_ueberschriften_und_hervorhebung() {
        let b = md(r#"<h3><strong>Herkunft</strong></h3><p class="x" style="color: red">Abel <strong>Vollach </strong>wurde <em>1186</em> geboren.</p><p>&nbsp;</p><hr><hr><p>Zweiter&amp;letzter <b>Teil</b><b> hier</b>.</p>"#);
        assert_eq!(b, ["### Herkunft", "Abel **Vollach** wurde *1186* geboren.", "---", "Zweiter&letzter **Teil hier**."]);
    }

    #[test]
    fn listen_zitate_tabellen_und_umbrueche() {
        let b = md("<ul><li>eins</li><li>zwei<ul><li>innen</li></ul></li></ul><ol><li>erst</li></ol><blockquote><p>Zeile</p><p>noch eine</p></blockquote><p>a<br>b<br><br>c</p><table><tr><th>Name</th><th>Rang</th></tr><tr><td>Abel | A</td><td><p>Herzog</p></td></tr></table>");
        assert_eq!(
            b,
            [
                "- eins\n- zwei\n  - innen",
                "1. erst",
                "> Zeile\n>\n> noch eine",
                "a\\\nb",
                "c",
                "| Name | Rang |\n| --- | --- |\n| Abel \\| A | Herzog |",
            ]
        );
    }

    #[test]
    fn verweise_und_maskierung() {
        let b = md("<p>Im [location:12|Hafen &amp; Kai] wohnt *[character:7]*. 3 < 4 [Fußnote]</p><p>1. Mai</p><p>- kein Punkt</p>");
        assert_eq!(b, ["Im [Hafen &amp; Kai](artikel:k12) wohnt \\*[](artikel:k7)\\*. 3 \\< 4 \\[Fußnote\\]", "1\\. Mai", "\\- kein Punkt"]);
    }

    #[test]
    fn klartext_und_zeichen() {
        assert_eq!(klartext("Flamell ,,Miscel&#039;&#039; <b>Livoria</b>&nbsp;"), "Flamell ,,Miscel'' Livoria");
        assert_eq!(entschluessle("&unbekannt; &amp &#x41;"), "&unbekannt; &amp A");
    }
}
