//! Der Datensammler für den Jahresrückblick „Kaiserreich Wrapped“ und die
//! Wiki-Statistiken (Phase 3, Schritt 13, E-131).
//!
//! Gezählt wird still im Hintergrund, als kleine Tages- und Jahreszähler
//! statt einzelner Ereignisse:
//!
//! - aktive Zeit, nur solange ein Fenster der App vorne ist,
//! - gelesene Artikel (ab etwa 10 Sekunden aktiv offen) mit Lesezeit und Kategorie,
//! - angelegte Notizen und gespeicherte Artikel (Lese-Ecke, Ordner),
//! - Tage, an denen der Kalender offen war,
//! - für später: geöffnete und geänderte Charakterbögen, Höchstwerte.
//!
//! Daraus ergeben sich Streak-Tage (ab 5 Minuten aktiv), entdeckte Artikel,
//! meistgelesene Artikel und Kategorien.
//!
//! Jedes Gerät zählt für sich und hebt seinen Teil unter seiner eigenen
//! Kennung auf. Beim Zusammenführen mit dem Stand vom Server gewinnt je
//! Gerät der weitergezählte Teil, nie wird etwas doppelt addiert. Die Datei
//! liegt in `.app/` und reist darum nicht mit dem Geräteabgleich (12f): Die
//! Zähler reisen verschlossen über den Dienst (siehe `dienst/src/zaehler.rs`).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel};

pub const DATEI: &str = "zaehler.json";
/// So lange muss ein Artikel aktiv offen sein, bis er als gelesen zählt.
pub const LESEN_AB_SEKUNDEN: u64 = 10;
/// So viele Sekunden aktiv machen einen Streak-Tag.
pub const STREAK_AB_SEKUNDEN: u64 = 5 * 60;

/// Ein Tag in der Uhr dieses Geräts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    #[serde(default, skip_serializing_if = "ist_null")]
    pub sekunden: u64,
    #[serde(default, skip_serializing_if = "ist_null32")]
    pub lesungen: u32,
    #[serde(default, skip_serializing_if = "ist_null32")]
    pub notizen: u32,
    #[serde(default, skip_serializing_if = "ist_null32")]
    pub gespeichert: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kalender: bool,
    /// Füllt die Charakterbogen-Phase.
    #[serde(default, skip_serializing_if = "ist_null32")]
    pub boegen_geoeffnet: u32,
    #[serde(default, skip_serializing_if = "ist_null32")]
    pub boegen_geaendert: u32,
}

fn ist_null(n: &u64) -> bool {
    *n == 0
}
fn ist_null32(n: &u32) -> bool {
    *n == 0
}

/// Wie oft und wie lange ein Artikel gelesen wurde.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lesung {
    pub titel: String,
    pub typ: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unter: Option<String>,
    pub lesungen: u32,
    pub sekunden: u64,
}

/// Ein Kalenderjahr der echten Welt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Jahr {
    /// Schlüssel: Tag als JJJJ-MM-TT.
    #[serde(default)]
    pub tage: BTreeMap<String, Tag>,
    /// Schlüssel: `<Arbeitsbereich>/<Artikel>`.
    #[serde(default)]
    pub artikel: BTreeMap<String, Lesung>,
    /// Höchstwerte wie Max-Leben; füllt die Charakterbogen-Phase.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hoechstwerte: BTreeMap<String, i64>,
}

/// Was ein Gerät gezählt hat.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Geraeteteil {
    /// Steigt mit jeder Änderung; beim Zusammenführen gewinnt der höhere.
    pub stand: u64,
    #[serde(default)]
    pub jahre: BTreeMap<String, Jahr>,
}

/// Alle Zähler eines Kontos, je Gerät.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zaehlerstand {
    #[serde(default)]
    pub geraete: BTreeMap<String, Geraeteteil>,
}

/// Die Datei auf diesem Gerät.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zaehlerdatei {
    /// Die Kennung dieses Geräts für die Zähler.
    pub ich: String,
    /// Für wen gezählt wird: die Kennung des Spielerkontos oder „spielleitung“.
    #[serde(default)]
    pub konto: String,
    /// Der Schalter der Spielleitung, wie ihn der Dienst zuletzt nannte.
    #[serde(default = "an")]
    pub sammeln: bool,
    /// Der Stand, den der Dienst zuletzt bekam (zum Vergleich, ob er Neues braucht).
    #[serde(default)]
    pub gesendet: u64,
    #[serde(default)]
    pub stand: Zaehlerstand,
    /// Die zuletzt gelesenen Artikel je Arbeitsbereich, der neueste zuerst
    /// (0.5.3). Nur Kennungen, und sie verlassen dieses Gerät nicht.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub zuletzt: BTreeMap<String, Vec<String>>,
}

/// So viele zuletzt gelesene Artikel merkt sich die App je Arbeitsbereich.
/// Etwas mehr, als sie zeigt: Gelöschte und der offene fallen heraus.
pub const ZULETZT_MAX: usize = 30;

fn an() -> bool {
    true
}

/// Was es zu zählen gibt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ereignis {
    /// Aktive Sekunden, Fenster vorne.
    Aktiv(u64),
    /// Ein Artikel war so viele Sekunden aktiv offen; `neu` beim ersten
    /// Überschreiten der Lese-Schwelle in einem Öffnen.
    Gelesen { bereich: String, kennung: String, titel: String, typ: String, unter: Option<String>, sekunden: u64, neu: bool },
    Notiz,
    Gespeichert,
    Kalender,
}

/// Der Tag und das Jahr zu einem Zeitpunkt nach der Uhr dieses Geräts.
pub fn tag_und_jahr(zeit: jiff::Timestamp) -> (String, String) {
    let tag = crate::nutzung::tag_von(zeit);
    let jahr = tag[..4].to_string();
    (tag, jahr)
}

impl Geraeteteil {
    fn zaehle(&mut self, tag: &str, jahr: &str, e: &Ereignis) {
        let j = self.jahre.entry(jahr.to_string()).or_default();
        let t = j.tage.entry(tag.to_string()).or_default();
        match e {
            Ereignis::Aktiv(s) => t.sekunden = t.sekunden.saturating_add(*s),
            Ereignis::Notiz => t.notizen = t.notizen.saturating_add(1),
            Ereignis::Gespeichert => t.gespeichert = t.gespeichert.saturating_add(1),
            Ereignis::Kalender => t.kalender = true,
            Ereignis::Gelesen { bereich, kennung, titel, typ, unter, sekunden, neu } => {
                if *neu {
                    t.lesungen = t.lesungen.saturating_add(1);
                }
                let l = j.artikel.entry(format!("{bereich}/{kennung}")).or_default();
                l.titel.clone_from(titel);
                l.typ.clone_from(typ);
                l.unter.clone_from(unter);
                l.sekunden = l.sekunden.saturating_add(*sekunden);
                if *neu {
                    l.lesungen = l.lesungen.saturating_add(1);
                }
            }
        }
        self.stand += 1;
    }
}

impl Zaehlerstand {
    /// Führt zwei Stände zusammen: je Gerät gewinnt der weitergezählte Teil.
    pub fn fuehre_zusammen(&mut self, anderer: &Zaehlerstand) {
        for (geraet, teil) in &anderer.geraete {
            match self.geraete.get(geraet) {
                Some(mein) if mein.stand >= teil.stand => {}
                _ => {
                    self.geraete.insert(geraet.clone(), teil.clone());
                }
            }
        }
    }

    /// Ein Jahr über alle Geräte zusammengezählt.
    pub fn jahr(&self, jahr: &str) -> Jahr {
        let mut aus = Jahr::default();
        for teil in self.geraete.values() {
            let Some(j) = teil.jahre.get(jahr) else { continue };
            for (tag, t) in &j.tage {
                let a = aus.tage.entry(tag.clone()).or_default();
                a.sekunden += t.sekunden;
                a.lesungen += t.lesungen;
                a.notizen += t.notizen;
                a.gespeichert += t.gespeichert;
                a.kalender |= t.kalender;
                a.boegen_geoeffnet += t.boegen_geoeffnet;
                a.boegen_geaendert += t.boegen_geaendert;
            }
            for (k, l) in &j.artikel {
                let a = aus.artikel.entry(k.clone()).or_default();
                if a.titel.is_empty() {
                    a.titel.clone_from(&l.titel);
                    a.typ.clone_from(&l.typ);
                    a.unter.clone_from(&l.unter);
                }
                a.lesungen += l.lesungen;
                a.sekunden += l.sekunden;
            }
            for (k, w) in &j.hoechstwerte {
                let a = aus.hoechstwerte.entry(k.clone()).or_insert(*w);
                *a = (*a).max(*w);
            }
        }
        aus
    }

    /// Alle Jahre, die irgendein Gerät kennt.
    pub fn jahre(&self) -> BTreeSet<String> {
        self.geraete.values().flat_map(|t| t.jahre.keys().cloned()).collect()
    }

    /// Alle Jahre zusammen, etwa für „meistgelesen“ in der Statistik.
    pub fn alles(&self) -> Jahr {
        let mut summe = Zaehlerstand::default();
        for (geraet, teil) in &self.geraete {
            let mut eins = Geraeteteil { stand: teil.stand, jahre: BTreeMap::new() };
            let mut j = Jahr::default();
            for jahr in teil.jahre.values() {
                for (tag, t) in &jahr.tage {
                    j.tage.insert(tag.clone(), t.clone());
                }
                for (k, l) in &jahr.artikel {
                    let a = j.artikel.entry(k.clone()).or_default();
                    if a.titel.is_empty() {
                        a.titel.clone_from(&l.titel);
                        a.typ.clone_from(&l.typ);
                        a.unter.clone_from(&l.unter);
                    }
                    a.lesungen += l.lesungen;
                    a.sekunden += l.sekunden;
                }
            }
            eins.jahre.insert("alle".into(), j);
            summe.geraete.insert(geraet.clone(), eins);
        }
        summe.jahr("alle")
    }
}

/// Die Werte eines Jahres, wie sie Wrapped, die Rangliste und die
/// Gesamtansicht brauchen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Jahreswerte {
    pub jahr: String,
    pub sekunden: u64,
    /// Lesungen insgesamt (ein Artikel dreimal gelesen zählt dreimal).
    pub lesungen: u64,
    /// Verschiedene Artikel, die gelesen wurden.
    pub gelesene_artikel: usize,
    pub notizen: u64,
    pub gespeichert: u64,
    pub kalendertage: usize,
    pub streak_tage: usize,
    pub laengste_streak: usize,
    pub meistgelesen: Vec<Gelesen>,
    /// Lesungen je Kategorie, die meisten zuerst.
    pub kategorien: Vec<(String, u64)>,
    pub boegen_geoeffnet: u64,
    pub boegen_geaendert: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gelesen {
    pub bereich: String,
    pub kennung: String,
    pub titel: String,
    pub typ: String,
    pub lesungen: u32,
    pub sekunden: u64,
}

/// Die längste Folge aufeinanderfolgender Tage aus einer geordneten Menge.
fn laengste_folge(tage: &[&String]) -> usize {
    let datum = |t: &str| t.parse::<jiff::civil::Date>().ok();
    let (mut beste, mut lauf, mut vorher): (usize, usize, Option<jiff::civil::Date>) = (0, 0, None);
    for t in tage {
        let Some(d) = datum(t) else { continue };
        lauf = match vorher.and_then(|v| v.tomorrow().ok()) {
            Some(m) if m == d => lauf + 1,
            _ => 1,
        };
        beste = beste.max(lauf);
        vorher = Some(d);
    }
    beste
}

impl Jahr {
    pub fn werte(&self, jahr: &str, oben: usize) -> Jahreswerte {
        let mut w = Jahreswerte { jahr: jahr.to_string(), ..Default::default() };
        for t in self.tage.values() {
            w.sekunden += t.sekunden;
            w.lesungen += u64::from(t.lesungen);
            w.notizen += u64::from(t.notizen);
            w.gespeichert += u64::from(t.gespeichert);
            w.boegen_geoeffnet += u64::from(t.boegen_geoeffnet);
            w.boegen_geaendert += u64::from(t.boegen_geaendert);
        }
        w.kalendertage = self.tage.values().filter(|t| t.kalender).count();
        let streak: Vec<&String> = self.tage.iter().filter(|(_, t)| t.sekunden >= STREAK_AB_SEKUNDEN).map(|(k, _)| k).collect();
        w.streak_tage = streak.len();
        w.laengste_streak = laengste_folge(&streak);
        let gelesen: Vec<(&String, &Lesung)> = self.artikel.iter().filter(|(_, l)| l.lesungen > 0).collect();
        w.gelesene_artikel = gelesen.len();
        let mut je_kat: BTreeMap<String, u64> = BTreeMap::new();
        for (_, l) in &gelesen {
            *je_kat.entry(l.typ.clone()).or_default() += u64::from(l.lesungen);
        }
        let mut kat: Vec<(String, u64)> = je_kat.into_iter().collect();
        kat.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        w.kategorien = kat;
        let mut oben_liste = gelesen;
        oben_liste.sort_by(|a, b| b.1.lesungen.cmp(&a.1.lesungen).then_with(|| b.1.sekunden.cmp(&a.1.sekunden)).then_with(|| a.0.cmp(b.0)));
        w.meistgelesen = oben_liste
            .into_iter()
            .take(oben)
            .map(|(k, l)| {
                let (bereich, kennung) = k.split_once('/').unwrap_or(("", k));
                Gelesen { bereich: bereich.into(), kennung: kennung.into(), titel: l.titel.clone(), typ: l.typ.clone(), lesungen: l.lesungen, sekunden: l.sekunden }
            })
            .collect();
        w
    }

    /// Die verschiedenen Artikel, die gelesen wurden, als `<Bereich>/<Artikel>`.
    pub fn entdeckt(&self) -> BTreeSet<&String> {
        self.artikel.iter().filter(|(_, l)| l.lesungen > 0).map(|(k, _)| k).collect()
    }
}

/// Was zwischen zwei Fassungen einer Lese-Ecke neu ist: angelegte Notizen
/// und gespeicherte Artikel (Favoriten und Einträge in Ordnern).
pub fn neu_in_lese_ecke(vorher: &crate::leseecke::LeseEcke, nachher: &crate::leseecke::LeseEcke) -> (u32, u32) {
    let alte: BTreeSet<&str> = vorher.notizen.iter().map(|n| n.id.as_str()).collect();
    let notizen = nachher.notizen.iter().filter(|n| n.id.is_empty() || !alte.contains(n.id.as_str())).count();
    let gespeichert = |e: &crate::leseecke::LeseEcke| -> BTreeSet<(String, String)> {
        e.favoriten.iter().map(|f| (String::new(), f.clone())).chain(e.ordner.iter().flat_map(|o| o.artikel.iter().map(|a| (o.name.clone(), a.clone())))).collect()
    };
    let alt = gespeichert(vorher);
    let neu = gespeichert(nachher).difference(&alt).count();
    (notizen as u32, neu as u32)
}

// ---------- Verschließen für den Dienst ----------

fn zweck(konto: &str) -> Vec<u8> {
    format!("kaiserreich-zaehler\0{konto}").into_bytes()
}

/// Verschließt einen Stand für den Dienst. `konto` ist die Kennung des
/// Spielerkontos oder „spielleitung“; der Schlüssel dessen Kontoschlüssel
/// bzw. der Schlüssel der Spielleitung.
pub fn versiegle(schluessel: &Schluessel, konto: &str, stand: &Zaehlerstand) -> String {
    let klar = serde_json::to_vec(stand).unwrap_or_default();
    hex(&krypto::versiegle(schluessel, &klar, &zweck(konto)))
}

pub fn oeffne(schluessel: &Schluessel, konto: &str, daten: &str) -> Option<Zaehlerstand> {
    let bytes = aus_hex(daten)?;
    serde_json::from_slice(&krypto::entsiegle(schluessel, &bytes, &zweck(konto))?).ok()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn aus_hex(t: &str) -> Option<Vec<u8>> {
    if !t.len().is_multiple_of(2) {
        return None;
    }
    (0..t.len()).step_by(2).map(|i| u8::from_str_radix(t.get(i..i + 2)?, 16).ok()).collect()
}

// ---------- Datei auf diesem Gerät ----------

impl Datenordner {
    fn zaehlerpfad(&self) -> std::path::PathBuf {
        self.wurzel.join(".app").join(DATEI)
    }

    /// Die Zähler dieses Geräts für `konto`. Gehört die Datei einem anderen
    /// Konto (ein anderer Spieler am selben Datenordner), beginnt sie neu.
    pub fn lies_zaehler(&self, konto: &str) -> Zaehlerdatei {
        let d: Option<Zaehlerdatei> = crate::ablage::lies_bytes(&self.zaehlerpfad()).ok().and_then(|b| serde_json::from_slice(&b).ok());
        match d {
            Some(d) if d.konto == konto && !d.ich.is_empty() => d,
            _ => Zaehlerdatei { ich: Kennung::neu().als_str().to_string(), konto: konto.to_string(), sammeln: true, gesendet: 0, stand: Zaehlerstand::default(), zuletzt: BTreeMap::new() },
        }
    }

    pub fn schreibe_zaehler(&self, d: &Zaehlerdatei) -> Ergebnis<()> {
        let pfad = self.zaehlerpfad();
        if let Some(o) = pfad.parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        let json = serde_json::to_vec(d).map_err(|e| Fehler::Dienst { grund: e.to_string() })?;
        crate::ablage::schreibe_atomar(&pfad, &json)
    }
}

impl Zaehlerdatei {
    /// Zählt ein Ereignis zum Teil dieses Geräts.
    pub fn zaehle(&mut self, zeit: jiff::Timestamp, e: &Ereignis) {
        if !self.sammeln {
            return;
        }
        let (tag, jahr) = tag_und_jahr(zeit);
        let ich = self.ich.clone();
        self.stand.geraete.entry(ich).or_default().zaehle(&tag, &jahr, e);
    }

    /// Merkt sich einen Artikel als zuletzt gelesen, auch wenn nicht gezählt wird.
    pub fn merke_gelesen(&mut self, bereich: &str, kennung: &str) {
        let liste = self.zuletzt.entry(bereich.to_string()).or_default();
        liste.retain(|k| k != kennung);
        liste.insert(0, kennung.to_string());
        liste.truncate(ZULETZT_MAX);
    }

    /// Wie weit der Teil dieses Geräts gezählt ist.
    pub fn mein_stand(&self) -> u64 {
        self.stand.geraete.get(&self.ich).map_or(0, |t| t.stand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zeit(t: &str) -> jiff::Timestamp {
        format!("{t}T12:00:00Z").parse().unwrap()
    }

    fn gelesen(k: &str, s: u64, neu: bool) -> Ereignis {
        Ereignis::Gelesen { bereich: "b".into(), kennung: k.into(), titel: k.into(), typ: "lebewesen".into(), unter: None, sekunden: s, neu }
    }

    fn datei(ich: &str) -> Zaehlerdatei {
        Zaehlerdatei { ich: ich.into(), konto: "bena".into(), sammeln: true, ..Default::default() }
    }

    #[test]
    fn dreimal_gelesen_ergibt_drei_lesungen_und_die_summe_der_zeit() {
        let mut d = datei("a");
        for _ in 0..3 {
            d.zaehle(zeit("2027-03-01"), &gelesen("berta", 12, true));
            d.zaehle(zeit("2027-03-01"), &gelesen("berta", 20, false));
        }
        let w = d.stand.jahr("2027").werte("2027", 5);
        assert_eq!(w.lesungen, 3);
        assert_eq!(w.gelesene_artikel, 1);
        assert_eq!((w.meistgelesen[0].lesungen, w.meistgelesen[0].sekunden), (3, 96));
        assert_eq!(w.kategorien, [("lebewesen".to_string(), 3)]);
    }

    #[test]
    fn streak_ab_fuenf_minuten_und_die_laengste_folge() {
        let mut d = datei("a");
        for (tag, s) in [("2027-01-01", 300), ("2027-01-02", 400), ("2027-01-03", 240), ("2027-01-04", 300), ("2027-01-05", 300), ("2027-01-06", 301)] {
            d.zaehle(zeit(tag), &Ereignis::Aktiv(s));
        }
        d.zaehle(zeit("2027-01-02"), &Ereignis::Kalender);
        d.zaehle(zeit("2027-01-02"), &Ereignis::Kalender);
        d.zaehle(zeit("2027-01-02"), &Ereignis::Notiz);
        d.zaehle(zeit("2027-01-05"), &Ereignis::Gespeichert);
        let w = d.stand.jahr("2027").werte("2027", 5);
        assert_eq!(w.streak_tage, 5, "der Tag mit 4 Minuten zählt nicht");
        assert_eq!(w.laengste_streak, 3);
        assert_eq!((w.kalendertage, w.notizen, w.gespeichert), (1, 1, 1));
        assert_eq!(w.sekunden, 1841);
    }

    #[test]
    fn zwei_geraete_werden_zusammengefuehrt_ohne_doppelt_zu_zaehlen() {
        let mut pc = datei("pc");
        let mut stick = datei("stick");
        pc.zaehle(zeit("2027-02-01"), &Ereignis::Aktiv(200));
        stick.zaehle(zeit("2027-02-01"), &Ereignis::Aktiv(200));
        stick.zaehle(zeit("2027-02-01"), &gelesen("kurt", 11, true));
        // Der PC holt den Stand vom Server, in dem der Stick schon steht, zweimal.
        let server = stick.stand.clone();
        pc.stand.fuehre_zusammen(&server);
        pc.stand.fuehre_zusammen(&server);
        let w = pc.stand.jahr("2027").werte("2027", 5);
        assert_eq!(w.sekunden, 400);
        assert_eq!(w.streak_tage, 1, "beide Geräte zusammen machen den Tag voll");
        assert_eq!(w.gelesene_artikel, 1);
        // Ein älterer Stand des Sticks überschreibt den neueren nicht.
        let mut alt = Zaehlerstand::default();
        alt.geraete.insert("stick".into(), Geraeteteil { stand: 1, jahre: BTreeMap::new() });
        pc.stand.fuehre_zusammen(&alt);
        assert_eq!(pc.stand.jahr("2027").werte("2027", 5).sekunden, 400);
    }

    #[test]
    fn zuletzt_gelesenes_steht_vorn_und_reist_nicht_mit() {
        let mut d = datei("a");
        d.sammeln = false;
        for k in ["a", "b", "a"] {
            d.merke_gelesen("welt", k);
        }
        assert_eq!(d.zuletzt["welt"], ["a", "b"]);
        for i in 0..40 {
            d.merke_gelesen("welt", &i.to_string());
        }
        assert_eq!(d.zuletzt["welt"].len(), ZULETZT_MAX);
        assert_eq!(d.stand, Zaehlerstand::default(), "nur der Stand geht zum Server");
    }

    #[test]
    fn ausgeschaltet_zaehlt_nichts_und_jahre_bleiben_getrennt() {
        let mut d = datei("a");
        d.zaehle(zeit("2026-12-30"), &Ereignis::Aktiv(60));
        d.zaehle(zeit("2027-01-01"), &Ereignis::Aktiv(60));
        assert_eq!(d.stand.jahre().into_iter().collect::<Vec<_>>(), ["2026", "2027"]);
        assert_eq!(d.stand.jahr("2027").werte("2027", 5).sekunden, 60);
        assert_eq!(d.stand.alles().werte("alle", 5).sekunden, 120);
        d.sammeln = false;
        d.zaehle(zeit("2027-01-01"), &Ereignis::Aktiv(60));
        assert_eq!(d.stand.jahr("2027").werte("2027", 5).sekunden, 60);
    }

    #[test]
    fn verschlossen_nur_mit_dem_richtigen_schluessel_und_konto() {
        let mut d = datei("a");
        d.zaehle(zeit("2027-02-01"), &gelesen("geheimer-titel", 30, true));
        let s = krypto::Schluessel::neu();
        let v = versiegle(&s, "bena", &d.stand);
        assert!(!v.contains(&hex(b"geheimer-titel")));
        assert_eq!(oeffne(&s, "bena", &v), Some(d.stand.clone()));
        assert_eq!(oeffne(&s, "cora", &v), None);
        assert_eq!(oeffne(&krypto::Schluessel::neu(), "bena", &v), None);
    }
}
