//! Das gemeinsame Archiv auf dem Server (Phase 3, Schritt 12c), auf der
//! Seite der App.
//!
//! **Bei der Spielleitung:** Was ein Spieler sehen darf, steht im selben
//! Entwurf wie beim Spielerpaket (`spielerpaket.rs`): Geheimes ist
//! herausgeschnitten, nicht versteckt. Jede Datei daraus ist ein Teil. Sein
//! Name und sein Schlüssel ergeben sich aus dem Inhalt und einem Geheimnis,
//! das nur die Spielleitung kennt (HMAC-SHA-256). Darum liegt ein Teil, den
//! mehrere Spieler gleich sehen, nur einmal auf dem Server, und der Server
//! kann nicht raten, was darin steht.
//!
//! Je Spieler entsteht ein Schlüsselbund: welche Datei aus welchem Teil
//! kommt, mit dessen Schlüssel. Er ist mit dem Kontoschlüssel des Spielers
//! verschlossen. Bilder, die er noch nicht sehen darf, stehen darin nur als
//! Teil, ohne Pfad und ohne Schlüssel; er lädt sie verschlossen mit. Wird ein
//! Bild freigegeben, kommt nur noch sein Schlüssel.
//!
//! **Beim Spieler:** Die App holt den Bund, lädt nur die Teile, die ihr
//! fehlen, und legt jede Datei mit seinem Kontoschlüssel verschlüsselt in
//! seinen Datenordner, wie beim Einlesen eines Pakets. Was nicht mehr im
//! Bund steht, verschwindet. Bricht das Laden ab, geht es beim nächsten Mal
//! weiter: Fertige Dateien erkennt die App an ihrer Prüfsumme.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::artikel::Artikel;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel, SchluesselId};
use crate::schutz;
use crate::spielerpaket::{
    self, GESPERRT, NEU_FUER_DICH, NeuFuerDich, Neuigkeit, Quelle, Welt, schluessel_id,
};

const FORMATVERSION: u32 = 1;
/// Bei der Spielleitung, im Ordner der Spielerpakete: das Geheimnis und
/// was zuletzt hochgeladen wurde.
const MERKDATEI: &str = "archiv.toml";
/// Beim Spieler: der zuletzt vollständig geladene Stand.
pub const STAND: &str = "archivstand.toml";
/// Größer darf eine einzelne Datei nicht sein (4 GB). Linus, 20.12.: Auch
/// große Bilder sollen mit hochgeladen werden.
pub const TEIL_HOECHSTENS: u64 = 4 * 1024 * 1024 * 1024;

// ---------- Teile ----------

fn mac(geheimnis: &[u8], zweck: &[u8], bytes: &[u8]) -> [u8; 32] {
    let mut m =
        <Hmac<Sha256> as KeyInit>::new_from_slice(geheimnis).expect("HMAC nimmt jede Länge");
    m.update(zweck);
    m.update(&[0]);
    m.update(bytes);
    let r = m.finalize().into_bytes();
    let mut aus = [0u8; 32];
    aus.copy_from_slice(&r);
    aus
}

/// Name und Schlüssel eines Teils, aus seinem Inhalt.
fn teil_von(geheimnis: &[u8], bytes: &[u8]) -> (String, Schluessel) {
    let id = schutz::hex(&mac(geheimnis, b"kaiserreich/teil", bytes)[..16]);
    let schluessel =
        Schluessel::aus(&mac(geheimnis, b"kaiserreich/teilschluessel", bytes)).expect("32 Byte");
    (id, schluessel)
}

/// Unter dieser Kennung steht der Schlüssel eines Teils im Kopf des Teils.
fn teilschloss(s: &Schluessel) -> SchluesselId {
    let summe = Sha256::digest([b"kaiserreich/teil/".as_slice(), s.bytes()].concat());
    summe[..8].try_into().expect("lang genug")
}

fn summe(bytes: &[u8]) -> String {
    schutz::hex(&Sha256::digest(bytes)[..16])
}

fn ist_teilname(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// Öffnet einen verschlossenen Teil mit seinem Schlüssel.
fn oeffne(schluessel: &Schluessel, verschlossen: &[u8], pfad: &Path) -> Ergebnis<Vec<u8>> {
    let id = teilschloss(schluessel);
    let schon = krypto::bekannter_schluessel(&id).is_some();
    krypto::merke_schluessel(id, schluessel.clone());
    let offen = krypto::entschluessle(verschlossen, pfad);
    if !schon {
        krypto::vergiss_schluessel(id);
    }
    offen
}

// ---------- Der Schlüsselbund ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Eintrag {
    teil: String,
    schluessel: String,
    /// Prüfsumme des Inhalts: So erkennt die Spieler-App Fertiges.
    summe: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Bund {
    formatversion: u32,
    konto: Kennung,
    generation: u32,
    stand: String,
    erstellt: u64,
    welten: Vec<Welt>,
    /// Pfad ab dem Datenordner des Spielers: `<Welt>/…`.
    dateien: BTreeMap<String, Eintrag>,
    /// Bilder, die er noch nicht sehen darf: nur der Teil.
    #[serde(default)]
    gesperrt: BTreeSet<String>,
}

impl Bund {
    /// Ändert sich am Inhalt nichts, bleibt der Fingerabdruck gleich.
    fn fingerabdruck(&self) -> String {
        let inhalt = serde_json::to_vec(&(
            &self.generation,
            &self.welten,
            &self.dateien,
            &self.gesperrt,
        ))
        .expect("immer schreibbar");
        summe(&inhalt)
    }

    fn schluessel_zu(&self, teil: &str) -> Option<Schluessel> {
        self.dateien
            .values()
            .find(|e| e.teil == teil)
            .and_then(|e| schutz::aus_hex(&e.schluessel))
            .and_then(|b| Schluessel::aus(&b))
    }
}

// ---------- Bei der Spielleitung ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Merkliste {
    #[serde(default)]
    geheimnis: String,
    /// Je Mediendatei (Pfad beim Spieler): Teil, solange sie sich nicht ändert.
    #[serde(default)]
    medien: BTreeMap<String, Medienteil>,
    /// Je Konto: was zuletzt hochgeladen wurde.
    #[serde(default)]
    buende: BTreeMap<String, Hochgeladen>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Medienteil {
    pruefwert: String,
    teil: String,
    schluessel: String,
    summe: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Hochgeladen {
    fingerabdruck: String,
    stand: String,
}

enum Teilquelle {
    Text(Vec<u8>),
    Datei(PathBuf),
}

/// Ein Teil, bereit zum Hochladen.
pub struct Archivteil {
    pub id: String,
    /// Wofür er gebraucht wird, für Meldungen (Pfad beim Spieler).
    pub pfad: String,
    quelle: Teilquelle,
    schluessel: Schluessel,
    geheimnis: Arc<Vec<u8>>,
}

impl Archivteil {
    /// Der Teil, wie er auf den Server geht: verschlossen. Hat sich die
    /// Datei seit der Planung geändert, scheitert das.
    pub fn verschlossen(&self) -> Ergebnis<Vec<u8>> {
        let gelesen;
        let bytes: &[u8] = match &self.quelle {
            Teilquelle::Text(b) => b,
            Teilquelle::Datei(p) => {
                gelesen = ablage::lies_bytes(p)?;
                &gelesen
            }
        };
        if teil_von(&self.geheimnis, bytes).0 != self.id {
            return Err(Fehler::TeilGeaendert(self.pfad.clone()));
        }
        Ok(krypto::verschluessle(
            &self.schluessel,
            teilschloss(&self.schluessel),
            bytes,
        ))
    }
}

/// Der Bund eines Kontos, bereit zum Hochladen.
pub struct Archivbund {
    pub konto: String,
    pub anzeigename: String,
    pub stand: String,
    /// Alle Teile, die dieses Konto laden darf.
    pub teile: Vec<String>,
    /// Was der Server bekommt: Länge des offenen Kopfs (u32, LE), der Kopf
    /// (JSON: Stand und Teile), dann der verschlossene Bund.
    pub inhalt: Vec<u8>,
    /// Seit dem letzten Hochladen hat sich für ihn nichts geändert.
    pub unveraendert: bool,
    fingerabdruck: String,
}

/// Was hochzuladen ist.
pub struct Archivplan {
    /// Jeder Teil nur einmal.
    pub teile: Vec<Archivteil>,
    pub buende: Vec<Archivbund>,
    /// Dateien über 4 GB bleiben daheim.
    pub zu_gross: Vec<String>,
    /// Konten, die noch keinen Paketschlüssel haben (von vor Schritt 10).
    pub ohne_schluessel: Vec<String>,
}

impl Datenordner {
    fn merkdatei(&self) -> PathBuf {
        self.wurzel.join(spielerpaket::ORDNER).join(MERKDATEI)
    }

    fn lies_merkliste(&self) -> Merkliste {
        ablage::lies_text(&self.merkdatei())
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn schreibe_merkliste(&self, m: &Merkliste) -> Ergebnis<()> {
        ablage::schreibe_atomar(
            &self.merkdatei(),
            toml::to_string(m).expect("immer schreibbar").as_bytes(),
        )
    }

    /// Plant das Hochladen: je Konto, was es sehen darf, als Teile und Bund.
    /// Geht nur, solange die Spielleitung angemeldet ist.
    pub fn plane_spielerarchiv(&self, jetzt: u64) -> Ergebnis<Archivplan> {
        let mut merk = self.lies_merkliste();
        let mut merk_geaendert = false;
        let geheimnis = match schutz::aus_hex(&merk.geheimnis).filter(|g| g.len() == 32) {
            Some(g) => g,
            None => {
                let g = krypto::zufall::<32>().to_vec();
                merk.geheimnis = schutz::hex(&g);
                // Sofort sichern: Ohne dasselbe Geheimnis wäre beim nächsten
                // Mal jeder Teil neu.
                self.schreibe_merkliste(&merk)?;
                g
            }
        };
        let geheimnis = Arc::new(geheimnis);
        let mut plan = Archivplan {
            teile: Vec::new(),
            buende: Vec::new(),
            zu_gross: Vec::new(),
            ohne_schluessel: Vec::new(),
        };
        let mut teile: BTreeMap<String, Archivteil> = BTreeMap::new();
        for konto in self.archivkonten()? {
            let pk = match self.paketkonto(&konto) {
                Ok(pk) => pk,
                Err(Fehler::PaketOhneSchluessel) => {
                    plan.ohne_schluessel.push(konto.to_string());
                    continue;
                }
                Err(f) => return Err(f),
            };
            let entwurf = self.entwurf(&pk.betrachter)?;
            let mut bund = Bund {
                formatversion: FORMATVERSION,
                konto: pk.kennung.clone(),
                generation: pk.generation,
                stand: String::new(),
                erstellt: jetzt,
                welten: entwurf.welten.clone(),
                dateien: BTreeMap::new(),
                gesperrt: BTreeSet::new(),
            };
            for (rel, (pruefwert, quelle)) in entwurf.dateien {
                let (eintrag, gesperrt, teilquelle) = match quelle {
                    Quelle::Text(bytes) => {
                        let (id, s) = teil_von(&geheimnis, &bytes);
                        let e = Eintrag {
                            teil: id,
                            schluessel: schutz::hex(s.bytes()),
                            summe: summe(&bytes),
                        };
                        (e, false, Teilquelle::Text(bytes))
                    }
                    Quelle::Medium { pfad, gesperrt } => {
                        let bekannt = merk
                            .medien
                            .get(&rel)
                            .filter(|m| m.pruefwert == pruefwert)
                            .cloned();
                        let m = match bekannt {
                            Some(m) => m,
                            None => {
                                let groesse = krypto::inhaltsgroesse(&pfad).unwrap_or(0);
                                if groesse > TEIL_HOECHSTENS {
                                    if !plan.zu_gross.contains(&rel) {
                                        plan.zu_gross.push(rel.clone());
                                    }
                                    continue;
                                }
                                let bytes = ablage::lies_bytes(&pfad)?;
                                let (id, s) = teil_von(&geheimnis, &bytes);
                                let m = Medienteil {
                                    pruefwert: pruefwert.clone(),
                                    teil: id,
                                    schluessel: schutz::hex(s.bytes()),
                                    summe: summe(&bytes),
                                };
                                merk.medien.insert(rel.clone(), m.clone());
                                merk_geaendert = true;
                                m
                            }
                        };
                        let e = Eintrag {
                            teil: m.teil,
                            schluessel: m.schluessel,
                            summe: m.summe,
                        };
                        (e, gesperrt, Teilquelle::Datei(pfad))
                    }
                };
                let schluessel = schutz::aus_hex(&eintrag.schluessel)
                    .and_then(|b| Schluessel::aus(&b))
                    .ok_or(Fehler::TeilGeaendert(rel.clone()))?;
                teile.entry(eintrag.teil.clone()).or_insert(Archivteil {
                    id: eintrag.teil.clone(),
                    pfad: rel.clone(),
                    quelle: teilquelle,
                    schluessel,
                    geheimnis: geheimnis.clone(),
                });
                if gesperrt {
                    bund.gesperrt.insert(eintrag.teil);
                } else {
                    bund.dateien.insert(rel, eintrag);
                }
            }
            let offen: BTreeSet<&String> = bund.dateien.values().map(|e| &e.teil).collect();
            bund.gesperrt.retain(|t| !offen.contains(t));

            let fingerabdruck = bund.fingerabdruck();
            let vorher = merk.buende.get(konto.als_str());
            let unveraendert = vorher.is_some_and(|h| h.fingerabdruck == fingerabdruck);
            bund.stand = match vorher {
                Some(h) if unveraendert => h.stand.clone(),
                _ => schutz::hex(&krypto::zufall::<8>()),
            };
            let teilliste: Vec<String> = bund
                .dateien
                .values()
                .map(|e| e.teil.clone())
                .chain(bund.gesperrt.iter().cloned())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let kopf = serde_json::to_vec(&serde_json::json!({
                "stand": bund.stand,
                "teile": teilliste,
            }))
            .expect("immer schreibbar");
            let verschlossen = krypto::verschluessle(
                &pk.schluessel,
                schluessel_id(&pk.kennung, pk.generation),
                &serde_json::to_vec(&bund).expect("immer schreibbar"),
            );
            let mut inhalt = (kopf.len() as u32).to_le_bytes().to_vec();
            inhalt.extend_from_slice(&kopf);
            inhalt.extend_from_slice(&verschlossen);
            plan.buende.push(Archivbund {
                konto: konto.to_string(),
                anzeigename: pk.anzeigename.clone(),
                stand: bund.stand.clone(),
                teile: teilliste,
                inhalt,
                unveraendert,
                fingerabdruck,
            });
        }
        // Medien, die es nicht mehr gibt, vergisst die Merkliste.
        let gebraucht: BTreeSet<&String> = teile.values().map(|t| &t.pfad).collect();
        let vorher = merk.medien.len();
        merk.medien
            .retain(|rel, m| gebraucht.contains(rel) || teile.contains_key(&m.teil));
        if merk_geaendert || merk.medien.len() != vorher {
            self.schreibe_merkliste(&merk)?;
        }
        plan.teile = teile.into_values().collect();
        Ok(plan)
    }

    /// Nach dem Hochladen eines Bundes: Er gilt als aktuell.
    pub fn merke_spielerarchiv(&self, bund: &Archivbund) -> Ergebnis<()> {
        let mut merk = self.lies_merkliste();
        merk.buende.insert(
            bund.konto.clone(),
            Hochgeladen {
                fingerabdruck: bund.fingerabdruck.clone(),
                stand: bund.stand.clone(),
            },
        );
        self.schreibe_merkliste(&merk)
    }

    /// Wann zuletzt hochgeladen wurde, ist für die Spielleitung nicht
    /// wichtig; wohl aber, ob ein Konto schon einen Bund hat.
    pub fn hat_archivbund(&self, konto: &str) -> bool {
        self.lies_merkliste().buende.contains_key(konto)
    }
}

// ---------- Beim Spieler ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Archivstand {
    #[serde(default)]
    stand: String,
    /// Welt → Ordner ab dem Datenordner.
    #[serde(default)]
    orte: BTreeMap<String, String>,
    /// Pfad beim Spieler → Teil.
    #[serde(default)]
    dateien: BTreeMap<String, String>,
    #[serde(default)]
    gesperrt: BTreeSet<String>,
}

/// Was ein Abgleich gebracht hat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Archivergebnis {
    pub stand: String,
    pub welten: Vec<String>,
    pub neu: usize,
    pub geaendert: usize,
    pub entfernt: usize,
}

/// Ein laufender Abgleich beim Spieler.
pub struct Archivabgleich {
    bund: Bund,
    alt: Archivstand,
    orte: HashMap<String, PathBuf>,
    /// Teil → die Pfade, die ihn brauchen; leer bei einem verschlossenen Bild.
    bedarf: BTreeMap<String, Vec<String>>,
    /// Pfade, deren verschlossenes Bild schon da ist und jetzt frei wird.
    freigaben: Vec<String>,
    neu: Vec<Neuigkeit>,
    zahl_neu: usize,
    zahl_anders: usize,
}

impl Datenordner {
    fn lies_archivstand(&self) -> Archivstand {
        ablage::lies_text(&self.wurzel.join(STAND))
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Der Stand, den dieser Spieler zuletzt vollständig geladen hat.
    pub fn archivstand(&self) -> Option<String> {
        Some(self.lies_archivstand().stand).filter(|s| !s.is_empty())
    }

    fn gesperrt_pfad(&self, teil: &str) -> PathBuf {
        self.wurzel.join(GESPERRT).join(teil)
    }

    /// Öffnet den Bund vom Server und stellt fest, was fehlt. Geht nur
    /// angemeldet, mit dem eigenen Kontoschlüssel.
    pub fn beginne_archivabgleich(&self, roh: &[u8]) -> Ergebnis<Archivabgleich> {
        let (konto, _) = self
            .eigenes_spielerkonto()
            .ok_or_else(|| Fehler::KeinSpielerordner(self.wurzel.clone()))?;
        let offen = krypto::entschluessle(roh, &self.wurzel.join(STAND))
            .map_err(|_| Fehler::ArchivPasstNicht)?;
        let bund: Bund = serde_json::from_slice(&offen).map_err(|_| Fehler::ArchivPasstNicht)?;
        if bund.konto != konto || bund.formatversion > FORMATVERSION {
            return Err(Fehler::ArchivPasstNicht);
        }
        let orte = self.welt_orte(&bund.welten)?;
        let alt = self.lies_archivstand();
        let mut bedarf: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut freigaben = Vec::new();
        for (pfad, e) in &bund.dateien {
            if !ist_teilname(&e.teil) {
                continue;
            }
            let Some(ziel) = self.ziel_in(&orte, pfad) else {
                continue;
            };
            if ziel.is_file()
                && (alt.dateien.get(pfad) == Some(&e.teil)
                    || ablage::lies_bytes(&ziel).is_ok_and(|b| summe(&b) == e.summe))
            {
                continue;
            }
            if self.gesperrt_pfad(&e.teil).is_file() {
                freigaben.push(pfad.clone());
            } else {
                bedarf.entry(e.teil.clone()).or_default().push(pfad.clone());
            }
        }
        for teil in &bund.gesperrt {
            if ist_teilname(teil) && !self.gesperrt_pfad(teil).is_file() {
                bedarf.entry(teil.clone()).or_default();
            }
        }
        Ok(Archivabgleich {
            bund,
            alt,
            orte,
            bedarf,
            freigaben,
            neu: Vec::new(),
            zahl_neu: 0,
            zahl_anders: 0,
        })
    }
}

impl Archivabgleich {
    pub fn stand(&self) -> &str {
        &self.bund.stand
    }

    /// Die Teile, die noch vom Server kommen müssen.
    pub fn fehlende(&self) -> Vec<String> {
        self.bedarf.keys().cloned().collect()
    }

    fn schreibe(&mut self, daten: &Datenordner, pfad: &str, bytes: &[u8]) -> Ergebnis<()> {
        let Some(ziel) = daten.ziel_in(&self.orte, pfad) else {
            return Ok(());
        };
        if pfad.contains("/artikel/") && pfad.ends_with(".md") {
            let vorher = ablage::lies_bytes(&ziel).ok();
            if vorher.as_deref() != Some(bytes) {
                let art = if vorher.is_some() { "geaendert" } else { "neu" };
                if vorher.is_some() {
                    self.zahl_anders += 1;
                } else {
                    self.zahl_neu += 1;
                }
                let welt = pfad.split('/').next().unwrap_or_default();
                let bereich = self
                    .bund
                    .welten
                    .iter()
                    .find(|w| w.ordner == welt)
                    .map(|w| w.id.clone());
                if let (Ok(a), Some(bereich)) =
                    (Artikel::lies(&String::from_utf8_lossy(bytes)), bereich)
                {
                    self.neu.push(Neuigkeit {
                        bereich,
                        kennung: a.kopf.id.clone(),
                        titel: a.kopf.titel.clone(),
                        art: art.into(),
                    });
                }
            }
        }
        if let Some(ordner) = ziel.parent() {
            std::fs::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
        }
        ablage::schreibe_atomar(&ziel, bytes)
    }

    /// Legt einen Teil ab, wie er vom Server kam.
    pub fn lege_ab(
        &mut self,
        daten: &Datenordner,
        teil: &str,
        verschlossen: &[u8],
    ) -> Ergebnis<()> {
        let Some(pfade) = self.bedarf.get(teil).cloned() else {
            return Ok(());
        };
        if pfade.is_empty() {
            // Ein Bild, das er noch nicht sehen darf: verschlossen ablegen.
            if !krypto::ist_verschluesselt(verschlossen) {
                return Err(Fehler::ArchivPasstNicht);
            }
            let ziel = daten.gesperrt_pfad(teil);
            if let Some(o) = ziel.parent() {
                std::fs::create_dir_all(o).map_err(Fehler::datei(o))?;
            }
            ablage::schreibe_atomar(&ziel, verschlossen)?;
        } else {
            let s = self
                .bund
                .schluessel_zu(teil)
                .ok_or(Fehler::ArchivPasstNicht)?;
            let offen = oeffne(&s, verschlossen, &daten.wurzel.join(teil))
                .map_err(|_| Fehler::ArchivPasstNicht)?;
            let erwartet = summe(&offen);
            for pfad in &pfade {
                if self.bund.dateien.get(pfad).map(|e| &e.summe) != Some(&erwartet) {
                    return Err(Fehler::ArchivPasstNicht);
                }
                self.schreibe(daten, pfad, &offen)?;
            }
        }
        self.bedarf.remove(teil);
        Ok(())
    }

    /// Schließt ab, wenn alles da ist: Freigaben öffnen, Weggefallenes
    /// entfernen, den Stand merken.
    pub fn schliesse(mut self, daten: &Datenordner, jetzt: u64) -> Ergebnis<Archivergebnis> {
        if !self.bedarf.is_empty() {
            return Err(Fehler::ArchivUnvollstaendig);
        }
        let mut geoeffnet: BTreeSet<String> = BTreeSet::new();
        for pfad in std::mem::take(&mut self.freigaben) {
            let Some(e) = self.bund.dateien.get(&pfad).cloned() else {
                continue;
            };
            let quelle = daten.gesperrt_pfad(&e.teil);
            let Ok(verschlossen) = std::fs::read(&quelle) else {
                return Err(Fehler::ArchivUnvollstaendig);
            };
            let s = self
                .bund
                .schluessel_zu(&e.teil)
                .ok_or(Fehler::ArchivPasstNicht)?;
            let offen = oeffne(&s, &verschlossen, &quelle).map_err(|_| Fehler::ArchivPasstNicht)?;
            if summe(&offen) != e.summe {
                return Err(Fehler::ArchivPasstNicht);
            }
            self.schreibe(daten, &pfad, &offen)?;
            geoeffnet.insert(e.teil);
        }

        // Was nicht mehr im Bund steht, fällt weg; auch in Welten, die er
        // gar nicht mehr sieht.
        let mut alte_orte = self.orte.clone();
        for (welt, ort) in &self.alt.orte {
            alte_orte
                .entry(welt.clone())
                .or_insert_with(|| daten.wurzel.join(ort));
        }
        let mut entfernt = 0;
        for pfad in self.alt.dateien.keys() {
            if self.bund.dateien.contains_key(pfad) {
                continue;
            }
            if let Some(ziel) = daten.ziel_in(&alte_orte, pfad)
                && ziel.is_file()
            {
                ablage::entferne(&ziel).map_err(Fehler::datei(&ziel))?;
                entfernt += 1;
            }
        }
        let offen: BTreeSet<&String> = self.bund.dateien.values().map(|e| &e.teil).collect();
        for teil in self.alt.gesperrt.iter().chain(&geoeffnet) {
            if !self.bund.gesperrt.contains(teil) || offen.contains(teil) {
                let p = daten.gesperrt_pfad(teil);
                if p.is_file() {
                    ablage::entferne(&p).map_err(Fehler::datei(&p))?;
                }
            }
        }

        let stand = Archivstand {
            stand: self.bund.stand.clone(),
            orte: self
                .orte
                .iter()
                .filter_map(|(w, o)| {
                    o.strip_prefix(&daten.wurzel)
                        .ok()
                        .map(|r| (w.clone(), r.to_string_lossy().replace('\\', "/")))
                })
                .collect(),
            dateien: self
                .bund
                .dateien
                .iter()
                .map(|(p, e)| (p.clone(), e.teil.clone()))
                .collect(),
            gesperrt: self.bund.gesperrt.clone(),
        };
        ablage::schreibe_atomar(
            &daten.wurzel.join(STAND),
            toml::to_string(&stand)
                .expect("immer schreibbar")
                .as_bytes(),
        )?;
        if !self.neu.is_empty() {
            let liste = NeuFuerDich {
                erstellt: jetzt,
                eintraege: std::mem::take(&mut self.neu),
            };
            ablage::schreibe_atomar(
                &daten.wurzel.join(NEU_FUER_DICH),
                toml::to_string(&liste)
                    .expect("immer schreibbar")
                    .as_bytes(),
            )?;
        }
        Ok(Archivergebnis {
            stand: self.bund.stand.clone(),
            welten: self.bund.welten.iter().map(|w| w.name.clone()).collect(),
            neu: self.zahl_neu,
            geaendert: self.zahl_anders,
            entfernt,
        })
    }
}

#[cfg(test)]
mod tests;
