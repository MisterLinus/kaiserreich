//! Der Zugang der Spielleitung zum Vermittlungsdienst (Schritt 12a) und die
//! Rück-Sicherungen seiner Daten auf ihren PC.
//!
//! ```text
//! <Datenordner>/dienst.toml        Adresse und Admin-Schlüssel (verschlüsselt,
//!                                  wenn der Admin-Schutz an ist)
//! <Sicherungsordner>/
//!   server-<Kennung des Datenordners>/
//!     server-20261220-083000.krs   ein Stand der Daten des Dienstes
//! ```
//!
//! Der Admin-Schlüssel entsteht in der App. Auf den Server kommt nur sein
//! Fingerabdruck; wer den liest, kann sich damit nicht anmelden.
//!
//! Eine Rück-Sicherung ist das Archiv, das der Dienst herausgibt. Die App
//! verschlüsselt es mit dem Schlüssel des Datenordners, liest es danach
//! einmal ganz zurück und prüft seinen Fingerabdruck. Erst dann gilt der
//! Stand. Es bleiben die 14 neuesten.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::krypto;

pub const DATEI: &str = "dienst.toml";
pub const STANDARD_ADRESSE: &str = "https://kaiserreich-pen-and-paper.de";
/// Der Testserver (0.6.0). Nur die Testversion erreicht ihn, und nur mit der
/// erfundenen Probewelt. Die gewöhnliche App lehnt ihn ab.
pub const TESTRECHNER: &str = "test.kaiserreich-pen-and-paper.de";
pub const TESTADRESSE: &str = "https://test.kaiserreich-pen-and-paper.de";

/// Bis Schritt 12b stand hier irrtümlich die Endung .com; gebucht ist .de.
/// Ein Zugang mit der alten Adresse gilt als einer mit der neuen.
const FRUEHERE_ADRESSE: &str = "https://kaiserreich-pen-and-paper.com";

fn berichtige(adresse: &mut String) {
    if adresse.trim_end_matches('/') == FRUEHERE_ADRESSE {
        *adresse = STANDARD_ADRESSE.to_string();
    }
}
/// So viele Stände bleiben.
pub const BEHALTEN: usize = 14;
/// Nach so vielen Sekunden ist der nächste Stand fällig.
pub const ABSTAND: i64 = 24 * 60 * 60;
/// Die ersten Byte jedes Archivs des Dienstes.
pub const KENNUNG: &[u8] = b"KRSICHER1\n";
const VORSATZ: &str = "server-";
const ENDUNG: &str = ".krs";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dienstzugang {
    pub adresse: String,
    pub schluessel: String,
    /// Wahr: Spieler müssen nicht auf die Version der Spielleitung
    /// nachziehen (Pflicht-Update ausgesetzt, Schritt 12b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pflicht_aus: bool,
}

/// Im Datenordner eines Spielers: zu welchem Server und Konto er gehört
/// (Schritt 12b). Nichts Geheimes; die Sitzung liegt beim Windows-Konto.
pub const SPIELERZUGANG: &str = "spielerzugang.toml";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spielerzugang {
    pub adresse: String,
    pub name: String,
    pub konto: String,
}

impl Datenordner {
    pub fn spielerzugang(&self) -> Option<Spielerzugang> {
        let mut z: Spielerzugang =
            toml::from_str(&std::fs::read_to_string(self.wurzel.join(SPIELERZUGANG)).ok()?).ok()?;
        berichtige(&mut z.adresse);
        Some(z)
    }

    pub fn speichere_spielerzugang(&self, z: &Spielerzugang) -> Ergebnis<()> {
        let ziel = self.wurzel.join(SPIELERZUGANG);
        let text = format!(
            "# Zu welchem Kaiserreich-Server dieses Spielerkonto gehört. Enthält nichts Geheimes.\n{}",
            toml::to_string(z).expect("immer schreibbar")
        );
        crate::platte::write(&ziel, text).map_err(Fehler::datei(&ziel))
    }
}

impl Dienstzugang {
    /// Ein neuer Zugang mit frischem Admin-Schlüssel.
    pub fn neu(adresse: &str) -> Ergebnis<Self> {
        Ok(Self {
            adresse: pruefe_adresse(adresse)?,
            schluessel: hex(&krypto::zufall::<32>()),
            pflicht_aus: false,
        })
    }

    /// Was auf den Server gehört: der SHA-256 des Schlüssels.
    pub fn fingerabdruck(&self) -> String {
        hex(&Sha256::digest(self.schluessel.as_bytes()))
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Nur verschlüsselte Adressen, ohne Pfad, Anmeldedaten oder Anhang.
pub fn pruefe_adresse(adresse: &str) -> Ergebnis<String> {
    let a = adresse.trim().trim_end_matches('/');
    let rest = a
        .strip_prefix("https://")
        .ok_or(Fehler::AdresseNichtErlaubt)?;
    let gut = !rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));
    let zum_test = rest.split(':').next().is_some_and(|r| r.eq_ignore_ascii_case(TESTRECHNER));
    if gut && (!zum_test || cfg!(feature = "messwelt")) {
        Ok(a.to_ascii_lowercase())
    } else {
        Err(Fehler::AdresseNichtErlaubt)
    }
}

/// Ein Stand der Daten des Dienstes auf dem PC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ruecksicherung {
    pub datei: String,
    /// Wann er geholt wurde (Unix-Sekunden).
    pub zeit: i64,
    pub groesse: u64,
}

fn zeit_aus_name(name: &str) -> Option<i64> {
    let stempel = name.strip_prefix(VORSATZ)?.strip_suffix(ENDUNG)?;
    let zeit = jiff::civil::DateTime::strptime("%Y%m%d-%H%M%S", stempel).ok()?;
    Some(
        zeit.to_zoned_datetime(TimeZone::system())
            .ok()?
            .timestamp()
            .as_second(),
    )
}

/// Prüft beim Schreiben, ob ein Archiv vollständig und unbeschädigt ist:
/// Kennung vorn, SHA-256 über alles davor in den letzten 32 Byte.
#[derive(Default)]
struct Pruefer {
    summe: Sha256,
    kopf: Vec<u8>,
    ende: Vec<u8>,
}

impl Write for Pruefer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.kopf.len() < KENNUNG.len() {
            let n = (KENNUNG.len() - self.kopf.len()).min(buf.len());
            self.kopf.extend_from_slice(&buf[..n]);
        }
        // Die letzten 32 Byte zurückhalten, alles davor geht in die Summe.
        self.ende.extend_from_slice(buf);
        if self.ende.len() > 32 {
            let weg = self.ende.len() - 32;
            self.summe.update(&self.ende[..weg]);
            self.ende.drain(..weg);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Pruefer {
    fn stimmt(self) -> bool {
        self.kopf == KENNUNG && self.ende.len() == 32 && self.summe.finalize()[..] == self.ende[..]
    }
}

impl Datenordner {
    fn dienstdatei(&self) -> PathBuf {
        self.wurzel.join(DATEI)
    }

    /// Der gespeicherte Zugang, falls es einen gibt.
    pub fn dienstzugang(&self) -> Ergebnis<Option<Dienstzugang>> {
        let pfad = self.dienstdatei();
        if !pfad.exists() {
            return Ok(None);
        }
        let text = ablage::lies_text(&pfad)?;
        let mut zugang: Dienstzugang =
            toml::from_str(&text).map_err(|e| Fehler::EinstellungUnlesbar {
                pfad,
                grund: e.to_string(),
            })?;
        berichtige(&mut zugang.adresse);
        Ok(Some(zugang))
    }

    pub fn speichere_dienstzugang(&self, zugang: &Dienstzugang) -> Ergebnis<()> {
        let text = toml::to_string(zugang).map_err(|e| Fehler::EinstellungUnlesbar {
            pfad: self.dienstdatei(),
            grund: e.to_string(),
        })?;
        ablage::schreibe_atomar(&self.dienstdatei(), text.as_bytes())
    }

    pub fn entferne_dienstzugang(&self) -> Ergebnis<()> {
        let pfad = self.dienstdatei();
        if pfad.exists() {
            ablage::entferne(&pfad).map_err(Fehler::datei(&pfad))
        } else {
            Ok(())
        }
    }

    /// Der Ordner der Rück-Sicherungen in `basis`, dem Sicherungsordner.
    pub fn ruecksicherungsfach(&self, basis: &Path) -> Ergebnis<PathBuf> {
        let fach = self.sicherungsfach(basis)?;
        let name = fach
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(basis.join(name.replacen("daten-", VORSATZ, 1)))
    }

    /// Die vorhandenen Stände, der neueste zuerst.
    pub fn ruecksicherungen(&self, basis: &Path) -> Vec<Ruecksicherung> {
        let Ok(fach) = self.ruecksicherungsfach(basis) else {
            return Vec::new();
        };
        let mut liste: Vec<Ruecksicherung> = fs::read_dir(fach)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let datei = e.file_name().to_string_lossy().into_owned();
                let zeit = zeit_aus_name(&datei)?;
                Some(Ruecksicherung {
                    groesse: e.metadata().ok()?.len(),
                    datei,
                    zeit,
                })
            })
            .collect();
        liste.sort_by(|a, b| b.zeit.cmp(&a.zeit).then(b.datei.cmp(&a.datei)));
        liste
    }

    /// Ob ein neuer Stand fällig ist: Es gibt keinen, oder der neueste ist
    /// mindestens einen Tag alt. Stände mit einem Datum in der Zukunft (die
    /// Uhr ging einmal falsch) zählen dabei nicht.
    pub fn ruecksicherung_faellig(&self, basis: &Path, jetzt: i64) -> bool {
        self.ruecksicherungen(basis)
            .iter()
            .find(|r| r.zeit <= jetzt)
            .is_none_or(|r| jetzt - r.zeit >= ABSTAND)
    }

    /// Schreibt einen neuen Stand aus `quelle` (dem Archiv vom Dienst),
    /// prüft ihn und räumt danach bis auf die 14 neuesten auf.
    pub fn speichere_ruecksicherung(
        &self,
        basis: &Path,
        quelle: &mut impl Read,
        jetzt: i64,
    ) -> Ergebnis<Ruecksicherung> {
        let fach = self.ruecksicherungsfach(basis)?;
        crate::platte::create_dir_all(&fach).map_err(Fehler::datei(&fach))?;
        let stempel = Timestamp::from_second(jetzt)
            .map_err(|e| Fehler::UngueltigesDatum(e.to_string()))?
            .to_zoned_datetime(TimeZone::system())
            .strftime("%Y%m%d-%H%M%S")
            .to_string();
        let datei = format!("{VORSATZ}{stempel}{ENDUNG}");
        let ziel = fach.join(&datei);
        let hilfe = ablage::hilfsdatei_fuer(&ziel)?;
        let mut schreiben = || -> Ergebnis<()> {
            let aus = crate::platte::erstelle(&hilfe).map_err(Fehler::datei(&hilfe))?;
            let mut aus = std::io::BufWriter::with_capacity(256 * 1024, aus);
            // Verschlüsselt wie der Datenordner selbst.
            match krypto::schreibschluessel(&self.dienstdatei()) {
                Some((id, schluessel)) => {
                    krypto::verschluessle_strom(&schluessel, id, quelle, &mut aus).map_err(|e| {
                        Fehler::Netz {
                            grund: e.to_string(),
                        }
                    })?
                }
                None => {
                    std::io::copy(quelle, &mut aus).map_err(|e| Fehler::Netz {
                        grund: e.to_string(),
                    })?;
                }
            }
            let aus = aus.into_inner().map_err(|e| Fehler::Datei {
                pfad: hilfe.clone(),
                quelle: e.into_error(),
            })?;
            aus.sync_all().map_err(Fehler::datei(&hilfe))?;
            drop(aus);
            let mut pruefer = Pruefer::default();
            self.lies_ruecksicherung_von(&hilfe, &mut pruefer)?;
            if !pruefer.stimmt() {
                return Err(Fehler::Archiv {
                    pfad: ziel.clone(),
                    grund: "Die Rück-Sicherung ist unvollständig oder beschädigt angekommen."
                        .into(),
                });
            }
            crate::platte::rename(&hilfe, &ziel).map_err(Fehler::datei(&ziel))
        };
        if let Err(f) = schreiben() {
            let _ = crate::platte::remove_file(&hilfe);
            return Err(f);
        }
        // Stände mit einem Datum in der Zukunft nehmen den echten keinen Platz weg.
        let (kuenftige, echte): (Vec<_>, Vec<_>) = self.ruecksicherungen(basis).into_iter().partition(|r| r.zeit > jetzt);
        for alt in echte.iter().skip(BEHALTEN).chain(kuenftige.iter().skip(BEHALTEN)) {
            // Der eben geschriebene bleibt, auch neben Ständen aus der Zukunft.
            if alt.datei == datei {
                continue;
            }
            let _ = crate::platte::remove_file(fach.join(&alt.datei));
            let _ = crate::platte::remove_file(fach.join(format!("{}{TEILLISTE}", alt.datei)));
        }
        let groesse = fs::metadata(&ziel).map(|m| m.len()).unwrap_or(0);
        Ok(Ruecksicherung {
            datei,
            zeit: jetzt,
            groesse,
        })
    }

    fn lies_ruecksicherung_von(&self, pfad: &Path, ziel: &mut impl Write) -> Ergebnis<()> {
        let mut quelle = std::io::BufReader::with_capacity(
            256 * 1024,
            fs::File::open(pfad).map_err(Fehler::datei(pfad))?,
        );
        if krypto::datei_ist_verschluesselt(pfad) {
            krypto::entschluessle_strom(&mut quelle, ziel, pfad)
        } else {
            std::io::copy(&mut quelle, ziel)
                .map(|_| ())
                .map_err(Fehler::datei(pfad))
        }
    }

    /// Schreibt einen Stand entschlüsselt nach `ziel`, zum Zurückspielen
    /// auf einen leeren Dienst.
    pub fn schreibe_ruecksicherung_nach(
        &self,
        basis: &Path,
        datei: &str,
        ziel: &mut impl Write,
    ) -> Ergebnis<()> {
        let fach = self.ruecksicherungsfach(basis)?;
        if zeit_aus_name(datei).is_none() || datei.contains(['/', '\\']) {
            return Err(Fehler::SicherungFehlt);
        }
        let pfad = fach.join(datei);
        if !pfad.is_file() {
            return Err(Fehler::SicherungFehlt);
        }
        let liste = lies_teilliste(&fach.join(format!("{datei}{TEILLISTE}")));
        if liste.is_empty() {
            return self.lies_ruecksicherung_von(&pfad, ziel);
        }
        // Ab 12c: Die Teile des Archivs liegen einmal im Teilefach und
        // kommen beim Zurückspielen wieder hinein.
        let mut anhaenger = Anhaenger {
            ziel,
            neu: Sha256::new(),
            alt: Sha256::new(),
            rest: Vec::new(),
        };
        self.lies_ruecksicherung_von(&pfad, &mut anhaenger)?;
        let teile = fach.join(TEILEFACH);
        let eintraege: Vec<(String, PathBuf)> = liste
            .into_iter()
            .map(|id| (format!("spielerarchiv/teile/{id}"), teile.join(&id)))
            .filter(|(_, p)| p.is_file())
            .collect();
        anhaenger.beende(&eintraege, &pfad)
    }

    // ---------- Teile des gemeinsamen Archivs (Schritt 12c) ----------

    /// Welche der Teile, die der Server hat, hier noch fehlen.
    pub fn fehlende_sicherungsteile(&self, basis: &Path, teile: &[String]) -> Vec<String> {
        let Ok(fach) = self.ruecksicherungsfach(basis) else {
            return teile.to_vec();
        };
        teile
            .iter()
            .filter(|id| ist_teilname(id) && !fach.join(TEILEFACH).join(id).is_file())
            .cloned()
            .collect()
    }

    /// Legt einen Teil ab, wie er vom Server kam (er ist schon verschlossen).
    pub fn speichere_sicherungsteil(&self, basis: &Path, id: &str, bytes: &[u8]) -> Ergebnis<()> {
        if !ist_teilname(id) {
            return Err(Fehler::SicherungFehlt);
        }
        let ordner = self.ruecksicherungsfach(basis)?.join(TEILEFACH);
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let ziel = ordner.join(id);
        let hilfe = ordner.join(format!("{id}.teil"));
        crate::platte::write(&hilfe, bytes).map_err(Fehler::datei(&hilfe))?;
        crate::platte::rename(&hilfe, &ziel).map_err(Fehler::datei(&ziel))
    }

    /// Merkt sich zu einem Stand, welche Teile zu ihm gehören, und räumt
    /// Teile weg, die kein aufbewahrter Stand mehr braucht.
    pub fn merke_sicherungsteile(
        &self,
        basis: &Path,
        datei: &str,
        teile: &[String],
    ) -> Ergebnis<()> {
        let fach = self.ruecksicherungsfach(basis)?;
        let liste = fach.join(format!("{datei}{TEILLISTE}"));
        crate::platte::write(&liste, teile.join("\n")).map_err(Fehler::datei(&liste))?;
        let mut gebraucht = std::collections::BTreeSet::new();
        for r in self.ruecksicherungen(basis) {
            gebraucht.extend(lies_teilliste(
                &fach.join(format!("{}{TEILLISTE}", r.datei)),
            ));
        }
        for e in fs::read_dir(fach.join(TEILEFACH))
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = e.file_name().to_string_lossy().into_owned();
            if !gebraucht.contains(&name) {
                let _ = crate::platte::remove_file(e.path());
            }
        }
        Ok(())
    }
}

/// Neben jedem Stand: welche Teile zu ihm gehören, einer je Zeile.
const TEILLISTE: &str = ".teile";
/// Hier liegt jeder Teil nur einmal.
const TEILEFACH: &str = "teile";

fn ist_teilname(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn lies_teilliste(pfad: &Path) -> Vec<String> {
    fs::read_to_string(pfad)
        .map(|t| {
            t.lines()
                .map(str::trim)
                .filter(|z| ist_teilname(z))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

/// Reicht ein Archiv durch, hält aber sein Ende zurück (0 und den
/// Fingerabdruck), um danach weitere Dateien anzuhängen.
struct Anhaenger<'a, W: Write> {
    ziel: &'a mut W,
    neu: Sha256,
    alt: Sha256,
    rest: Vec<u8>,
}

const ENDE: usize = 2 + 32;

impl<W: Write> Write for Anhaenger<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.rest.extend_from_slice(buf);
        if self.rest.len() > ENDE {
            let weg = self.rest.len() - ENDE;
            self.ziel.write_all(&self.rest[..weg])?;
            self.neu.update(&self.rest[..weg]);
            self.alt.update(&self.rest[..weg]);
            self.rest.drain(..weg);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.ziel.flush()
    }
}

impl<W: Write> Anhaenger<'_, W> {
    fn beende(mut self, eintraege: &[(String, PathBuf)], pfad: &Path) -> Ergebnis<()> {
        let kaputt = || Fehler::Archiv {
            pfad: pfad.to_path_buf(),
            grund: "Die Rück-Sicherung ist beschädigt.".into(),
        };
        if self.rest.len() != ENDE || self.rest[..2] != [0, 0] {
            return Err(kaputt());
        }
        self.alt.update([0u8, 0]);
        if std::mem::take(&mut self.alt).finalize()[..] != self.rest[2..] {
            return Err(kaputt());
        }
        let schreib = |s: &mut Self, b: &[u8]| -> Ergebnis<()> {
            s.neu.update(b);
            s.ziel.write_all(b).map_err(Fehler::datei(pfad))
        };
        for (name, datei) in eintraege {
            let inhalt = fs::read(datei).map_err(Fehler::datei(datei))?;
            schreib(&mut self, &(name.len() as u16).to_le_bytes())?;
            schreib(&mut self, name.as_bytes())?;
            schreib(&mut self, &(inhalt.len() as u64).to_le_bytes())?;
            schreib(&mut self, &inhalt)?;
        }
        schreib(&mut self, &[0, 0])?;
        let summe = std::mem::take(&mut self.neu).finalize();
        self.ziel.write_all(&summe).map_err(Fehler::datei(pfad))?;
        self.ziel.flush().map_err(Fehler::datei(pfad))
    }
}

#[cfg(test)]
mod tests;
