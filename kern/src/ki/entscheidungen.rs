//! Das Archiv der Entscheidungen (0.5.0, ab Schritt 5): Was hier gilt, meldet
//! die KI nicht noch einmal. Dazu der Bescheid der Spielleitung zu einem Punkt
//! eines Berichts (ab Schritt 4).
//!
//! Eine Datei je Eintrag mit zufälliger Kennung. So verlieren zwei Geräte nie
//! einen Eintrag. Gelöscht wird nie, nur aufgehoben.

use std::collections::HashSet;
use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::abgewiesen;
use super::akte::{Akte, Bescheid, Blick, FORMAT, Punkt, Punktart, spaeter_als};
use super::ordner::{Alle, Kiordner, ORDNER, ist_entscheidung, lies, lies_alle};
use super::plan::Welt;
use super::schutz::Geheimwissen;
use crate::datenordner::{ARBEITSBEREICH_DATEI, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::sicht::Sicht;
use crate::{ablage, archiv, krypto, platte};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Gilt,
    Aufgehoben,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entscheidung {
    pub format: u32,
    pub id: Kennung,
    pub thema: String,
    pub entscheidung: String,
    #[serde(default)]
    pub begruendung: String,
    #[serde(default)]
    pub weltjahr: Option<i64>,
    #[serde(default)]
    pub artikel: Vec<Kennung>,
    pub status: Status,
    /// Ob der Inhalt in der Welt öffentlich bekannt ist: `Alle` oder
    /// `Spielleiter`. Das Archiv selbst sehen Spieler in keinem Fall.
    #[serde(default)]
    pub sicht: Sicht,
    pub erstellt: Timestamp,
    pub geaendert: Timestamp,
    #[serde(default)]
    pub aus: Option<Punkt>,
    #[serde(flatten)]
    pub weitere: Map<String, Value>,
}

/// Was die Spielleitung zu einer neuen oder geänderten Entscheidung eingibt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entwurf {
    /// Fehlt bei einer neuen.
    #[serde(default)]
    pub id: Option<Kennung>,
    pub thema: String,
    pub entscheidung: String,
    #[serde(default)]
    pub begruendung: String,
    #[serde(default)]
    pub weltjahr: Option<i64>,
    #[serde(default)]
    pub artikel: Vec<Kennung>,
    pub status: Status,
    #[serde(default)]
    pub sicht: Sicht,
    #[serde(default)]
    pub aus: Option<Punkt>,
    /// Welche Fassung (`geaendert`) dabei vorlag. Gilt inzwischen eine andere,
    /// wird sie nicht überschrieben.
    #[serde(default)]
    pub fassung: Option<Timestamp>,
}

impl Entwurf {
    /// Ohne Leerraum am Rand und ohne doppelte Artikel.
    fn bereinigt(mut self) -> Self {
        for t in [&mut self.thema, &mut self.entscheidung, &mut self.begruendung] {
            *t = t.trim().to_string();
        }
        let mut gesehen = HashSet::new();
        self.artikel.retain(|k| gesehen.insert(k.clone()));
        self
    }

    /// Ob ein bereinigter Entwurf genau das sagt, was schon im Archiv steht.
    fn sagt_dasselbe(&self, e: &Entscheidung) -> bool {
        (&self.thema, &self.entscheidung, &self.begruendung, self.weltjahr, &self.artikel, self.status, &self.sicht) == (&e.thema, &e.entscheidung, &e.begruendung, e.weltjahr, &e.artikel, e.status, &e.sicht)
    }
}

/// Alle Einträge eines Arbeitsbereichs, auch die aufgehobenen.
pub fn alle(ordner: &Kiordner, bereich: &Kennung) -> Ergebnis<Alle<Entscheidung>> {
    lies_alle(&ordner.entscheidungen(bereich))
}

/// Legt eine Entscheidung an oder ändert die mit der Kennung des Entwurfs.
/// Woher sie stammt und was eine neuere App dazuschrieb, bleibt dabei stehen.
pub fn speichere(ordner: &Kiordner, bereich: &Kennung, entwurf: Entwurf) -> Ergebnis<Entscheidung> {
    let entwurf = entwurf.bereinigt();
    if entwurf.thema.is_empty() || entwurf.entscheidung.is_empty() {
        return Err(abgewiesen("Thema und Entscheidung dürfen nicht leer sein."));
    }
    if !matches!(entwurf.sicht, Sicht::Alle | Sicht::Spielleiter) {
        return Err(abgewiesen("Eine Entscheidung ist entweder allen bekannt oder nur der Spielleitung."));
    }
    let datei = |id: &Kennung| ordner.entscheidungen(bereich).join(format!("{id}.json"));
    let bisher: Option<Entscheidung> = match &entwurf.id {
        Some(id) if !datei(id).is_file() => return Err(abgewiesen("Diese Entscheidung gibt es nicht mehr.")),
        Some(id) => Some(lies(&datei(id))?),
        None => None,
    };
    let jetzt = Timestamp::now();
    let mut neu = Entscheidung {
        format: FORMAT,
        id: entwurf.id.unwrap_or_else(Kennung::neu),
        thema: entwurf.thema,
        entscheidung: entwurf.entscheidung,
        begruendung: entwurf.begruendung,
        weltjahr: entwurf.weltjahr,
        artikel: entwurf.artikel,
        status: entwurf.status,
        sicht: entwurf.sicht,
        erstellt: jetzt,
        geaendert: jetzt,
        aus: entwurf.aus,
        weitere: Map::new(),
    };
    if let Some(alt) = bisher {
        neu = Entscheidung { erstellt: alt.erstellt, geaendert: alt.geaendert, aus: alt.aus.clone().or(neu.aus), weitere: alt.weitere.clone(), ..neu };
        if neu == alt {
            return Ok(alt);
        }
        if entwurf.fassung.is_some_and(|f| f != alt.geaendert) {
            return Err(abgewiesen("Diese Entscheidung wurde inzwischen anderswo geändert. Es wurde nichts überschrieben."));
        }
        // Auch wenn die Uhr zurückgestellt wurde: Beim Abgleich und beim
        // Zurückspielen gilt die neuere.
        neu.geaendert = jetzt.max(alt.geaendert.checked_add(SignedDuration::from_millis(1)).unwrap_or(alt.geaendert));
    }
    ordner.schreibe(&datei(&neu.id), &neu)?;
    Ok(neu)
}

/// Alle, die einen dieser Artikel nennen, auch aufgehobene. Was in einem
/// anderen Artikel aufging, zählt als dieser.
pub(super) fn zu_artikeln(welt: &Welt, alle: &[Entscheidung], artikel: &[Kennung]) -> Vec<Entscheidung> {
    let echt = |k| welt.voll.verzeichnis.echt(k);
    let gesucht: HashSet<&Kennung> = artikel.iter().map(echt).collect();
    alle.iter().filter(|e| e.artikel.iter().any(|k| gesucht.contains(echt(k)))).cloned().collect()
}

/// Welche Entscheidungen mitgehen: nur geltende, die einen der Artikel nennen.
/// Bei `NurOffenes` gehen nur öffentliche mit, in denen nichts steht, was
/// `geheim` kennt. Die übrigen öffentlichen kommen an zweiter Stelle zurück.
pub fn passende(alle: &[Entscheidung], artikel: &[Kennung], blick: Blick, geheim: &[&Geheimwissen]) -> (Vec<Entscheidung>, Vec<Entscheidung>) {
    let harmlos = |e: &Entscheidung| {
        let jahr = e.weltjahr.map(|j| j.unsigned_abs().to_string()).unwrap_or_default();
        [&e.thema, &e.entscheidung, &e.begruendung, &jahr].iter().all(|t| geheim.iter().all(|g| g.pruefe("", t, true).is_empty()))
    };
    let dazu = alle.iter().filter(|e| e.status == Status::Gilt && e.artikel.iter().any(|k| artikel.contains(k)));
    dazu.filter(|e| blick == Blick::Alles || e.sicht == Sicht::Alle).cloned().partition(|e| blick == Blick::Alles || harmlos(e))
}

/// Hält in der Akte fest, was die Spielleitung zu einem Punkt sagt. Ändert nie
/// einen Artikel. `Beabsichtigt` und `Entschieden` brauchen einen Entwurf, bei
/// jedem anderen Bescheid entsteht nie ein Eintrag. `Offen` nimmt einen
/// Bescheid zurück, eine Entscheidung dazu bleibt im Archiv.
pub fn setze_bescheid(ordner: &Kiordner, bereich: &Kennung, punkt: &Punkt, bescheid: Bescheid, entwurf: Option<Entwurf>) -> Ergebnis<Akte> {
    let entwurf = match bescheid {
        Bescheid::Beabsichtigt | Bescheid::Entschieden => Some(entwurf.filter(|e| e.status == Status::Gilt).ok_or_else(|| abgewiesen("Dazu gehört eine Entscheidung, die gilt."))?),
        _ => None,
    };
    let datei = ordner.auftraege(bereich).join(format!("{}.json", punkt.akte));
    if !datei.is_file() {
        return Err(abgewiesen("Diesen Bericht gibt es nicht mehr."));
    }
    let mut akte: Akte = lies(&datei)?;
    let gesucht = akte.bericht.as_mut().and_then(|b| match punkt.was {
        Punktart::Fund => b.funde.iter_mut().find(|f| f.nr == punkt.nr).map(|f| (&mut f.bescheid, &mut f.bescheid_am)),
        Punktart::Vorschlag => b.vorschlaege.iter_mut().find(|v| v.nr == punkt.nr).map(|v| (&mut v.bescheid, &mut v.bescheid_am)),
        Punktart::Bild => b.bilder.iter_mut().find(|x| x.nr == punkt.nr).map(|x| (&mut x.bescheid, &mut x.bescheid_am)),
    });
    let (bisher, am) = gesucht.ok_or_else(|| abgewiesen("Diesen Punkt gibt es in dem Bericht nicht."))?;
    // Auch „Wieder öffnen“ hat seine Zeit: Sonst brächte das andere Gerät den
    // alten Bescheid zurück. Nur ein nie beantworteter Punkt hat keine.
    if *bisher != bescheid || bescheid != Bescheid::Offen {
        *am = Some(spaeter_als(Timestamp::now(), *am));
    }
    *bisher = bescheid;
    // Erst die Entscheidung: Klemmt es danach, ist höchstens der Punkt noch offen.
    if let Some(mut entwurf) = entwurf {
        entwurf.aus = Some(punkt.clone());
        if let (None, Some(da)) = (&entwurf.id, schon_da(ordner, bereich, punkt)?) {
            entwurf = entwurf.bereinigt();
            if !entwurf.sagt_dasselbe(&da) {
                return Err(abgewiesen("Zu diesem Punkt gilt schon eine Entscheidung im Archiv. Es wurde nichts überschrieben. Brich ab und lehne noch einmal ab, dann steht sie im Formular."));
            }
            entwurf.id = Some(da.id);
        }
        speichere(ordner, bereich, entwurf)?;
    }
    ordner.schreibe(&datei, &akte)?;
    Ok(akte)
}

/// Die geltende Entscheidung, die zu diesem Punkt schon entstand, etwa weil
/// sich danach die Akte nicht schreiben ließ. Verdoppelt wird sie nie, und
/// anders überschreibt sie nur, wer ihre Kennung nennt.
fn schon_da(ordner: &Kiordner, bereich: &Kennung, punkt: &Punkt) -> Ergebnis<Option<Entscheidung>> {
    let von_hier = |p: &Punkt| (&p.akte, p.was, p.nr) == (&punkt.akte, punkt.was, punkt.nr);
    let dazu = alle(ordner, bereich)?.werte.into_iter().filter(|e| e.status == Status::Gilt && e.aus.as_ref().is_some_and(von_hier));
    Ok(dazu.max_by_key(|e| e.geaendert))
}

// ---------- Zurückspielen ----------

/// Wann ein Eintrag zuletzt geändert wurde, oder `None`, wenn er beschädigt
/// ist. Von einem neueren Format genügt diese eine Angabe. Ohne passenden
/// Schlüssel lässt sich darüber nichts sagen.
fn geaendert(datei: &Path) -> Ergebnis<Option<Timestamp>> {
    #[derive(Deserialize)]
    struct Kopf {
        geaendert: Timestamp,
    }
    let bytes = std::fs::read(datei).map_err(Fehler::datei(datei))?;
    if krypto::ist_verschluesselt(&bytes) && !krypto::schluessel_bekannt(&bytes) {
        return Err(Fehler::Gesperrt);
    }
    match lies::<Entscheidung>(datei) {
        Ok(e) => Ok(Some(e.geaendert)),
        Err(Fehler::FormatZuNeu { .. }) => Ok(serde_json::from_slice::<Kopf>(&ablage::lies_bytes(datei)?).ok().map(|k| k.geaendert)),
        Err(_) => Ok(None),
    }
}

/// Damit beim Zurückspielen nichts aus der Verwaltung der KI verloren geht.
/// `neu` ist der Nebenordner mit dem ausgepackten Stand, `entfernen` nennt, was
/// weichen soll. Was die Sicherung nicht kennt, bleibt. Kennt sie eine Datei,
/// gilt die der Sicherung, nur bei Entscheidungen von zwei lesbaren Fassungen
/// die neuere. Eine hier beschädigte Entscheidung ersetzt die Sicherung. Ist
/// hier nur der Schlüssel nicht da, ist nichts beschädigt: Dann bleibt die
/// hiesige.
pub(crate) fn behalte(daten: &Datenordner, neu: &Path, entfernen: &mut Vec<String>) -> Ergebnis<()> {
    let ki = daten.wurzel.join(ORDNER);
    if !ki.is_dir() {
        return Ok(());
    }
    // Heißt ein Arbeitsbereich so, entspricht er wie jeder andere der Sicherung.
    let welt = ki.join(ARBEITSBEREICH_DATEI).exists();
    let gemeint = |rel: &str| if welt { ist_entscheidung(rel) } else { rel.split('/').next() == Some(ORDNER) };
    entfernen.retain(|rel| !gemeint(rel));
    let mut bleibt = false;
    for d in archiv::sammle(&ki, &|_| false)? {
        let rel = format!("{ORDNER}/{}", d.rel);
        if !gemeint(&rel) {
            continue;
        }
        let dort = neu.join(&rel);
        if dort.is_file() {
            if !ist_entscheidung(&rel) {
                continue;
            }
            if let Ok(hier) = geaendert(&d.pfad)
                && hier <= geaendert(&dort).ok().flatten()
            {
                continue;
            }
            platte::remove_file(&dort).map_err(Fehler::datei(&dort))?;
        }
        bleibt = true;
    }
    // Bringt die Sicherung ihre Verschlüsselung mit, lägen sie sonst offen da.
    if bleibt { Datenordner::neu(neu).verlange_umstellung() } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::super::akte::Wunsch;
    use super::super::plan::tests::{k, mit_welt};
    use super::*;

    #[test]
    fn unlesbares_stoert_die_anderen_nicht() {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&Datenordner::neu(tmp.path())).unwrap();
        let bereich = Kennung::parse("bereich000001").unwrap();
        assert!(alle(&ordner, &bereich).unwrap().werte.is_empty());
        let e: Entscheidung = serde_json::from_value(serde_json::json!({
            "format": 1, "id": "entscheid0001", "thema": "Tore", "entscheidung": "Ebrunn hat drei Tore.", "status": "aufgehoben",
            "erstellt": "2026-12-23T12:00:00Z", "geaendert": "2026-12-23T12:00:00Z"
        }))
        .unwrap();
        assert_eq!(e.sicht, Sicht::Spielleiter, "ohne Angabe bleibt sie geheim");
        ordner.schreibe(&ordner.entscheidungen(&bereich).join("entscheid0001.json"), &e).unwrap();
        std::fs::write(ordner.entscheidungen(&bereich).join("kaputt.json"), "{").unwrap();
        let da = alle(&ordner, &bereich).unwrap();
        assert_eq!((da.werte, da.unlesbar), (vec![e], vec!["kaputt.json".to_string()]));
    }

    #[test]
    fn bescheid_steht_nur_am_genannten_punkt() {
        use serde_json::json;
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&Datenordner::neu(tmp.path())).unwrap();
        let bereich = Kennung::parse("bereich000001").unwrap();
        let fund = |nr: u32| json!({ "nr": nr, "stufe": "unklar", "titel": "t", "erklaerung": "e", "stellen": [], "bescheid": "offen", "bescheid_am": null });
        let vorschlag = json!({
            "nr": 1, "fund": 1, "artikel": "stadt0001", "titel": "T", "absatz": null, "alt": "a", "neu": "n", "grund": "g", "abdruck": "a", "fassung": "f", "offene_stelle": true,
            "sah_geheimes": true, "verdacht": [], "verliert": 0, "verliert_geheim": 0, "bescheid": "offen", "bescheid_am": null
        });
        let akte: Akte = serde_json::from_value(json!({
            "format": 1, "id": "aktea00000001", "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "m", "blick": "alles", "von_morgen": 7,
            "wunsch": { "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor" }, "begonnen": "2026-12-22T12:00:00Z", "stand": "fertig", "hoechstens": 5,
            "artikel": [], "ausgelassen": [], "entscheidungen": [],
            "bericht": {
                "modell": "m", "zusammenfassung": "z", "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 }, "funde": [fund(1), fund(2)], "vorschlaege": [vorschlag],
                "bilder": [{ "nr": 1, "pfad": "p", "pruefwert": "w", "beschreibung": "b", "schlagworte": [], "artikel": [], "bescheid": "offen", "bescheid_am": null }]
            }
        }))
        .unwrap();
        let datei = ordner.auftraege(&bereich).join("aktea00000001.json");
        ordner.schreibe(&datei, &akte).unwrap();
        let punkt = |was, nr| Punkt { akte: akte.id.clone(), was, nr, weitere: Default::default() };

        let mut soll = akte.clone();
        for (was, bescheid) in [(Punktart::Fund, Bescheid::FalschVerstanden), (Punktart::Vorschlag, Bescheid::Zurueckgestellt), (Punktart::Bild, Bescheid::AendereSelbst), (Punktart::Fund, Bescheid::NichtWichtig), (Punktart::Fund, Bescheid::Offen)] {
            let nach = setze_bescheid(&ordner, &bereich, &punkt(was, 1), bescheid, None).unwrap();
            let (b, neu) = (soll.bericht.as_mut().unwrap(), nach.bericht.as_ref().unwrap());
            match was {
                Punktart::Fund => (b.funde[0].bescheid, b.funde[0].bescheid_am) = (bescheid, neu.funde[0].bescheid_am),
                Punktart::Vorschlag => (b.vorschlaege[0].bescheid, b.vorschlaege[0].bescheid_am) = (bescheid, neu.vorschlaege[0].bescheid_am),
                Punktart::Bild => (b.bilder[0].bescheid, b.bilder[0].bescheid_am) = (bescheid, neu.bilder[0].bescheid_am),
            }
            assert_eq!(nach, soll, "sonst ändert sich nichts");
            assert_eq!(lies::<Akte>(&datei).unwrap(), nach);
        }
        let b = soll.bericht.unwrap();
        assert!(b.funde[0].bescheid_am > b.bilder[0].bescheid_am, "auch „Wieder öffnen“ hat seine Zeit, und sie ist die jüngste");
        assert!(b.funde[1].bescheid_am.is_none() && b.vorschlaege[0].bescheid_am.is_some() && b.bilder[0].bescheid_am.is_some());

        let bytes = std::fs::read(&datei).unwrap();
        for (p, bescheid) in [(punkt(Punktart::Fund, 3), Bescheid::NichtWichtig), (punkt(Punktart::Fund, 1), Bescheid::Beabsichtigt), (punkt(Punktart::Fund, 1), Bescheid::Entschieden), (Punkt { akte: bereich.clone(), ..punkt(Punktart::Fund, 1) }, Bescheid::NichtWichtig)] {
            assert_eq!(setze_bescheid(&ordner, &bereich, &p, bescheid, None).unwrap_err().art(), "ki");
        }
        assert_eq!(std::fs::read(&datei).unwrap(), bytes);
        assert!(alle(&ordner, &bereich).unwrap().werte.is_empty(), "nie ein Eintrag im Archiv");
    }

    fn ordner() -> (tempfile::TempDir, Kiordner, Kennung) {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&Datenordner::neu(tmp.path())).unwrap();
        (tmp, ordner, k("bereich000001"))
    }

    fn entwurf(thema: &str) -> Entwurf {
        serde_json::from_value(serde_json::json!({ "thema": thema, "entscheidung": " Ebrunn hat drei Tore. ", "artikel": ["stadt0001", "stadt0001"], "status": "gilt" })).unwrap()
    }

    #[test]
    fn unbekannte_angaben_bleiben_erhalten() {
        let (_tmp, ordner, bereich) = ordner();
        let datei = ordner.entscheidungen(&bereich).join("entscheid0001.json");
        let mut roh = serde_json::json!({
            "format": 1, "id": "entscheid0001", "thema": "Tore", "entscheidung": "Zwei.", "status": "gilt", "sicht": "alle", "erstellt": "2026-01-01T00:00:00Z", "geaendert": "2999-01-01T00:00:00Z",
            "aus": { "akte": "aktea00000001", "was": "fund", "nr": 2, "ganz_neu": true }, "von_morgen": { "x": [1] }
        });
        ordner.schreibe(&datei, &roh).unwrap();
        let alt: Entscheidung = lies(&datei).unwrap();
        let e = speichere(&ordner, &bereich, Entwurf { id: Some(alt.id.clone()), status: Status::Aufgehoben, ..entwurf("Tore") }).unwrap();
        assert_eq!((&e.weitere, &e.aus, e.erstellt), (&alt.weitere, &alt.aus, alt.erstellt));
        assert_eq!((e.entscheidung.as_str(), e.artikel.len(), e.status, &e.sicht), ("Ebrunn hat drei Tore.", 1, Status::Aufgehoben, &Sicht::Spielleiter));
        assert!(e.geaendert > alt.geaendert, "auch nach einer verstellten Uhr ist sie die neuere");
        assert_eq!(lies::<Value>(&datei).unwrap()["von_morgen"], roh["von_morgen"]);
        // Ohne Änderung bleibt auch der Zeitpunkt.
        let wieder = speichere(&ordner, &bereich, Entwurf { id: Some(e.id.clone()), status: Status::Aufgehoben, ..entwurf("Tore") }).unwrap();
        assert_eq!(wieder, e);

        // Was eine neuere App schrieb, bleibt Byte für Byte.
        roh["format"] = 2.into();
        ordner.schreibe(&datei, &roh).unwrap();
        let bytes = std::fs::read(&datei).unwrap();
        assert!(matches!(speichere(&ordner, &bereich, Entwurf { id: Some(alt.id), ..entwurf("Tore") }), Err(Fehler::FormatZuNeu { .. })));
        assert_eq!(std::fs::read(&datei).unwrap(), bytes);
    }

    #[test]
    fn veraltete_fassung_ueberschreibt_nichts() {
        let (_tmp, ordner, bereich) = ordner();
        let alt = speichere(&ordner, &bereich, entwurf("Tore")).unwrap();
        let mit = |e: &Entscheidung, thema: &str| Entwurf { id: Some(e.id.clone()), fassung: Some(e.geaendert), ..entwurf(thema) };
        let neu = speichere(&ordner, &bereich, mit(&alt, "Türme")).unwrap();
        // „Aufheben“ aus einer Liste, die das noch nicht weiß.
        assert_eq!(speichere(&ordner, &bereich, Entwurf { status: Status::Aufgehoben, ..mit(&alt, "Tore") }).unwrap_err().art(), "ki");
        assert_eq!(alle(&ordner, &bereich).unwrap().werte, [neu.clone()]);
        // Steht schon alles so da, ist nichts zu überschreiben.
        assert_eq!(speichere(&ordner, &bereich, mit(&alt, "Türme")).unwrap(), neu);
    }

    #[test]
    fn unvollstaendiges_wird_nicht_gespeichert() {
        let (_tmp, ordner, bereich) = ordner();
        let auswahl = Sicht::Auswahl { spieler: Vec::new(), gruppen: Vec::new() };
        for falsch in [entwurf("  "), Entwurf { entscheidung: "\n".into(), ..entwurf("Tore") }, Entwurf { sicht: auswahl, ..entwurf("Tore") }, Entwurf { id: Some(k("gibtsnicht")), ..entwurf("Tore") }] {
            assert_eq!(speichere(&ordner, &bereich, falsch).unwrap_err().art(), "ki");
        }
        assert!(!ordner.entscheidungen(&bereich).exists());
    }

    #[test]
    fn zwei_geraete_verlieren_keine() {
        let ((_a, hier, bereich), (_b, dort, _)) = (ordner(), ordner());
        let eine = speichere(&hier, &bereich, entwurf("Tore")).unwrap();
        let andere = speichere(&dort, &bereich, entwurf("Tore")).unwrap();
        assert_ne!(eine.id, andere.id, "auch bei gleichem Thema");
        // Der Abgleich legt die Dateien beider Geräte zusammen.
        for e in std::fs::read_dir(dort.entscheidungen(&bereich)).unwrap().flatten() {
            let ziel = hier.entscheidungen(&bereich).join(e.file_name());
            assert!(!ziel.exists());
            std::fs::copy(e.path(), ziel).unwrap();
        }
        let da = alle(&hier, &bereich).unwrap();
        assert!(da.unlesbar.is_empty() && da.werte.len() == 2 && [&eine, &andere].iter().all(|e| da.werte.contains(e)));
    }

    #[test]
    fn nur_zwei_gruende_legen_einen_eintrag_an() {
        let (_tmp, ordner, bereich) = ordner();
        let fund = |nr: u32| serde_json::json!({ "nr": nr, "stufe": "widerspruch", "titel": "t", "erklaerung": "e", "bescheid": "offen", "bescheid_am": null, "stellen": [] });
        let akte: Akte = serde_json::from_value(serde_json::json!({
            "format": 1, "id": "aktea00000001", "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "m", "blick": "alles",
            "wunsch": { "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor", "artikel": "stadt0001" }, "begonnen": "2026-12-22T12:00:00Z", "stand": "fertig", "hoechstens": 5,
            "artikel": [], "ausgelassen": [], "entscheidungen": [],
            "bericht": { "modell": "m", "zusammenfassung": "z", "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 }, "funde": (1..=7).map(fund).collect::<Vec<_>>(), "vorschlaege": [], "bilder": [] }
        }))
        .unwrap();
        ordner.schreibe(&ordner.auftraege(&bereich).join("aktea00000001.json"), &akte).unwrap();
        let punkt = |nr| Punkt { akte: akte.id.clone(), was: Punktart::Fund, nr, weitere: Default::default() };
        let anzahl = || alle(&ordner, &bereich).unwrap().werte.len();

        // Ein mitgeschickter Entwurf ändert daran nichts.
        for (nr, b) in (1..).zip([Bescheid::Offen, Bescheid::Zurueckgestellt, Bescheid::FalschVerstanden, Bescheid::AendereSelbst, Bescheid::NichtWichtig]) {
            setze_bescheid(&ordner, &bereich, &punkt(nr), b, Some(entwurf("Tore"))).unwrap();
            assert_eq!(anzahl(), 0, "{b:?}");
        }
        for (p, e) in [(punkt(99), entwurf("Tore")), (punkt(6), entwurf("")), (punkt(6), Entwurf { status: Status::Aufgehoben, ..entwurf("Tore") })] {
            assert_eq!(setze_bescheid(&ordner, &bereich, &p, Bescheid::Beabsichtigt, Some(e)).unwrap_err().art(), "ki");
        }
        assert_eq!(anzahl(), 0);
        for (nr, b) in [(6, Bescheid::Beabsichtigt), (7, Bescheid::Entschieden)] {
            let nach = setze_bescheid(&ordner, &bereich, &punkt(nr), b, Some(entwurf("Tore"))).unwrap();
            assert_eq!(nach.bericht.unwrap().funde[nr as usize - 1].bescheid, b);
            let da = alle(&ordner, &bereich).unwrap().werte;
            assert_eq!(da.len(), nr as usize - 5);
            assert!(da.iter().any(|e| e.aus == Some(punkt(nr)) && e.artikel == [k("stadt0001")]), "sie nennt, was im Entwurf steht, und den Punkt");
        }
        // Noch einmal zum selben Punkt: Wer die Entscheidung nicht nennt,
        // überschreibt sie nicht, und auch die Akte bleibt.
        let da = || alle(&ordner, &bereich).unwrap().werte.into_iter().find(|e| e.aus == Some(punkt(7))).unwrap();
        let reich = Entwurf { id: Some(da().id), begruendung: "Lange überlegt.".into(), weltjahr: Some(1190), sicht: Sicht::Alle, ..entwurf("Tore") };
        let reich = speichere(&ordner, &bereich, reich).unwrap();
        setze_bescheid(&ordner, &bereich, &punkt(7), Bescheid::Offen, None).unwrap();
        assert_eq!(setze_bescheid(&ordner, &bereich, &punkt(7), Bescheid::Beabsichtigt, Some(entwurf("Türme"))).unwrap_err().art(), "ki");
        let akte_jetzt: Akte = lies(&ordner.auftraege(&bereich).join("aktea00000001.json")).unwrap();
        assert_eq!((da(), akte_jetzt.bericht.unwrap().funde[6].bescheid), (reich.clone(), Bescheid::Offen));
        // Derselbe Inhalt noch einmal, etwa nach einem Schreibfehler der Akte.
        let gleich = Entwurf { begruendung: " Lange überlegt.".into(), weltjahr: Some(1190), sicht: Sicht::Alle, ..entwurf("Tore") };
        setze_bescheid(&ordner, &bereich, &punkt(7), Bescheid::Beabsichtigt, Some(gleich)).unwrap();
        assert_eq!((anzahl(), da()), (2, reich.clone()));
        // Mit ihrer Kennung: geändert statt verdoppelt.
        setze_bescheid(&ordner, &bereich, &punkt(7), Bescheid::Beabsichtigt, Some(Entwurf { id: Some(reich.id), fassung: Some(reich.geaendert), ..entwurf("Türme") })).unwrap();
        assert_eq!((anzahl(), alle(&ordner, &bereich).unwrap().werte.iter().filter(|e| e.thema == "Türme").count()), (2, 1));
        // Wieder offen: Die Entscheidung bleibt.
        setze_bescheid(&ordner, &bereich, &punkt(7), Bescheid::Offen, None).unwrap();
        assert_eq!(anzahl(), 2);
    }

    #[test]
    fn geheime_gehen_nie_in_offene_auftraege() {
        use super::super::akte::Art;
        use super::super::plan::{Grenzen, stelle_zusammen, tests::{entscheidung, id, wunsch}};
        use crate::wiki::tests::artikel;
        let dateien = [
            ("Stadt.md", artikel("stadt0001", "Ebrunn", "welt", "Orte", "", "<!--^st0001-->\nDie Stadt hat drei Tore.")),
            ("Bund.md", artikel("bund00001", "Nachtbund", "welt", "Orte", "", "Ein Kelch.").replace("sicht: alle", "sicht: spielleiter")),
        ];
        mit_welt(&dateien, |w| {
            let mut offen = entscheidung("Tore", "Es sind drei.", &["stadt0001"]);
            offen.sicht = Sicht::Alle;
            let geheim = entscheidung("Tunnel", "Es gibt einen Tunnel.", &["stadt0001"]);
            let (mut verweis, mut name, mut weg) = (offen.clone(), offen.clone(), offen.clone());
            (verweis.id, verweis.begruendung) = (k("entscheid0002"), "Siehe [dort](artikel:bund00001).".into());
            (name.id, name.entscheidung) = (k("entscheid0003"), "Der Nachtbund baute sie.".into());
            (weg.id, weg.status) = (k("entscheid0004"), Status::Aufgehoben);
            let archiv = [offen.clone(), geheim.clone(), verweis.clone(), name.clone(), weg];
            let profil = super::super::profile::finde(None, "wiki-lektor").unwrap();
            let grenzen = Grenzen { auftrag: 10_000_000, frei: 100_000_000 };
            let plan = |art, absatz| {
                let mut wunsch = wunsch(art, Some("stadt0001"));
                wunsch.absatz = absatz;
                stelle_zusammen(w, &wunsch, &profil, &archiv, Vec::new(), &grenzen).unwrap()
            };
            let p = plan(Art::Korrektur, Some(id("st0001")));
            assert_eq!((p.akte.blick, &p.akte.entscheidungen), (Blick::NurOffenes, &vec![offen.id.clone()]));
            assert_eq!(p.vorschau.zurueckgehalten, ["Tore", "Tore"], "die Vorschau nennt die mit dem Verweis und dem Namen");
            let gesendet = format!("{:?}", p.auftrag.material);
            assert!(!gesendet.contains("Tunnel") && !gesendet.contains("Nachtbund"), "{gesendet}");
            let p = plan(Art::Widerspruch, None);
            assert_eq!((p.akte.blick, p.akte.entscheidungen.len()), (Blick::Alles, 4), "nur die aufgehobene fehlt");
            assert!(p.vorschau.zurueckgehalten.is_empty());
        });
    }

    /// „Öffentlich bekannt“ ist ein Schalter, und den Text dazu schlägt Claude
    /// vor. Was nur in Geheimem steht, geht deshalb trotzdem nicht mit.
    #[test]
    fn oeffentliche_mit_worten_aus_geheimem_bleiben_zurueck() {
        use super::super::akte::Art;
        use super::super::plan::{Grenzen, stelle_zusammen, tests::{entscheidung, id, wunsch}};
        use crate::wiki::tests::artikel;
        let kopf = "absaetze:\n  st0002:\n    sicht: spielleiter\n";
        let dateien = [("Stadt.md", artikel("stadt0001", "Ebrunn", "welt", "Orte", kopf, "<!--^st0001-->\nDie Stadt hat drei Tore.\n\n<!--^st0002-->\nIm Jahr 1251 grub man einen Tunnel."))];
        mit_welt(&dateien, |w| {
            let offene = |thema: &str, text: &str| Entscheidung { sicht: Sicht::Alle, ..entscheidung(thema, text, &["stadt0001"]) };
            let archiv = [
                offene("Tore", "Die Stadt hat drei Tore."),
                offene("Gang", "Das ist beabsichtigt: Man grub einen Tunnel."),
                Entscheidung { weltjahr: Some(1251), ..offene("Jahr", "Die Stadt hat drei Tore.") },
                offene("Schwester", "Runhild lebt."),
                entscheidung("Zwillinge", "Runhild hat eine Schwester.", &["stadt0001"]),
            ];
            let profil = super::super::profile::finde(None, "wiki-lektor").unwrap();
            let wunsch = Wunsch { absatz: Some(id("st0001")), text: "Bitte lebendiger.".into(), ..wunsch(Art::Korrektur, Some("stadt0001")) };
            let p = stelle_zusammen(w, &wunsch, &profil, &archiv, Vec::new(), &Grenzen { auftrag: 10_000_000, frei: 100_000_000 }).unwrap();
            assert_eq!((p.akte.blick, &p.akte.entscheidungen), (Blick::NurOffenes, &vec![archiv[0].id.clone()]));
            assert_eq!(p.vorschau.zurueckgehalten, ["Gang", "Jahr", "Schwester"]);
            let gesendet = format!("{:?}", p.auftrag.material);
            assert!(["Tunnel", "1251", "Runhild"].iter().all(|x| !gesendet.contains(x)), "{gesendet}");
        });
    }

    /// Ein Prüfauftrag sah geheime Artikel, die Entscheidung nennt nur die
    /// Stadt. Der Bund ist mit ihr verwandt, die Gruft war von Hand gewählt.
    #[test]
    fn worte_aus_ungenannten_geheimen_artikeln_bleiben_zurueck() {
        use super::super::akte::Art;
        use super::super::plan::{Grenzen, stelle_zusammen, tests::{entscheidung, id, wunsch}};
        use crate::wiki::tests::artikel;
        let geheim = |a: String| a.replace("sicht: alle", "sicht: spielleiter");
        let dateien = [
            ("Stadt.md", artikel("stadt0001", "Ebrunn", "welt", "Orte", "", "<!--^st0001-->\nAm Tor stehen Wachen.\n\n<!--^st0002-->\nHier trifft man [Leute](artikel:bund00001).")),
            ("Bund.md", geheim(artikel("bund00001", "Stiller Bund", "welt", "Orte", "", "Sein Zeichen ist der Silberkelch."))),
            ("Gruft.md", geheim(artikel("gruft0001", "Gruft", "welt", "Orte", "", "Dort liegt ein Mondstein."))),
            // Offen anderswo, bei einem Verwandten aber nur geheim: Es zählt der Umkreis.
            ("Hafen.md", artikel("hafen0001", "Hafen", "welt", "Orte", "", "Hier verkauft man Dolche.")),
            ("Kult.md", geheim(artikel("kult00001", "Kult", "welt", "Orte", "uebergeordnet: stadt0001\n", "Alle tragen Dolche."))),
        ];
        mit_welt(&dateien, |w| {
            let offene = |thema: &str, text: &str| Entscheidung { sicht: Sicht::Alle, ..entscheidung(thema, text, &["stadt0001"]) };
            let archiv = [
                offene("Wachen", "Am Tor stehen Wachen."),
                offene("Kelch", "Das ist beabsichtigt: Am Tor hängt ein Silberkelch."),
                offene("Stein", "Am Tor hängt ein Mondstein."),
                offene("Waffen", "Am Tor hängen Dolche."),
                offene("Schwester", "Am Tor wacht Runhild."),
                entscheidung("Fremd", "Runhild lebt.", &["gruft0001"]),
            ];
            let profil = super::super::profile::finde(None, "wiki-lektor").unwrap();
            let wunsch = Wunsch { absatz: Some(id("st0001")), ..wunsch(Art::Korrektur, Some("stadt0001")) };
            let p = stelle_zusammen(w, &wunsch, &profil, &archiv, Vec::new(), &Grenzen { auftrag: 100_000_000, frei: 1_000_000_000 }).unwrap();
            assert_eq!((p.akte.blick, &p.vorschau.hindernis), (Blick::NurOffenes, &None));
            assert_eq!(p.akte.entscheidungen, [archiv[0].id.clone()]);
            assert_eq!(p.vorschau.zurueckgehalten, ["Kelch", "Stein", "Waffen", "Schwester"]);
            let gesendet = format!("{:?}{}", p.auftrag.material, p.auftrag.text);
            assert!(["Silberkelch", "Mondstein", "Dolche", "Runhild"].iter().all(|x| !gesendet.contains(x)), "{gesendet}");
        });
    }
}
