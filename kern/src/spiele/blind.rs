//! Blindranking (0.6.24): zufällige Artikel, die einzeln erscheinen und sofort
//! ihren festen Platz bekommen. Ohne Wertung; fertige Listen bleiben auf
//! diesem Gerät. Ein Code gibt dieselben Artikel samt der eigenen Liste weiter.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::Spielefassung;
use super::stand::{Bereichsstand, Nachschlag, nein};
use crate::fehler::Ergebnis;
use crate::{base64, krypto};

pub const ANZAHLEN: [usize; 3] = [5, 10, 20];
pub const HOECHSTENS_GRUPPEN: usize = 6;
const LAENGSTES_MOTTO: usize = 80;
const VORSATZ: &str = "BLIND-";
const ZWECK: &[u8] = b"kaiserreich-blindranking";
/// So viel von der Prüfsumme einer Kennung steht im Code.
const KURZ: usize = 6;

/// Eine Kategorie, oder nur eine ihrer Unter-Kategorien.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blindgruppe {
    pub typ: String,
    #[serde(default)]
    pub unter: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fremdliste {
    pub name: String,
    /// Je Artikel sein Platz, ab 0.
    pub plaetze: Vec<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Blindliste {
    #[serde(default)]
    pub id: String,
    /// Der Tag, an dem sie fertig wurde.
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub motto: String,
    /// In der Reihenfolge, in der sie erscheinen.
    pub artikel: Vec<String>,
    /// Je schon gezeigtem Artikel sein Platz, ab 0.
    pub plaetze: Vec<usize>,
    #[serde(default)]
    pub fremd: Option<Fremdliste>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Blindstand {
    pub lauf: Option<Blindliste>,
    /// Die neueste zuerst.
    pub listen: Vec<Blindliste>,
}

/// Schließt die Lücke, die `weg` lässt.
fn rueck(plaetze: &mut [usize], weg: usize) {
    for p in plaetze.iter_mut().filter(|p| **p > weg) {
        *p -= 1;
    }
}

impl Blindliste {
    fn fertig(&self) -> bool {
        self.plaetze.len() == self.artikel.len()
    }

    /// Nimmt heraus, was nicht mehr alle sehen dürfen oder es nicht mehr gibt.
    fn bereinige(&mut self, bleibt: &dyn Fn(&str) -> bool) {
        for i in (0..self.artikel.len()).rev() {
            if bleibt(&self.artikel[i]) {
                continue;
            }
            // Ein noch nicht gezeigter Artikel nimmt den letzten freien Platz mit.
            let weg = if i < self.plaetze.len() { Some(self.plaetze.remove(i)) } else { (0..self.artikel.len()).rev().find(|p| !self.plaetze.contains(p)) };
            if let Some(weg) = weg {
                rueck(&mut self.plaetze, weg);
            }
            if let Some(f) = &mut self.fremd {
                let weg = f.plaetze.remove(i);
                rueck(&mut f.plaetze, weg);
            }
            self.artikel.remove(i);
        }
    }

    fn geordnet<'a>(&'a self, plaetze: &[usize]) -> Vec<&'a String> {
        let mut v: Vec<_> = plaetze.iter().zip(&self.artikel).collect();
        v.sort_by_key(|(p, _)| **p);
        v.into_iter().map(|(_, k)| k).collect()
    }
}

/// Alle Artikel der gewählten Gruppen, jeder einmal.
fn topf(f: &Spielefassung, gruppen: &[Blindgruppe], n: &Nachschlag) -> Vec<String> {
    let mut aus = BTreeSet::new();
    for g in gruppen {
        for (unter, liste) in f.artikel.get(&g.typ).into_iter().flatten() {
            if g.unter.as_ref().is_none_or(|u| u == unter) {
                aus.extend(liste.iter().filter(|k| (n.titel)(k).is_some()).cloned());
            }
        }
    }
    aus.into_iter().collect()
}

/// Wie viele Artikel eine Auswahl hergibt.
pub fn verfuegbar(f: &Spielefassung, gruppen: &[Blindgruppe], n: &Nachschlag) -> usize {
    topf(f, gruppen, n).len()
}

fn kurz(schluessel: &str, kennung: &str) -> [u8; KURZ] {
    let h = Sha256::new().chain_update(schluessel.as_bytes()).chain_update([0]).chain_update(kennung.as_bytes()).finalize();
    std::array::from_fn(|i| h[i])
}

impl Spielefassung {
    fn blindcode(&self, l: &Blindliste, name: &str) -> Option<String> {
        let motto = l.motto.as_bytes();
        let mut b = vec![1, u8::try_from(l.artikel.len()).ok()?, u8::try_from(motto.len()).ok()?];
        for (k, p) in l.artikel.iter().zip(&l.plaetze) {
            b.extend(kurz(&self.schluessel, k));
            b.push(u8::try_from(*p).ok()?);
        }
        b.extend(motto);
        b.extend(name.as_bytes());
        Some(format!("{VORSATZ}{}", base64::kodiere(&krypto::versiegle(&self.ergebnisschluessel()?, &b, ZWECK))))
    }

    /// Fremde Eingabe: Alles wird geprüft, bevor es gilt.
    fn lies_blindcode(&self, code: &str) -> Option<Blindliste> {
        let code: String = code.chars().filter(|c| !c.is_whitespace()).take(4000).collect();
        let b = krypto::entsiegle(&self.ergebnisschluessel()?, &base64::dekodiere(code.strip_prefix(VORSATZ)?)?, ZWECK)?;
        let (kopf, rest) = b.split_at_checked(3)?;
        let (anzahl, motto) = (kopf[1] as usize, kopf[2] as usize);
        if kopf[0] != 1 || anzahl == 0 || anzahl > ANZAHLEN[2] {
            return None;
        }
        let (paare, text) = rest.split_at_checked(anzahl * (KURZ + 1))?;
        let (motto, name) = text.split_at_checked(motto)?;
        let bekannt: BTreeMap<[u8; KURZ], &String> = self.artikel.values().flat_map(BTreeMap::values).flatten().map(|k| (kurz(&self.schluessel, k), k)).collect();
        let mut l = Blindliste { motto: String::from_utf8(motto.to_vec()).ok()?, ..Default::default() };
        let mut plaetze = Vec::new();
        for p in paare.chunks_exact(KURZ + 1) {
            // Was hier nicht mehr alle sehen dürfen, bekommt eine leere Kennung und fällt gleich weg.
            l.artikel.push(bekannt.get(&p[..KURZ]).map(|k| k.to_string()).unwrap_or_default());
            plaetze.push(p[KURZ] as usize);
        }
        if plaetze.iter().collect::<HashSet<_>>().len() != anzahl || plaetze.iter().any(|p| *p >= anzahl) {
            return None;
        }
        let name: String = String::from_utf8(name.to_vec()).ok()?.chars().take(80).collect();
        l.fremd = Some(Fremdliste { name, plaetze });
        Some(l)
    }
}

fn motto(text: &str) -> String {
    // Im Code steht die Länge in einem Byte.
    let mut m: String = text.trim().chars().filter(|c| !c.is_control()).take(LAENGSTES_MOTTO).collect();
    while m.len() > 255 {
        m.pop();
    }
    m
}

impl Bereichsstand {
    /// Eine neue Runde. Eine angefangene wird verworfen.
    pub fn beginne_blind(&mut self, f: &Spielefassung, gruppen: &[Blindgruppe], anzahl: usize, text: &str, n: &Nachschlag) -> Ergebnis<()> {
        if gruppen.is_empty() || gruppen.len() > HOECHSTENS_GRUPPEN || !ANZAHLEN.contains(&anzahl) {
            return nein("Wähle ein bis sechs Kategorien und 5, 10 oder 20 Artikel.");
        }
        let mut artikel = topf(f, gruppen, n);
        if artikel.len() < anzahl {
            return nein(&format!("Diese Auswahl hat nur {} Artikel.", artikel.len()));
        }
        super::mische(&mut artikel);
        artikel.truncate(anzahl);
        self.blind.lauf = Some(Blindliste { motto: motto(text), artikel, ..Default::default() });
        Ok(())
    }

    /// Dieselben Artikel in derselben Reihenfolge wie bei jemand anderem.
    pub fn beginne_blind_mit(&mut self, f: &Spielefassung, code: &str, n: &Nachschlag) -> Ergebnis<()> {
        let Some(mut l) = f.lies_blindcode(code) else { return nein("Dieser Code passt nicht zu eurer Welt oder ist unvollständig.") };
        l.motto = motto(&l.motto);
        l.bereinige(&|k| (n.titel)(k).is_some());
        if l.artikel.is_empty() {
            return nein("Von diesen Artikeln ist keiner mehr für alle sichtbar.");
        }
        self.blind.lauf = Some(l);
        Ok(())
    }

    /// Setzt den gezeigten Artikel auf `platz`. `schritt` ist der Artikel, den
    /// die Seite zeigt: Ein doppelter Klick setzt nicht den nächsten.
    pub fn setze_blind(&mut self, f: &Spielefassung, schritt: usize, platz: usize, heute: &str, n: &Nachschlag) -> Ergebnis<()> {
        self.bereinige_blind(f, n);
        let Some(l) = &mut self.blind.lauf else { return nein("Gerade läuft kein Blindranking.") };
        if l.plaetze.len() != schritt {
            return Ok(());
        }
        if platz >= l.artikel.len() || l.plaetze.contains(&platz) {
            return nein("Dieser Platz ist schon vergeben.");
        }
        l.plaetze.push(platz);
        self.schliesse_blind_ab(heute);
        Ok(())
    }

    fn schliesse_blind_ab(&mut self, heute: &str) {
        if let Some(mut l) = self.blind.lauf.take_if(|l| l.fertig()) {
            if l.artikel.is_empty() {
                return;
            }
            l.id = crate::kennung::Kennung::neu().als_str().to_string();
            l.tag = heute.into();
            self.blind.listen.insert(0, l);
        }
    }

    pub fn verwirf_blind(&mut self) {
        self.blind.lauf = None;
    }

    pub fn loesche_blind(&mut self, id: &str) {
        self.blind.listen.retain(|l| l.id != id);
    }

    /// Nur in der laufenden Runde. Fertige Listen blendet erst die Ansicht
    /// aus: Wird ein Artikel wieder sichtbar, ist er auch dort wieder da.
    fn bereinige_blind(&mut self, f: &Spielefassung, n: &Nachschlag) {
        let offen = sichtbare(f);
        if let Some(l) = &mut self.blind.lauf {
            l.bereinige(&|k| offen.contains(k) && (n.titel)(k).is_some());
        }
    }

    /// Bringt die laufende Runde auf den Stand der Welt. Fällt der letzte
    /// offene Artikel weg, ist sie fertig.
    pub fn frische_blind(&mut self, f: &Spielefassung, heute: &str, n: &Nachschlag) {
        self.bereinige_blind(f, n);
        self.schliesse_blind_ab(heute);
    }
}

fn sichtbare(f: &Spielefassung) -> HashSet<&str> {
    f.artikel.values().flat_map(BTreeMap::values).flatten().map(String::as_str).collect()
}

// ---------- Ansicht ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Blindkarte {
    pub kennung: String,
    pub titel: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Blindlauf {
    pub motto: String,
    /// Wie viele schon liegen.
    pub schritt: usize,
    /// Je Platz, was dort liegt.
    pub plaetze: Vec<Option<Blindkarte>>,
    pub aktuell: Option<Blindkarte>,
    /// Mit wem am Ende verglichen wird.
    pub gegen: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fremdansicht {
    pub name: String,
    pub plaetze: Vec<Blindkarte>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listenansicht {
    pub id: String,
    pub tag: String,
    pub motto: String,
    pub plaetze: Vec<Blindkarte>,
    pub fremd: Option<Fremdansicht>,
    /// Zum Kopieren.
    pub text: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Blindansicht {
    pub lauf: Option<Blindlauf>,
    pub listen: Vec<Listenansicht>,
}

/// `name` steht im Code, damit der andere weiß, mit wem er sich vergleicht.
pub fn ansicht(f: &Spielefassung, s: &Blindstand, name: &str, n: &Nachschlag) -> Blindansicht {
    let offen = sichtbare(f);
    let karte = |k: &String| Blindkarte { kennung: k.clone(), titel: (n.titel)(k).unwrap_or_default() };
    let lauf = s.lauf.as_ref().map(|l| {
        let mut plaetze = vec![None; l.artikel.len()];
        for (p, k) in l.plaetze.iter().zip(&l.artikel) {
            plaetze[*p] = Some(karte(k));
        }
        Blindlauf { motto: l.motto.clone(), schritt: l.plaetze.len(), plaetze, aktuell: l.artikel.get(l.plaetze.len()).map(karte), gegen: l.fremd.as_ref().map(|x| x.name.clone()) }
    });
    let listen = s
        .listen
        .iter()
        .map(|l| {
            let mut l = l.clone();
            l.bereinige(&|k| offen.contains(k) && (n.titel)(k).is_some());
            let plaetze: Vec<Blindkarte> = l.geordnet(&l.plaetze).into_iter().map(karte).collect();
            let kopf = if l.motto.is_empty() { "Blindranking".to_string() } else { format!("Blindranking: {}", l.motto) };
            let zeilen = plaetze.iter().enumerate().map(|(i, k)| format!("{}. {}", i + 1, k.titel));
            Listenansicht {
                text: std::iter::once(kopf).chain(zeilen).collect::<Vec<_>>().join("\n"),
                code: (!l.artikel.is_empty()).then(|| f.blindcode(&l, name)).flatten(),
                fremd: l.fremd.as_ref().map(|x| Fremdansicht { name: x.name.clone(), plaetze: l.geordnet(&x.plaetze).into_iter().map(karte).collect() }),
                plaetze,
                id: l.id,
                tag: l.tag,
                motto: l.motto,
            }
        })
        .collect();
    Blindansicht { lauf, listen }
}
