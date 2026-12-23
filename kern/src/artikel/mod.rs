//! Ein Artikel: Kopfbereich plus Text, gespeichert als eine Markdown-Datei.
//!
//! ```text
//! ---
//! kaiserreich: 1
//! id: 3f8k2m9x7q1ab
//! titel: Abel Vollach
//! typ: charakter
//! sicht: alle
//! ...
//! ---
//!
//! <!--^k3x9ab-->
//! Abel Vollach wurde im Jahr 1186 geboren.
//! ```

pub mod ehemalig;
pub mod kopf;
pub mod text;

use std::path::Path;

use serde_json::Value;

pub use kopf::{AbsatzAngaben, Angabe, Beziehung, Feld, Kopf, Wert};
pub use text::Absatz;

use crate::ablage;
use crate::fehler::{Ergebnis, Fehler};
use crate::format;
use crate::sicht::{Betrachter, Sicht};
use crate::zeit::Weltdatum;

/// Wo im Kopf die Kartenverweise eines Artikels stehen.
pub const KARTEN: &str = "karten";

/// Macht aus jedem Verweis im Text (`[Text](artikel:kennung)`) auf einen
/// Artikel, den der Betrachter nicht sieht, gewöhnlichen Text. So bleibt der
/// Satz lesbar, und nichts verrät, dass dort ein Verweis stand. Auch Verweise
/// auf Artikel, die es nicht gibt, verlieren ihr Ziel.
pub fn entlinke(text: &str, sicht: &dyn Fn(&str) -> Option<bool>) -> String {
    const MARKE: &str = "](artikel:";
    if !text.contains(MARKE) {
        return text.to_string();
    }
    let mut aus = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(p) = rest.find(MARKE) {
        let nach = &rest[p + MARKE.len()..];
        let Some(ende) = nach.find(')') else { break };
        let davor = &rest[..p];
        match davor.rfind('[') {
            Some(s) if sicht(nach[..ende].trim()) != Some(true) => {
                aus.push_str(&davor[..s]);
                aus.push_str(&davor[s + 1..]);
            }
            _ => {
                aus.push_str(davor);
                aus.push_str(&rest[p..p + MARKE.len() + ende + 1]);
            }
        }
        rest = &nach[ende + 1..];
    }
    aus.push_str(rest);
    aus
}

/// Entlinkt die Texte eines Feldwerts. `false`, wenn der Wert ganz auf
/// einen Artikel zeigt, den der Betrachter nicht sieht (Verweisfelder).
fn entlinke_wert(w: &mut Wert, sicht: &dyn Fn(&str) -> Option<bool>, verborgen: &dyn Fn(&str) -> bool) -> bool {
    match w {
        Wert::Text(t) => {
            if verborgen(t) {
                return false;
            }
            *t = entlinke(t, sicht);
            true
        }
        Wert::Liste(l) => {
            l.retain(|t| !verborgen(t));
            l.iter_mut().for_each(|t| *t = entlinke(t, sicht));
            !l.is_empty()
        }
        _ => true,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Artikel {
    pub kopf: Kopf,
    pub absaetze: Vec<Absatz>,
}

/// Welche Absätze zum Hauptartikel gehören: alles vor dem ersten Beitrag.
///
/// Immer aus dem ganzen Artikel gebildet, nie aus einer gefilterten Fassung:
/// Dort kann der geheime Anfang eines Beitrags schon fehlen, und der Rest
/// sähe aus wie Haupttext.
#[derive(Debug, Clone, Default)]
pub struct Hauptteil {
    ids: std::collections::HashSet<crate::kennung::AbsatzId>,
}

impl Hauptteil {
    pub fn von(ganz: &Artikel) -> Self {
        let ist_beitrag = |a: &&Absatz| a.id.as_ref().and_then(|id| ganz.kopf.absaetze.get(id)).is_some_and(|x| x.beitrag);
        Self { ids: ganz.absaetze.iter().take_while(|a| !ist_beitrag(a)).filter_map(|a| a.id.clone()).collect() }
    }

    /// Je Absatz einer Fassung, ob er zum Hauptartikel gehört. Ein Absatz
    /// ohne Kennung gehört dahin, wo der vorige steht.
    pub fn teile(&self, fassung: &Artikel) -> Vec<bool> {
        let mut im_haupt = true;
        fassung
            .absaetze
            .iter()
            .map(|a| {
                if let Some(id) = &a.id {
                    im_haupt = self.ids.contains(id);
                }
                im_haupt
            })
            .collect()
    }
}

/// Zwei Fassungen eines Artikels, von denen noch eine gewählt wird: `hier`
/// mit der engeren Sichtbarkeit beider. `None`, wenn `hier` schon höchstens
/// das zeigt, was auch `dort` erlaubt, oder eine Fassung nicht lesbar ist.
pub fn mit_engerer_sicht(hier: &str, dort: &str) -> Option<String> {
    let mut a = Artikel::lies(hier).ok()?;
    let b = Artikel::lies(dort).ok()?;
    let vorher = (a.kopf.sicht.clone(), a.kopf.absaetze.clone(), a.kopf.mitglieder_verbergen);
    a.verenge_nach(&b);
    if (&a.kopf.sicht, &a.kopf.absaetze, a.kopf.mitglieder_verbergen) == (&vorher.0, &vorher.1, vorher.2) {
        return None;
    }
    a.schreibe().ok()
}

/// Trägt darin irgendetwas eine eigene Sichtbarkeit?
fn hat_sicht(w: &Value) -> bool {
    match w {
        Value::Object(m) => m.get("sicht").is_some_and(|s| !s.is_null()) || m.get("nur_spielleitung") == Some(&Value::Bool(true)) || m.values().any(hat_sicht),
        Value::Array(l) => l.iter().any(hat_sicht),
        _ => false,
    }
}

#[cfg(test)]
mod engere_sicht {
    use super::mit_engerer_sicht;

    fn a(kopf: &str) -> String {
        format!("---\nkaiserreich: 1\nid: hafen0001\ntitel: Hafen\ntyp: welt\n{kopf}\nerstellt: \"2026-01-01T00:00:00Z\"\ngeaendert: \"2026-01-02T00:00:00Z\"\n---\n\n<!--^gr0001-->\nEins.\n\n<!--^gr0002-->\nZwei.\n")
    }

    #[test]
    fn nimmt_je_artikel_und_absatz_die_engere() {
        let offen = a("sicht: alle");
        assert_eq!(mit_engerer_sicht(&offen, &offen), None);
        assert_eq!(mit_engerer_sicht(&a("sicht: spielleiter"), &offen), None);
        let neu = mit_engerer_sicht(&offen, &a("sicht: alle\nabsaetze:\n  gr0002:\n    sicht: spielleiter")).unwrap();
        let k = super::Artikel::lies(&neu).unwrap().kopf;
        assert_eq!(k.sicht, super::Sicht::Alle);
        assert_eq!(k.absaetze.len(), 1);
        // Zwei verschiedene Auswahlen ohne gemeinsame Leute: niemand.
        let neu = mit_engerer_sicht(&a("sicht:\n  spieler: [annaanna]"), &a("sicht:\n  spieler: [benbenben]")).unwrap();
        assert_eq!(super::Artikel::lies(&neu).unwrap().kopf.sicht, super::Sicht::Spielleiter);
        // Eine einzelne Angabe, die dort geheim ist: solange der ganze Artikel.
        let neu = mit_engerer_sicht(&a("sicht: alle\nfelder:\n  titel: Herzog"), &a("sicht: alle\nfelder:\n  titel:\n    - wert: Herzog\n      sicht: spielleiter")).unwrap();
        assert_eq!(super::Artikel::lies(&neu).unwrap().kopf.sicht, super::Sicht::Spielleiter);
        assert_eq!(mit_engerer_sicht("kein Kopf", &offen), None);
    }
}

impl Artikel {
    pub fn neu(titel: impl Into<String>, typ: impl Into<String>) -> Self {
        Self { kopf: Kopf::neu(titel, typ), absaetze: Vec::new() }
    }

    /// Liest einen Artikel aus dem Inhalt seiner Datei. Ältere
    /// Formatversionen werden dabei auf den aktuellen Stand gehoben.
    pub fn lies(inhalt: &str) -> Ergebnis<Self> {
        let inhalt = inhalt.strip_prefix('\u{feff}').unwrap_or(inhalt);
        let (yaml, rest) = trenne_kopf(inhalt).ok_or(Fehler::KeinKopf)?;
        let roh: Value = serde_saphyr::from_str(&yaml).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        let Value::Object(mut map) = roh else {
            return Err(Fehler::KopfUnlesbar("Der Kopfbereich muss aus Angaben der Form „name: wert“ bestehen".into()));
        };
        format::hebe_kopf_an(&mut map)?;
        let mut kopf: Kopf = serde_json::from_value(Value::Object(map)).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        ehemalig::nimm_aus_kopf(&mut kopf);
        let absaetze = text::zerlege_mit(rest, &|id| kopf.absaetze.contains_key(id));
        Ok(Self { kopf, absaetze })
    }

    /// Erzeugt den Inhalt der Datei.
    pub fn schreibe(&self) -> Ergebnis<String> {
        let mut wert = serde_json::to_value(&self.kopf).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        ehemalig::lege_in_kopf(&self.kopf, &mut wert);
        let yaml = serde_saphyr::to_string(&wert).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        let mut aus = format!("---\n{}\n---\n", yaml.trim_end());
        let text = text::fuege_zusammen(&self.absaetze);
        if !text.is_empty() {
            aus.push('\n');
            aus.push_str(&text);
            aus.push('\n');
        }
        Ok(aus)
    }

    pub fn lies_datei(pfad: &Path) -> Ergebnis<Self> {
        Self::lies(&ablage::lies_text(pfad)?)
    }

    /// Speichert den Artikel. Dabei bekommt jeder Absatz ohne ID eine, und
    /// der Änderungszeitpunkt wird gesetzt.
    pub fn speichere_datei(&mut self, pfad: &Path) -> Ergebnis<()> {
        self.raeume_auf();
        // Wer nur Stammbaum, Steckbrief oder Bild ändert, ändert nicht den
        // Inhalt. Die bisherige Inhaltszeit bleibt dann stehen.
        if self.kopf.inhalt_geaendert.is_none() {
            self.kopf.inhalt_geaendert = Some(self.kopf.geaendert);
        }
        self.kopf.geaendert = kopf::jetzt();
        ablage::schreibe_atomar(pfad, self.schreibe()?.as_bytes())
    }

    /// Vergibt fehlende Absatz-IDs und entfernt Angaben zu Absätzen, die es
    /// nicht mehr gibt.
    pub fn raeume_auf(&mut self) {
        text::vergib_ids(&mut self.absaetze);
        let vorhanden: Vec<_> = self.absaetze.iter().filter_map(|a| a.id.clone()).collect();
        self.kopf.absaetze.retain(|id, angaben| vorhanden.contains(id) && !angaben.ist_leer());
    }

    /// Verengt die Sichtbarkeit auf das, was auch die andere Fassung desselben
    /// Artikels erlaubt.
    pub fn verenge_nach(&mut self, dort: &Artikel) {
        self.kopf.sicht = self.kopf.sicht.engere(&dort.kopf.sicht);
        self.kopf.mitglieder_verbergen |= dort.kopf.mitglieder_verbergen;
        // Absätze finden sich über ihre ID, ersatzweise über denselben Text.
        for absatz in &self.absaetze {
            let Some(id) = &absatz.id else { continue };
            let gleicher_text = dort.absaetze.iter().filter(|b| b.text.trim() == absatz.text.trim()).filter_map(|b| b.id.as_ref());
            for sicht in std::iter::once(id).chain(gleicher_text).filter_map(|i| dort.kopf.absaetze.get(i)?.sicht.as_ref()) {
                let e = self.kopf.absaetze.entry(id.clone()).or_default();
                e.sicht = Some(e.sicht.as_ref().map_or_else(|| sicht.clone(), |s| s.engere(sicht)));
            }
        }
        // Einzelne Angaben und Verbindungen haben keine Kennung, an der sie sich
        // zuordnen ließen. Hält `dort` davon etwas geheim, das hier anders
        // aussieht, bleibt der ganze Artikel solange bei der Spielleitung.
        let einzelnes = |k: &Kopf| {
            let kalender = crate::kalender::Kalenderregeln::aus_kopf(&k.weitere, &k.herkunft);
            serde_json::json!([k.felder, k.beziehungen, k.frueher, k.stammbaum.as_ref().map(|s| (&s.personen, &s.linien)), k.historik.as_ref().map(|h| &h.zeilen), kalender])
        };
        let (e1, e2) = (einzelnes(&self.kopf), einzelnes(&dort.kopf));
        if e1 != e2 && hat_sicht(&e2) {
            self.kopf.sicht = Sicht::Spielleiter;
        }
    }

    /// Der Artikel so, wie ihn der Betrachter sehen darf. `None`, wenn er ihn
    /// gar nicht sehen darf. Geheime Absätze und Angaben fehlen im Ergebnis
    /// vollständig, ebenso jeder Hinweis darauf, wer sonst was sieht.
    pub fn fuer(&self, betrachter: &Betrachter) -> Option<Artikel> {
        self.fuer_mit(betrachter, &|_| None, &|_, _| false, false)
    }

    /// Wie [`Artikel::fuer`], im Zusammenhang der ganzen Welt (P-14).
    /// `sicht` sagt zu einer Kennung, ob der Betrachter den Artikel sieht
    /// (`Some(true)`), ob es ihn gibt, aber nicht für ihn (`Some(false)`),
    /// oder `None`, wenn es keinen Artikel dazu gibt.
    ///
    /// Für Spieler gilt dann zusätzlich: Ein Verweis im Text auf einen
    /// Artikel, den sie nicht sehen, wird zu gewöhnlichem Text. Beziehungen,
    /// Feldwerte, Oberartikel, Familie und Kartenverweise auf solche Artikel
    /// fehlen, ebenso Personen im Stammbaum samt ihren Linien und Balken im
    /// Historikbaum. Ob es den Artikel nicht gibt, ob er im Papierkorb liegt
    /// oder geheim ist, macht keinen Unterschied. Von den
    /// Zusatzangaben bleiben nur Bildausschnitt, Kalenderregeln (ohne
    /// geheime Monde und Feste) und Kartenverweise.
    pub fn fuer_im(&self, betrachter: &Betrachter, sicht: &dyn Fn(&str) -> Option<bool>) -> Option<Artikel> {
        self.fuer_mit(betrachter, sicht, &|_, _| false, true)
    }

    /// Wie [`Artikel::fuer_im`]. `verweisfeld` sagt zu Kategorie und Feld, ob
    /// darin Artikel stehen; ohne Kategorie gilt es für irgendeine.
    pub(crate) fn fuer_welt(&self, betrachter: &Betrachter, sicht: &dyn Fn(&str) -> Option<bool>, verweisfeld: &dyn Fn(Option<&str>, &str) -> bool) -> Option<Artikel> {
        self.fuer_mit(betrachter, sicht, verweisfeld, true)
    }

    /// `streng`: Die ganze Welt ist bekannt, was `sicht` nicht kennt, gibt es nicht.
    fn fuer_mit(&self, betrachter: &Betrachter, sicht: &dyn Fn(&str) -> Option<bool>, verweisfeld: &dyn Fn(Option<&str>, &str) -> bool, streng: bool) -> Option<Artikel> {
        if !betrachter.darf_sehen(&self.kopf.sicht) {
            return None;
        }
        if betrachter.ist_spielleiter() {
            return Some(self.clone());
        }
        let darf = |sicht: &Option<Sicht>| sicht.as_ref().is_none_or(|s| betrachter.darf_sehen(s));
        let mut a = self.clone();

        // Für Stellen, an denen immer ein Artikel steht.
        let verborgen = |k: &str| match sicht(k.trim()) {
            Some(s) => !s,
            None => streng,
        };
        // Ein Feldwert kann auch freier Text sein: Als Verweis zählt er nur in
        // Verweisfeldern und nur, wenn er die Form einer Kennung hat.
        let wert_verborgen = |typ: Option<&str>, feld: &str, w: &str| {
            let w = w.trim();
            sicht(w) == Some(false) || (verborgen(w) && crate::kennung::Kennung::parse(w).is_ok() && verweisfeld(typ, feld))
        };
        let typ = self.kopf.typ.as_str();
        // Eine Liste, die nach einem solchen Artikel fragt, fände nichts.
        a.absaetze.retain(|absatz| {
            !crate::wiki::listen::ist_liste(&absatz.text)
                || crate::wiki::listen::Abfrage::lies(&absatz.text).map_or(true, |l| !l.bedingungen.iter().any(|b| wert_verborgen(l.kategorie.as_deref(), &b.feld, &b.wert)))
        });
        a.absaetze.retain(|absatz| match &absatz.id {
            Some(id) => self.kopf.absaetze.get(id).is_none_or(|angaben| darf(&angaben.sicht)),
            None => true,
        });
        let sichtbar: Vec<_> = a.absaetze.iter().filter_map(|x| x.id.clone()).collect();
        a.kopf.absaetze.retain(|id, _| sichtbar.contains(id));
        for angaben in a.kopf.absaetze.values_mut() {
            angaben.sicht = None;
        }
        a.kopf.absaetze.retain(|_, angaben| !angaben.ist_leer());

        for absatz in &mut a.absaetze {
            absatz.text = entlinke(&absatz.text, sicht);
        }
        a.kopf.felder.retain(|name, feld| match feld {
            Feld::Einfach(w) => entlinke_wert(w, sicht, &|t| wert_verborgen(Some(typ), name, t)),
            Feld::Angaben(liste) => {
                liste.retain_mut(|angabe| darf(&angabe.sicht) && entlinke_wert(&mut angabe.wert, sicht, &|t| wert_verborgen(Some(typ), name, t)));
                liste.iter_mut().for_each(|angabe| angabe.sicht = None);
                !liste.is_empty()
            }
        });
        a.kopf.beziehungen.retain(|b| darf(&b.sicht) && !verborgen(b.ziel.als_str()));
        a.kopf.beziehungen.iter_mut().for_each(|b| b.sicht = None);
        if a.kopf.uebergeordnet.as_ref().is_some_and(|o| verborgen(o.als_str())) {
            a.kopf.uebergeordnet = None;
        }
        // Was in diesem Artikel aufging, kennt nur, wer es vorher sehen durfte.
        a.kopf.frueher.retain(|f| darf(&f.sicht));
        a.kopf.frueher.iter_mut().for_each(|f| f.sicht = None);
        if let Some(baum) = &mut a.kopf.stammbaum {
            if baum.familie.as_ref().is_some_and(|f| verborgen(f.als_str())) {
                baum.familie = None;
            }
            baum.personen.retain(|p| darf(&p.sicht) && (crate::wiki::stammbaum::ist_platzhalter(&p.id) || !verborgen(&p.id)));
            baum.personen.iter_mut().for_each(|p| p.sicht = None);
            let da: Vec<String> = baum.personen.iter().map(|p| p.id.clone()).collect();
            baum.linien.retain(|l| darf(&l.sicht) && da.contains(&l.von) && da.contains(&l.nach));
            baum.linien.iter_mut().for_each(|l| l.sicht = None);
            // Ein Verweis-Pfeil zu einem geheimen Baum fehlt ganz.
            baum.weiter.retain(|w| !verborgen(w.baum.als_str()) && w.personen.iter().all(|p| da.contains(p)));
            // Ein geheimes Familienoberhaupt verrät sich nicht (Schritt 9).
            if baum.oberhaupt.as_ref().is_some_and(|o| !da.contains(o)) {
                baum.oberhaupt = None;
            }
        }
        if let Some(h) = &mut a.kopf.historik {
            // Geheime Zeilen fehlen samt allem, was unter ihnen hängt.
            let mut weg: Vec<String> = h.zeilen.iter().filter(|z| !darf(&z.sicht) || z.artikel.as_ref().is_some_and(|k| verborgen(k.als_str()))).map(|z| z.id.clone()).collect();
            loop {
                let mehr: Vec<String> = h.zeilen.iter().filter(|z| !weg.contains(&z.id) && z.unter.as_ref().is_some_and(|u| weg.contains(u))).map(|z| z.id.clone()).collect();
                if mehr.is_empty() {
                    break;
                }
                weg.extend(mehr);
            }
            h.zeilen.retain(|z| !weg.contains(&z.id));
            for z in &mut h.zeilen {
                z.sicht = None;
                z.eintraege.retain(|k| !verborgen(k.als_str()));
            }
            // Leere Reihen fallen weg: Eine Lücke verriete, dass dort ein
            // geheimer Balken liegt.
            let mut reihen: Vec<u32> = h.zeilen.iter().filter_map(|z| z.reihe).collect();
            reihen.sort_unstable();
            reihen.dedup();
            // Auch die gemerkte Stelle zählt nur die Reihen, die übrig sind.
            if let Some(s) = &mut h.start {
                let ab = s.y.max(0.0) as u32;
                s.y = if h.zeilen.iter().any(|z| z.reihe.is_none()) { 0.0 } else { reihen.partition_point(|r| *r < ab) as f64 };
            }
            for z in &mut h.zeilen {
                z.reihe = z.reihe.and_then(|r| reihen.binary_search(&r).ok()).map(|i| i as u32);
            }
        }

        // In der Fassung eines Spielers ist alles, was darin steht, für ihn
        // sichtbar; eine Freigabe an ihn zeigt sich nicht als „geheim“, und
        // keine Angabe verrät, wer sonst noch etwas sieht (Schritt 9).
        a.kopf.sicht = Sicht::Alle;
        // Unbekannte Angaben könnten Geheimes enthalten: im Zweifel weglassen.
        // Was die Ansicht braucht, bleibt (Frage 3 zu Schritt 4c).
        let kalender = crate::kalender::Kalenderregeln::aus_kopf(&self.kopf.weitere, &self.kopf.herkunft).map(|mut r| {
            let frei = |nur: bool, f: &Option<crate::sicht::Freigabe>| {
                !nur || f.as_ref().is_some_and(|f| betrachter.darf_sehen(&Sicht::Auswahl { spieler: f.spieler.clone(), gruppen: f.gruppen.clone() }))
            };
            r.monde.retain(|m| frei(m.nur_spielleitung, &m.freigabe));
            r.feste.retain(|f| frei(f.nur_spielleitung, &f.freigabe));
            for m in &mut r.monde {
                (m.nur_spielleitung, m.freigabe) = (false, None);
            }
            for f in &mut r.feste {
                (f.nur_spielleitung, f.freigabe) = (false, None);
            }
            r
        });
        let bildmitte = self.kopf.weitere.get("bildmitte").cloned();
        let karten: Option<Vec<String>> = self.kopf.weitere.get(KARTEN).and_then(Value::as_array).map(|l| {
            l.iter().filter_map(Value::as_str).filter(|k| !verborgen(k)).map(str::to_string).collect()
        });
        a.kopf.weitere.clear();
        a.kopf.herkunft.clear();
        if let Some(m) = bildmitte {
            a.kopf.weitere.insert("bildmitte".into(), m);
        }
        if let Some(r) = kalender.and_then(|r| serde_json::to_value(r).ok()) {
            a.kopf.weitere.insert("kalender".into(), r);
        }
        if let Some(k) = karten.filter(|k| !k.is_empty()) {
            a.kopf.weitere.insert(KARTEN.into(), serde_json::json!(k));
        }
        Some(a)
    }

    /// Der Artikel zum genannten Zeitpunkt der Welt: Absätze und Angaben, die
    /// dann nicht gelten, fehlen.
    pub fn zum_zeitpunkt(&self, zeitpunkt: &Weltdatum) -> Artikel {
        let gilt = |zeit: &Option<crate::zeit::Zeitraum>| zeit.as_ref().is_none_or(|z| z.gilt_am(zeitpunkt));
        let mut a = self.clone();
        a.absaetze.retain(|absatz| match &absatz.id {
            Some(id) => self.kopf.absaetze.get(id).is_none_or(|angaben| gilt(&angaben.zeit)),
            None => true,
        });
        a.kopf.felder.retain(|_, feld| match feld {
            Feld::Einfach(_) => true,
            Feld::Angaben(liste) => {
                liste.retain(|angabe| gilt(&angabe.zeit));
                !liste.is_empty()
            }
        });
        a
    }

    /// Gibt es den Gegenstand des Artikels zum genannten Zeitpunkt?
    pub fn besteht_am(&self, zeitpunkt: &Weltdatum) -> bool {
        self.kopf.zeit.as_ref().is_none_or(|z| z.gilt_am(zeitpunkt))
    }
}

/// Trennt `---`-Kopf und Text. Verträgt Windows-Zeilenenden.
fn trenne_kopf(inhalt: &str) -> Option<(String, &str)> {
    let mut zeilen = inhalt.split_inclusive('\n');
    if zeilen.next()?.trim_end() != "---" {
        return None;
    }
    let mut yaml = String::new();
    let mut gelesen = inhalt.split_inclusive('\n').next()?.len();
    for zeile in zeilen {
        gelesen += zeile.len();
        if matches!(zeile.trim_end(), "---" | "...") {
            return Some((yaml, &inhalt[gelesen..]));
        }
        yaml.push_str(zeile.trim_end_matches(['\n', '\r']));
        yaml.push('\n');
    }
    None
}
