//! Blogs auf dem direkten Weg (0.6.10): von Spieler zu Mitspieler über den
//! Dienst, auch wenn die App der Spielleitung nicht läuft.
//!
//! Der gewöhnliche Weg bleibt: Jeder Beitrag steht im Bogen seines Spielers
//! und reist mit ihm zur Spielleitung und von dort in die Sicht der anderen.
//! Hier kommt nur eine schnellere Kopie dazu, verschlossen mit einem
//! Schlüssel, den genau die Konten mit einem Platz haben.
//!
//! Diesen Schlüssel legt niemand ab: Die Spielleitung leitet ihn aus den
//! Kontoschlüsseln aller her, die einen Platz haben. So haben alle ihre PCs
//! denselben, ein einzelner Spieler kann ihn nicht nachrechnen, und verliert
//! ein Konto seinen Platz, ist es von selbst ein anderer.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::bogen::{Bogenordner, schreibe_verschluesselt};
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::geraete::Wache;
use crate::kampagne::{self, Beitragssicht, Blogsicht, Kampagnenordner, Sicht};
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel};
use crate::regelwerk::Regelordner;
use crate::schutz::{aus_hex, hex};

const DATEI: &str = "blogs-direkt.json";

/// Der Schlüssel zu den Blogs einer Kampagne, wie ihn ein Mitspieler bekommt.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Blogtor {
    /// Welcher Schlüssel es ist, damit niemand mit dem falschen liest.
    pub runde: u64,
    schluessel: String,
}

impl std::fmt::Debug for Blogtor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Blogtor({})", self.runde)
    }
}

/// Leitet den Schlüssel her. `None` ohne Mitspieler oder solange ein Konto
/// noch keinen Schlüssel hat.
pub fn tor(daten: &Datenordner, kampagne: &str, konten: &BTreeSet<String>) -> Option<Blogtor> {
    if konten.is_empty() {
        return None;
    }
    let mut h = Sha256::new();
    h.update(format!("kaiserreich-blogs/1/{kampagne}"));
    for k in konten {
        h.update(format!("/{k}/"));
        h.update(daten.bogenschluessel(&Kennung::parse(k).ok()?).ok()?.bytes());
    }
    let schluessel: [u8; 32] = h.finalize().into();
    let mut r = Sha256::new();
    r.update(b"kaiserreich-blogs-runde/1/");
    r.update(schluessel);
    let r = r.finalize();
    // Sechs Byte: passt auch in Zahlen, die nur bis 2^53 genau sind.
    let runde = r[..6].iter().fold(0, |n, b| n << 8 | u64::from(*b));
    Some(Blogtor { runde, schluessel: hex(&schluessel) })
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Fremd {
    fassung: u64,
    beitraege: Vec<Beitragssicht>,
}

/// Was hier zu einer Kampagne liegt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Direkt {
    runde: u64,
    /// Prüfwert dessen, was von mir zuletzt hinausging.
    gesendet: String,
    bilder: BTreeSet<String>,
    blogs: BTreeMap<String, Fremd>,
}

fn lies(daten: &Datenordner, id: &Kennung) -> Direkt {
    let pfad = daten.wurzel.join(kampagne::ORDNER).join(id.als_str()).join(DATEI);
    if !pfad.is_file() {
        return Direkt::default();
    }
    // Eine unlesbare Kopie wird neu geholt.
    ablage::lies_text(&pfad).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn schreibe(daten: &Datenordner, id: &Kennung, d: &Direkt) -> Ergebnis<()> {
    let pfad = daten.wurzel.join(kampagne::ORDNER).join(id.als_str()).join(DATEI);
    schreibe_verschluesselt(daten, &pfad, &serde_json::to_string(d).expect("immer schreibbar"))
}

/// Eine Zeile beim Dienst: ein Blog ohne Inhalt.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Blogzeile {
    pub fassung: u64,
    pub runde: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kampagnenzeile {
    pub runde: u64,
    pub blogs: BTreeMap<String, Blogzeile>,
}

/// Der Speicher beim Dienst.
pub trait Blogfach {
    /// `None`, wenn der Dienst keine Blogs kennt.
    fn liste(&self) -> Ergebnis<Option<BTreeMap<String, Kampagnenzeile>>>;
    fn hole(&self, kampagne: &str, bogen: &str) -> Ergebnis<Option<(Blogzeile, String)>>;
    /// Falsch, wenn inzwischen ein anderer Schlüssel gilt.
    fn schreibe(&self, kampagne: &str, bogen: &str, runde: u64, daten: &str) -> Ergebnis<bool>;
    fn hole_bild(&self, kampagne: &str, bogen: &str, bild: &str) -> Ergebnis<Option<String>>;
    fn schreibe_bild(&self, kampagne: &str, bogen: &str, bild: &str, daten: &str) -> Ergebnis<()>;
}

fn zweck(kampagne: &str, bogen: &str, runde: u64, was: &str) -> Vec<u8> {
    format!("kampagnenblog/{kampagne}/{bogen}/{runde}/{was}").into_bytes()
}

/// Gleicht als Spieler alle Blogs seiner Kampagnen ab. Wahr, wenn sich hier
/// etwas geändert hat.
pub fn gleiche_ab(daten: &Datenordner, konto: &Kennung, wache: &Wache, fach: &dyn Blogfach) -> Ergebnis<bool> {
    let sichten = kampagne::beigelegt(&Regelordner::neu(daten)?.lies()?);
    let offen: Vec<_> = sichten
        .iter()
        .filter_map(|k| {
            let mein = k.plaetze.iter().find(|p| p.mein)?.person.as_ref()?.bogen.clone();
            Some((k, k.blogtor.as_ref()?, Kennung::parse(&k.id).ok()?, mein))
        })
        .collect();
    if offen.is_empty() {
        return Ok(false);
    }
    let Some(liste) = fach.liste()? else { return Ok(false) };
    let boegen = Bogenordner::neu(daten)?;
    let ordner = Kampagnenordner::neu(daten)?;
    let eigene: Vec<_> = boegen.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| b.besitzer == konto.als_str()).collect();
    let mut neu = false;
    for (k, tor, id, mein) in offen {
        // Der Dienst kennt noch oder schon einen anderen Schlüssel: Der
        // nächste Abgleich mit der Spielleitung bringt es zusammen.
        let Some(dort) = liste.get(&k.id).filter(|d| d.runde == tor.runde) else { continue };
        let Some(schluessel) = aus_hex(&tor.schluessel).and_then(|b| Schluessel::aus(&b)) else { continue };
        let vorher = lies(daten, &id);
        let mut d = if vorher.runde == tor.runde { vorher.clone() } else { Direkt { runde: tor.runde, blogs: BTreeMap::new(), ..Default::default() } };

        // Was von mir ist.
        let meine = kampagne::beitraege(&id, eigene.iter());
        let text = serde_json::to_string(&meine).expect("immer schreibbar");
        let pruef = hex(&Sha256::digest(text.as_bytes()));
        let fehlt = !dort.blogs.contains_key(&mein) && !meine.is_empty();
        if fehlt || d.gesendet != pruef && (!meine.is_empty() || !d.gesendet.is_empty()) {
            if fehlt {
                d.bilder.clear();
            }
            for (b, name) in meine.iter().flat_map(|b| b.bilder.iter().map(move |n| (b, n))) {
                let Some(kurz) = kampagne::kurzname(name).filter(|n| !d.bilder.contains(*n)) else { continue };
                let Some(pfad) = Kennung::parse(&b.bogen).ok().and_then(|b| boegen.bildpfad(&b, name)) else { continue };
                wache.pruefe()?;
                let zu = krypto::versiegle(&schluessel, &ablage::lies_bytes(&pfad)?, &zweck(&k.id, &mein, tor.runde, kurz));
                fach.schreibe_bild(&k.id, &mein, kurz, &hex(&zu))?;
                d.bilder.insert(kurz.into());
            }
            wache.pruefe()?;
            let zu = krypto::versiegle(&schluessel, text.as_bytes(), &zweck(&k.id, &mein, tor.runde, "blog"));
            if fach.schreibe(&k.id, &mein, tor.runde, &hex(&zu))? {
                d.gesendet = pruef;
            }
        }

        // Was von den anderen ist, und nur von denen mit einem Platz.
        let sitzt: BTreeSet<&str> = k.plaetze.iter().filter(|p| !p.mein).filter_map(|p| p.person.as_ref()).map(|p| p.bogen.as_str()).collect();
        d.blogs.retain(|b, _| sitzt.contains(b.as_str()) && dort.blogs.contains_key(b));
        for (bogen, z) in dort.blogs.iter().filter(|(b, z)| sitzt.contains(b.as_str()) && z.runde == tor.runde) {
            if d.blogs.get(bogen).is_none_or(|f| f.fassung != z.fassung) {
                wache.pruefe()?;
                let Some((zeile, roh)) = fach.hole(&k.id, bogen)? else { continue };
                let klar = aus_hex(&roh).and_then(|r| krypto::entsiegle(&schluessel, &r, &zweck(&k.id, bogen, zeile.runde, "blog")));
                let Some(mut beitraege) = klar.and_then(|k| serde_json::from_slice::<Vec<Beitragssicht>>(&k).ok()) else { continue };
                for b in &mut beitraege {
                    b.bogen = bogen.clone();
                    b.bilder.retain(|n| n.starts_with("bild-") && kampagne::kurzname(n).is_some());
                }
                d.blogs.insert(bogen.clone(), Fremd { fassung: zeile.fassung, beitraege });
            }
            for name in d.blogs[bogen].beitraege.iter().flat_map(|b| &b.bilder) {
                let Some(kurz) = kampagne::kurzname(name).filter(|_| ordner.dateipfad(&id, name).is_none()) else { continue };
                let klar = fach.hole_bild(&k.id, bogen, kurz)?.and_then(|r| krypto::entsiegle(&schluessel, &aus_hex(&r)?, &zweck(&k.id, bogen, tor.runde, kurz)));
                let Some(klar) = klar else { continue };
                neu |= wache.unter(|| ordner.schreibe_datei(&id, name, &klar))?.is_ok();
            }
        }
        if d != vorher {
            neu |= d.blogs != vorher.blogs;
            wache.unter(|| schreibe(daten, &id, &d))??;
        }
    }
    Ok(neu)
}

/// Die Kampagnen eines Spielers, die Blogs auf dem neuesten Stand. Den
/// Schlüssel sieht die Oberfläche nicht.
pub fn sichten(daten: &Datenordner) -> Ergebnis<Vec<Sicht>> {
    let mut alle = kampagne::beigelegt(&Regelordner::neu(daten)?.lies()?);
    for k in &mut alle {
        let Some(tor) = k.blogtor.take() else { continue };
        let Ok(id) = Kennung::parse(&k.id) else { continue };
        let d = lies(daten, &id);
        if d.runde != tor.runde {
            continue;
        }
        let verdeckt = std::mem::take(&mut k.verdeckte_beitraege);
        for (bogen, f) in d.blogs {
            // Der Name kommt von der Spielleitung, nie aus dem Blog.
            let Some(person) = k.plaetze.iter().filter(|p| !p.mein).filter_map(|p| p.person.as_ref()).find(|p| p.bogen == bogen) else { continue };
            let beitraege: Vec<_> = f.beitraege.into_iter().filter(|b| !verdeckt.contains(&b.id)).collect();
            let name = person.name.clone();
            k.blogs.retain(|b| b.id != bogen);
            if !beitraege.is_empty() {
                k.blogs.push(Blogsicht { id: bogen, name, mein: false, beitraege });
            }
        }
        k.blogs.sort_by_key(|b| b.name.to_lowercase());
    }
    Ok(alle)
}

/// Wer beim Dienst zu einer Kampagne gehört: Runde, und je Bogen das Konto.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mitglieder {
    pub runde: u64,
    pub boegen: BTreeMap<String, String>,
}

/// Für die App der Spielleitung: die Mitglieder aller Kampagnen, die nicht
/// mehr in Vorbereitung sind.
pub fn mitglieder(daten: &Datenordner) -> Ergebnis<BTreeMap<String, Mitglieder>> {
    let boegen = kampagne::boegen(daten)?;
    Ok(Kampagnenordner::neu(daten)?
        .alle()
        .into_iter()
        .filter_map(|(_, k)| k.ok())
        .filter(|k| k.stand != kampagne::VORBEREITUNG)
        .map(|k| {
            let m = kampagne::mitglieder(&k, &boegen);
            let runde = tor(daten, k.id.als_str(), &m.values().cloned().collect()).map(|t| t.runde);
            // Ohne Schlüssel gehört vorerst niemand dazu.
            let boegen = if runde.is_some() { m } else { BTreeMap::new() };
            (k.id.to_string(), Mitglieder { runde: runde.unwrap_or(0), boegen })
        })
        .collect())
}

/// Ob ein Fehler nur heißt, dass es gerade keinen Weg gibt.
pub fn ist_unterwegs(f: &Fehler) -> bool {
    matches!(f, Fehler::ServerWeg { .. } | Fehler::Abgebrochen | Fehler::Gesperrt)
}
