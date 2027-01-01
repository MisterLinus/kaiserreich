//! Die Charakterbögen in der App (0.6.2). Spieler sehen und ändern seit
//! 0.6.4 ihre eigenen; jeder Befehl prüft das selbst (siehe [`Platz`]).
//!
//! Gerechnet, geprüft und vereint wird im Kern (`kern/src/bogen.rs`,
//! `rechner.rs`, `bogenpruefung.rs`, `bogenverlauf.rs`).

use kaiserreich_kern::altbogen::abgleich::{self, Abgleich, Auswahl};
use kaiserreich_kern::altbogen::{self, Altvorteil, Vorschau};
use kaiserreich_kern::bogen::{Anhang, Bogen, Bogenordner, Schreiber};
use kaiserreich_kern::bogenreise;
use kaiserreich_kern::bogenpruefung::{self, Bericht};
use kaiserreich_kern::bogenverlauf::Aenderung;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::kacheldatei::{self, Kachelvorschau};
use kaiserreich_kern::kampf::{self, Aufstiegsangebot, Kampf};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::rechner::{self, Rechnung};
use kaiserreich_kern::regelwerk::{Eintrag, Entwurf, Regelordner, Regelwerk};
use kaiserreich_kern::{Fehler, ablage, base64};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::dienstbefehle::als_spielleitung;
use crate::regelbefehle::geraetekennung;
use crate::{Zustand, melde, sperre};

/// Größer ist kein Bild eines Charakters.
const GROESSTES_BILD: u64 = 40 * 1024 * 1024;

/// Ein Charakter in der Übersicht aller.
#[derive(Debug, Serialize)]
pub(crate) struct Karteikarte {
    id: String,
    name: String,
    art: String,
    bild: String,
    level: u32,
    /// Kennungen in den Regeln, leer, solange nichts gewählt ist. Mit `=` davor
    /// ein eigener Name, den die Regeln nicht kennen.
    volk: String,
    /// Nur, solange noch keine Unterklasse gewählt ist (0.6.18).
    klasse: String,
    unterklasse: String,
    /// Der Bogenstil (0.6.27), leer heißt „Kaiserliche Akte“.
    stil: String,
    /// Kennung des Kontos oder `spielleitung`.
    besitzer: String,
    /// Der Wikiartikel über den Charakter (0.6.5).
    artikel: String,
    geaendert: i64,
    /// `gefallen` oder `ruhestand`, sonst leer (0.6.13).
    zustand: String,
    /// `<Kampagne>/<Platz>`, um den er bittet oder den er hat (0.6.8).
    kampagnen: Vec<String>,
    /// So viele Punkte sind nach dem Einlesen noch zu klären (0.6.6).
    offen: usize,
    /// Warum er sich nicht öffnen lässt.
    problem: Option<String>,
}

/// Ein offener Bogen mit allem, was sich daraus ergibt.
#[derive(Debug, Serialize)]
pub(crate) struct Offen {
    bogen: Bogen,
    rechnung: Rechnung,
    kampf: Kampf,
}

/// Ein Aufstieg, bevor er gespeichert ist.
#[derive(Debug, Serialize)]
pub(crate) struct Aufstiegsvorschau {
    angebot: Aufstiegsangebot,
    rechnung: Rechnung,
}

/// Die Bögen, an die der Betrachter darf: die Spielleitung an alle, ein
/// Spieler nur an seine.
pub(crate) struct Platz {
    ordner: Bogenordner,
    /// `None` ist die Spielleitung.
    konto: Option<Kennung>,
}

impl Platz {
    fn wer(&self) -> &str {
        self.konto.as_ref().map_or("spielleitung", |k| k.als_str())
    }

    fn darf(&self, b: &Bogen) -> bool {
        self.konto.as_ref().is_none_or(|k| k.als_str() == b.besitzer)
    }

    /// Liest einen Bogen. Ein fremder sieht aus wie einer, den es nicht gibt.
    pub(crate) fn lies(&self, id: &Kennung) -> Result<Bogen, Fehler> {
        if !self.ordner.pfad(id).is_file() {
            return Err(gibt_es_nicht());
        }
        let b = self.ordner.lies(id)?;
        if self.darf(&b) { Ok(b) } else { Err(gibt_es_nicht()) }
    }
}

/// Wo die Daten liegen und wer sie liest. Ein Spieler nur in seinem eigenen
/// Datenordner: In dem der Spielleitung stünde auch Verdecktes.
pub(crate) fn betrachter(zustand: &Zustand) -> Result<(Datenordner, Option<Kennung>), Fehler> {
    let Some(a) = sperre(&zustand.spieler).clone() else {
        // „Ansehen als …“: Gelesen wird, was dieser Spieler bei sich hätte (0.6.13).
        if let Some((daten, konto)) = crate::ansicht::schatten(zustand)? {
            return Ok((daten, Some(konto)));
        }
        return Ok((als_spielleitung(zustand)?, None));
    };
    let daten = zustand.datenordner()?;
    if daten.spielerzugang().is_none() {
        return Err(Fehler::NurSpielleitung);
    }
    Ok((daten, Some(a.konto)))
}

pub(crate) fn platz(zustand: &Zustand) -> Result<Platz, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    Ok(Platz { ordner: Bogenordner::neu(&daten)?, konto })
}

pub(crate) fn regeln(zustand: &Zustand) -> Result<Regelwerk, Fehler> {
    Regelordner::neu(&betrachter(zustand)?.0)?.lies()
}

/// Die Regeln, nach denen dieser Charakter rechnet: die Grundregeln, darüber
/// die eigenen Regeln seiner Kampagne (0.6.12). Bei der Spielleitung liegen
/// sie im Ordner der Kampagne, bei Spielern in dem, was beigelegt ist.
pub(crate) fn regeln_fuer(zustand: &Zustand, bogen: &Bogen) -> Result<Regelwerk, Fehler> {
    let r = regeln(zustand)?;
    if bogen.kampagnen.is_empty() {
        return Ok(r);
    }
    Ok(kaiserreich_kern::kampagne::Schichten::neu(&betrachter(zustand)?.0, &r).regeln(&r, bogen))
}

fn gibt_es_nicht() -> Fehler {
    Fehler::Regelwerk { grund: "Diesen Charakter gibt es nicht.".into() }
}

pub(crate) fn kennung(id: &str) -> Result<Kennung, Fehler> {
    Kennung::parse(id).map_err(|_| gibt_es_nicht())
}

pub(crate) fn oeffne(zustand: &Zustand, bogen: Bogen) -> Result<Offen, Fehler> {
    let r = regeln_fuer(zustand, &bogen)?;
    let rechnung = rechner::rechne(&r, &bogen);
    Ok(Offen { kampf: kampf::kampf(&r, &bogen, &rechnung), bogen, rechnung })
}

/// Schreibt unter der `schreibsperre` und prüft darin, wer es ist.
fn schreibend<T>(zustand: &Zustand, tu: impl FnOnce(&Platz, Schreiber) -> Result<T, Fehler>) -> Result<T, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let platz = platz(zustand)?;
    let geraet = geraetekennung(zustand)?;
    let aus = tu(&platz, Schreiber { wer: platz.wer(), geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(aus)
}

pub(crate) fn liste(zustand: &Zustand) -> Result<Vec<Karteikarte>, Fehler> {
    let von = |b: &Bogen, art: &str| b.wahl.iter().find(|w| w.art == art).map(|w| if w.vorlage.is_empty() { format!("={}", w.name) } else { w.vorlage.clone() }).unwrap_or_default();
    let platz = platz(zustand)?;
    let mut aus: Vec<Karteikarte> = platz
        .ordner
        .alle()
        .into_iter()
        // Das Profil eines Spielers ist ein Bogen, aber kein Charakter (0.6.13).
        .filter(|g| g.ergebnis.as_ref().map_or(platz.konto.is_none(), |b| platz.darf(b) && b.art != kaiserreich_kern::spielerwelt::PROFIL))
        .map(|g| match g.ergebnis {
            Ok(b) => Karteikarte {
                id: b.id.to_string(),
                art: b.art.clone(),
                bild: b.bild.clone(),
                level: b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0),
                volk: von(&b, "volk"),
                klasse: von(&b, "klasse"),
                unterklasse: von(&b, "unterklasse"),
                geaendert: b.geaendert(),
                zustand: b.zustand.clone(),
                offen: b.pruefliste.len(),
                artikel: b.seiten.iter().find(|s| s.art == "artikel" && s.felder.contains_key("Eigener Artikel")).map(|s| s.ziel.clone()).unwrap_or_default(),
                stil: b.stil,
                besitzer: b.besitzer,
                kampagnen: b.kampagnen,
                name: b.name,
                problem: None,
            },
            Err(e) => Karteikarte {
                id: g.kennung.to_string(),
                name: String::new(),
                art: String::new(),
                bild: String::new(),
                level: 0,
                volk: String::new(),
                klasse: String::new(),
                unterklasse: String::new(),
                artikel: String::new(),
                stil: String::new(),
                besitzer: String::new(),
                geaendert: 0,
                zustand: String::new(),
                kampagnen: Vec::new(),
                offen: 0,
                problem: Some(e.to_string()),
            },
        })
        .collect();
    aus.sort_by_key(|k| std::cmp::Reverse(k.geaendert));
    Ok(aus)
}

fn lege_an(zustand: &Zustand, art: &str) -> Result<Offen, Fehler> {
    let art = if art == "baukasten" { art } else { "charakter" };
    let mut neu = Bogen::neu("");
    neu.art = art.into();
    neu.besitzer = platz(zustand)?.wer().into();
    neu.regeln.satz = kaiserreich_kern::regelwerk::GRUNDSATZ.into();
    let b = schreibend(zustand, |p, s| p.ordner.speichere(None, &neu, s))?;
    oeffne(zustand, b)
}

/// Legt an, was die Vorschau eines alten Bogens zeigte. Er gehört dem, der
/// ihn einliest, und bekommt immer eine neue Kennung.
fn lege_alten_an(zustand: &Zustand, bogen: Bogen) -> Result<Offen, Fehler> {
    let leer = Bogen::neu("");
    let neu = Bogen { id: leer.id, formatversion: leer.formatversion, art: leer.art, besitzer: platz(zustand)?.wer().into(), bild: String::new(), kampagnen: Vec::new(), buch: leer.buch, ersetzt: Vec::new(), ..bogen };
    let b = schreibend(zustand, |p, s| p.ordner.speichere(None, &neu, s))?;
    oeffne(zustand, b)
}

/// Was das Konto, dem ein Bogen gehört, im Wiki sieht. `None`, wenn hier
/// keine Spielleitung sitzt oder der Bogen keinem Spieler gehört.
pub(crate) fn sicht_von<'a>(zustand: &'a Zustand, besitzer: &str) -> Option<impl Fn(&str) -> bool + use<'a>> {
    let daten = als_spielleitung(zustand).ok()?;
    let k = daten.kontenstand(crate::geraet::jetzt()).ok()?.konten.into_iter().find(|k| k.kennung.als_str() == besitzer)?;
    let wer = Betrachter::Spieler { konto: k.kennung, gruppen: k.gruppen };
    Some(move |artikel: &str| crate::bogenreisen::sieht(zustand, &wer, artikel))
}

#[cfg(test)]
pub(crate) fn speichere_fuer_test(zustand: &Zustand, gelesen: &Bogen, neu: &Bogen) -> Result<(), Fehler> {
    speichere(zustand, gelesen, neu).map(|_| ())
}

fn speichere(zustand: &Zustand, gelesen: &Bogen, neu: &Bogen) -> Result<Offen, Fehler> {
    // Übernommene Werte wachsen bei einem Aufstieg um das, was er bringt.
    let r = regeln_fuer(zustand, neu)?;
    // Über das freigegebene Level hinaus steigt bei einem Spieler niemand auf (0.6.12).
    let hoechstes = |b: &Bogen| b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0);
    // Verglichen wird mit dem, was gespeichert ist, nicht mit dem, was das
    // Fenster dafür ausgibt (0.6.13).
    let (daten, konto) = betrachter(zustand)?;
    let da = if konto.is_some() { Bogenordner::neu(&daten)?.lies(&neu.id).ok() } else { None };
    let bisher = da.as_ref().map_or(0, &hoechstes);
    if konto.is_some() && hoechstes(neu) > bisher {
        let grund = regeln(zustand)?;
        let grenze = kaiserreich_kern::kampagne::beigelegt(&grund).iter().filter(|s| da.as_ref().map_or(&neu.kampagnen, |d| &d.kampagnen).iter().take(1).any(|k| k.split('/').next() == Some(s.id.as_str()))).map(|s| s.level_bis).find(|g| *g > 0);
        if let Some(g) = grenze.filter(|g| hoechstes(neu) > *g) {
            return Err(Fehler::Regelwerk { grund: format!("Die Spielleitung hat in dieser Kampagne bisher Level {g} freigegeben.") });
        }
    }
    let neu = &altbogen::fuehre_mit(&r, gelesen, neu);
    let sieht = sicht_von(zustand, &gelesen.besitzer);
    let b = schreibend(zustand, |p, s| {
        // Ein Fenster darf einen weggeworfenen Bogen nicht wieder anlegen.
        if gelesen.id != neu.id || !p.ordner.pfad(&neu.id).is_file() {
            return Err(Fehler::Regelwerk { grund: "Diesen Charakter gibt es nicht mehr. Vielleicht liegt er im Papierkorb.".into() });
        }
        // Wem er gehört, ändert nur `haenge_um`, nicht das Fenster.
        let da = p.lies(&neu.id)?;
        // Ob er gefallen ist und ob eine Blume liegt, hat eigene Wege (0.6.13),
        // ebenso, was auf Blättern der Kampagne steht (0.6.17).
        let fest = |b: &Bogen| Bogen { besitzer: da.besitzer.clone(), zustand: da.zustand.clone(), blume: da.blume, profil: da.profil.clone(), blattnotizen: da.blattnotizen.clone(), ..b.clone() };
        let (mut neu, gelesen) = (fest(neu), fest(gelesen));
        if p.konto.is_none() {
            bogenreise::gib_frei(&r, Some(&gelesen), &mut neu);
            bogenreise::merke_leitung(Some(&gelesen), &mut neu);
            if let Some(sieht) = &sieht {
                neu = bogenreise::mit_sicht(&neu, sieht).unwrap_or(neu);
            }
        } else {
            bogenreise::bewahre(&gelesen, &mut neu);
        }
        p.ordner.speichere(Some(&gelesen), &neu, s)
    })?;
    oeffne(zustand, b)
}

/// Gibt einen Bogen einem anderen Konto oder zurück an die Spielleitung.
fn haenge_um(zustand: &Zustand, id: &str, besitzer: &str) -> Result<Offen, Fehler> {
    als_spielleitung(zustand)?;
    let (id, r) = (kennung(id)?, regeln(zustand)?);
    let b = schreibend(zustand, |p, s| {
        if besitzer != "spielleitung" {
            let konten = p.ordner.daten().kontenstand(crate::geraet::jetzt())?.konten;
            if !konten.iter().any(|k| k.geloescht.is_none() && k.kennung.als_str() == besitzer) {
                return Err(Fehler::KontoFehlt);
            }
        }
        let da = p.lies(&id)?;
        let mut neu = Bogen { besitzer: besitzer.into(), ..da.clone() };
        // Was der eine verdeckt entschied, liest der andere nicht (0.6.14).
        if da.besitzer != besitzer {
            (neu.abgaben, neu.antraege) = (vec![], vec![]);
            // Auch nicht, was er auf Blätter der Kampagne schrieb (0.6.17).
            neu.blattnotizen.clear();
            neu.ersetzt.retain(|e| !e.ort.starts_with("blattnotizen/"));
        }
        bogenreise::gib_frei(&r, Some(&da), &mut neu);
        bogenreise::merke_leitung(Some(&da), &mut neu);
        let neu = p.ordner.speichere(Some(&da), &neu, s)?;
        // Sein Grab zieht mit um (0.6.13).
        kaiserreich_kern::spielerwelt::Weltordner::neu(p.ordner.daten())?.haenge_um(&id, besitzer, s)?;
        Ok(neu)
    })?;
    oeffne(zustand, b)
}

fn vorschau(zustand: &Zustand, bogen: &Bogen, level: u32) -> Result<Aufstiegsvorschau, Fehler> {
    let r = regeln_fuer(zustand, bogen)?;
    let bogen = match platz(zustand)?.lies(&bogen.id) {
        Ok(da) => altbogen::fuehre_mit(&r, &da, bogen),
        Err(_) => bogen.clone(),
    };
    Ok(Aufstiegsvorschau { angebot: kampf::angebot(&r, &bogen, level), rechnung: rechner::rechne(&r, &bogen) })
}

/// Legt einen Zauber in die Regeln, damit ihn mehrere Charaktere nutzen und
/// er an einer Stelle geändert wird. Ein offener Regelentwurf bleibt, wie er ist.
fn teile_zauber(zustand: &Zustand, zauber: Eintrag) -> Result<(), Fehler> {
    if zauber.liste != "zauber" {
        return Err(Fehler::Regelwerk { grund: "Auf diesem Weg lassen sich nur Zauber teilen.".into() });
    }
    let _schreiben = sperre(&zustand.schreibsperre);
    let ordner = Regelordner::neu(&als_spielleitung(zustand)?)?;
    let geraet = geraetekennung(zustand)?;
    // Zwei Zauber mit demselben Namen entstehen hier nicht mehr (0.6.19). Wer
    // seinen Namen schon hatte, behält ihn.
    let klein = |t: &str| t.trim().to_lowercase();
    let regeln = ordner.lies()?;
    let gleich = |e: &&Eintrag| e.liste == "zauber" && klein(&e.name) == klein(&zauber.name);
    if !regeln.eintraege.iter().filter(gleich).any(|e| e.id == zauber.id) && regeln.eintraege.iter().any(|e| gleich(&e)) {
        return Err(Fehler::Regelwerk { grund: format!("In der Zauberliste gibt es schon einen Zauber „{}“.", zauber.name.trim()) });
    }
    if zauber.element.is_empty() {
        return Err(Fehler::Regelwerk { grund: "Ein Zauber ohne Element kann nicht in die Zauberliste.".into() });
    }
    let entwurf = Entwurf { notiz: format!("Zauber „{}“", zauber.name), eintraege: vec![zauber], ..Default::default() };
    let stand = ordner.pruefe(&entwurf)?.stand;
    ordner.uebernimm(&entwurf, &stand, Schreiber { wer: "spielleitung", geraet: &geraet }).map(|_| ())
}

/// Setzt einen Charakter auf Null (0.6.19). Der Stand davor liegt danach als
/// eigener Charakter der Spielleitung in ihrem Papierkorb. Dem Spieler gehört
/// die Kopie nie, darum erfährt er nichts davon.
fn setze_auf_null(zustand: &Zustand, id: &str, tag: &str) -> Result<Offen, Fehler> {
    als_spielleitung(zustand)?;
    let id = kennung(id)?;
    let b = schreibend(zustand, |p, s| {
        let da = p.lies(&id)?;
        let name = format!("{} (vor „Auf Null“{})", if da.name.trim().is_empty() { "Charakter" } else { da.name.trim() }, if tag.is_empty() { String::new() } else { format!(", {tag}") });
        let kopie = p.ordner.kopiere_mit(&id, &name, s, |b| Bogen { besitzer: "spielleitung".into(), kampagnen: Vec::new(), zustand: String::new(), blume: false, ..b })?;
        p.ordner.wirf_weg(&kopie.id)?;
        p.ordner.speichere(Some(&da), &kaiserreich_kern::aufnull::auf_null(&da), s)
    })?;
    oeffne(zustand, b)
}

/// Liefert die Kennung des Eintrags im Papierkorb.
fn wirf_weg(zustand: &Zustand, id: &Kennung) -> Result<String, Fehler> {
    schreibend(zustand, |p, _| {
        // Einen unlesbaren darf nur die Spielleitung wegräumen.
        if p.konto.is_some() {
            p.lies(id)?;
        }
        let eintrag = p.ordner.wirf_weg(id)?;
        p.ordner.daten().merke_weggeworfen(id)?;
        Ok(eintrag)
    })
}

/// Legt ein Bild neben den Bogen, für den Charakter oder einen Gegenstand.
/// Verkleinert wird vor der Sperre.
fn setze_bild(zustand: &Zustand, id: &str, gegenstand: Option<&str>, roh: &[u8]) -> Result<Offen, Fehler> {
    let id = kennung(id)?;
    platz(zustand)?.lies(&id)?;
    let (gross, _) = crate::feedbackbefehle::verkleinere(roh)?;
    let b = schreibend(zustand, |p, s| {
        let da = p.lies(&id)?;
        let bild = p.ordner.lege_bild(&id, &gross)?;
        let mut neu = da.clone();
        match gegenstand {
            None => neu.bild = bild,
            Some(g) => match neu.gegenstaende.iter_mut().map(|x| (&x.id, &mut x.bild)).chain(neu.begleiter.iter_mut().map(|x| (&x.id, &mut x.bild))).find(|(id, _)| *id == g) {
                Some((_, alt)) => *alt = bild,
                None => return Err(Fehler::Regelwerk { grund: "Das gibt es an diesem Bogen nicht mehr.".into() }),
            },
        }
        p.ordner.speichere(Some(&da), &neu, s)
    })?;
    oeffne(zustand, b)
}

pub(crate) fn bild(zustand: &Zustand, id: &str, name: &str) -> Result<Option<String>, Fehler> {
    let (platz, id) = (platz(zustand)?, kennung(id)?);
    platz.lies(&id)?;
    let Some(pfad) = platz.ordner.bildpfad(&id, name) else { return Ok(None) };
    Ok(Some(format!("data:image/jpeg;base64,{}", base64::kodiere(&ablage::lies_bytes(&pfad)?))))
}

async fn nebenher<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&AppHandle, &Zustand) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    let abgestuerzt = |_| Fehler::Regelwerk { grund: "Das ist abgestürzt. Die Stelle steht im Fehlerbericht.".into() };
    tauri::async_runtime::spawn_blocking(move || tu(&app, &app.state::<Zustand>())).await.map_err(abgestuerzt)?
}

/// Sagt offenen Seiten, dass sich etwas geändert hat.
pub(crate) fn melde_neu(app: &AppHandle) {
    melde(app, "boegen", "app", ());
}

async fn aendernd<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&AppHandle, &Zustand) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    nebenher(app, |app, z| tu(app, z).inspect(|_| melde_neu(app))).await
}

#[tauri::command]
pub(crate) async fn boegen_liste(app: AppHandle) -> Result<Vec<Karteikarte>, Fehler> {
    nebenher(app, |_, z| {
        // Einmal je Programmstart: Danach holt Strg+Z gelöschte PDFs zurück (0.6.26).
        static GERAEUMT: std::sync::Once = std::sync::Once::new();
        if !GERAEUMT.is_completed() && crate::ansicht::darf_aendern(z).is_ok() {
            let _schreiben = sperre(&z.schreibsperre);
            if let Ok(p) = platz(z) {
                GERAEUMT.call_once(|| p.ordner.raeume_anhaenge());
            }
        }
        liste(z)
    })
    .await
}

/// Mehr PDFs passen nicht an einen Charakter.
const PDFS: usize = 5;

#[derive(Debug, Default, Serialize)]
pub(crate) struct NeuePdfs {
    dateien: Vec<Anhang>,
    /// Was nicht passte, mit Grund.
    abgelehnt: Vec<String>,
}

fn lege_pdfs(zustand: &Zustand, id: &str, pfade: &[std::path::PathBuf]) -> Result<NeuePdfs, Fehler> {
    let id = kennung(id)?;
    let mut aus = NeuePdfs::default();
    for p in pfade {
        let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let zu = |grund: &str| Err(Fehler::Regelwerk { grund: grund.into() });
        let gelegt = match std::fs::metadata(p) {
            Err(_) => zu("Diese Datei lässt sich nicht lesen."),
            // Vor dem Lesen: Eine riesige Datei soll den Speicher nicht füllen.
            Ok(m) if m.len() > kaiserreich_kern::kampagne::GROESSTE_ABLAGE as u64 => zu("Diese Datei ist größer als 10 MB."),
            Ok(_) => ablage::lies_bytes(p).and_then(|b| {
                schreibend(zustand, |platz, _| {
                    if platz.lies(&id)?.anhaenge.len() + aus.dateien.len() >= PDFS {
                        return zu("An einen Charakter passen höchstens fünf PDFs.");
                    }
                    platz.ordner.lege_anhang(&id, &b)
                })
            }),
        };
        match gelegt {
            Ok(a) => aus.dateien.push(Anhang { name, ..a }),
            Err(f) => aus.abgelehnt.push(format!("{name}: {f}")),
        }
    }
    Ok(aus)
}

/// Fragt nach PDFs und legt sie neben den Bogen (0.6.26). Die Zeilen dazu
/// schreibt die Oberfläche, damit Strg+Z sie zurücknimmt.
#[tauri::command]
pub(crate) async fn bogen_pdf_waehlen(app: AppHandle, id: String) -> Result<NeuePdfs, Fehler> {
    nebenher(app, move |app, z| {
        platz(z)?.lies(&kennung(&id)?)?;
        let wahl = app.dialog().file().set_title("PDFs für den Charakter").add_filter("PDF", &["pdf"]).blocking_pick_files();
        crate::ansicht::darf_aendern(z)?;
        lege_pdfs(z, &id, &wahl.into_iter().flatten().filter_map(|w| w.into_path().ok()).collect::<Vec<_>>())
    })
    .await
}

/// Wo eine PDF-Datei liegt, damit die App sie zeigen kann: am eigenen Bogen
/// oder, mit `kampagne`, was ein Mitspieler dort teilt.
pub(crate) fn pdf_pfad(zustand: &Zustand, bogen: &str, kampagne: Option<&str>, datei: &str) -> Result<String, Fehler> {
    let fehlt = || Fehler::Regelwerk { grund: "Diese Datei ist noch nicht angekommen, oder es gibt sie nicht mehr.".into() };
    let pfad = if let Some(k) = kampagne {
        let (daten, _) = betrachter(zustand)?;
        let genannt = kaiserreich_kern::kampagne::beigelegt(&Regelordner::neu(&daten)?.lies()?).iter().any(|s| s.id == k && s.anhaenge.iter().any(|a| a.datei == datei && a.bogen == bogen));
        if genannt { kaiserreich_kern::kampagne::Kampagnenordner::neu(&daten)?.dateipfad(&kennung(k)?, datei) } else { None }
    } else {
        let platz = platz(zustand)?;
        let b = platz.lies(&kennung(bogen)?)?;
        if b.anhaenge.iter().any(|a| a.datei == datei) { platz.ordner.anhangpfad(&b.id, datei) } else { None }
    }
    .ok_or_else(fehlt)?;
    if zustand.ort().is_none_or(|o| !pfad.starts_with(&o.pfad)) {
        return Err(Fehler::Regelwerk { grund: "In „Ansehen als …“ lässt sich eine PDF-Datei nicht öffnen. Der Spieler selbst kann es.".into() });
    }
    Ok(pfad.to_string_lossy().into_owned())
}

#[tauri::command]
pub(crate) async fn bogen_pdf_pfad(app: AppHandle, id: String, datei: String, kampagne: Option<String>) -> Result<String, Fehler> {
    nebenher(app, move |_, z| pdf_pfad(z, &id, kampagne.as_deref(), &datei)).await
}

#[tauri::command]
pub(crate) async fn bogen_lesen(app: AppHandle, id: String) -> Result<Offen, Fehler> {
    nebenher(app, move |_, z| oeffne(z, platz(z)?.lies(&kennung(&id)?)?)).await
}

#[tauri::command]
pub(crate) async fn bogen_anlegen(app: AppHandle, art: String) -> Result<Offen, Fehler> {
    aendernd(app, move |_, z| lege_an(z, &art)).await
}

#[tauri::command]
pub(crate) async fn bogen_speichern(app: AppHandle, gelesen: Bogen, neu: Bogen) -> Result<Offen, Fehler> {
    aendernd(app, move |_, z| speichere(z, &gelesen, &neu)).await
}

#[tauri::command]
pub(crate) async fn bogen_kopieren(app: AppHandle, id: String, name: String) -> Result<Offen, Fehler> {
    aendernd(app, move |_, z| {
        let id = kennung(&id)?;
        let b = schreibend(z, |p, s| {
            p.lies(&id)?;
            p.ordner.kopiere(&id, &name, s)
        })?;
        oeffne(z, b)
    })
    .await
}

/// Liefert die Kennung des Eintrags im Papierkorb.
#[tauri::command]
pub(crate) async fn bogen_wegwerfen(app: AppHandle, id: String) -> Result<String, Fehler> {
    aendernd(app, move |_, z| {
        let id = kennung(&id)?;
        wirf_weg(z, &id)
    })
    .await
}

/// Setzt einen Charakter auf Null. `tag` steht im Namen der stillen Kopie.
#[tauri::command]
pub(crate) async fn bogen_auf_null(app: AppHandle, id: String, tag: String) -> Result<Offen, Fehler> {
    aendernd(app, move |_, z| setze_auf_null(z, &id, &tag)).await
}

/// Die Werte auf einem späteren Level (0.6.4).
#[derive(Debug, Serialize)]
pub(crate) struct Levelschau {
    rechnung: Rechnung,
    /// So viele Würfe stehen mit ihrem Durchschnitt darin.
    geschaetzt: usize,
    /// Bis dahin kommt eine Nebenklasse dazu, und es ist noch keine gewählt.
    nebenklasse: bool,
}

/// Rechnet nur vor. Gespeichert wird nichts.
#[tauri::command]
pub(crate) async fn bogen_bei_level(app: AppHandle, bogen: Bogen, level: u32, vorrat: String) -> Result<Levelschau, Fehler> {
    nebenher(app, move |_, z| {
        let r = regeln_fuer(z, &bogen)?;
        let (b, geschaetzt) = kampf::bei_level(&r, &bogen, level.min(100), &vorrat);
        Ok(Levelschau { rechnung: rechner::rechne(&r, &b), geschaetzt, nebenklasse: kampf::angebot(&r, &b, level).nebenklasse })
    })
    .await
}

/// Fragt nach einer Excel-Datei und zeigt, was ankäme. Geschrieben wird nichts.
#[tauri::command]
pub(crate) async fn bogen_alten_lesen(app: AppHandle) -> Result<Option<Vorschau>, Fehler> {
    nebenher(app, |app, z| lies_excel(app, &regeln(z)?)).await
}

/// Fragt nach einer Excel-Datei. Sie wird nur gelesen.
fn lies_excel(app: &AppHandle, r: &Regelwerk) -> Result<Option<Vorschau>, Fehler> {
    let wahl = app.dialog().file().set_title("Alten Charakterbogen auswählen").add_filter("Excel-Datei", &["xlsx"]).blocking_pick_file();
    let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
    if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > altbogen::GROESSTE_DATEI) {
        return Err(Fehler::Regelwerk { grund: "Die Datei ist zu groß (mehr als 60 MB).".into() });
    }
    let name = pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    altbogen::lies(r, &ablage::lies_bytes(&pfad)?, &name).map(Some)
}

/// Stellt eine Excel-Datei neben einen vorhandenen Bogen (0.6.22).
/// Geschrieben wird nichts.
#[tauri::command]
pub(crate) async fn bogen_excel_vergleichen(app: AppHandle, id: String) -> Result<Option<Abgleich>, Fehler> {
    nebenher(app, move |app, z| {
        let da = platz(z)?.lies(&kennung(&id)?)?;
        let r = regeln_fuer(z, &da)?;
        Ok(lies_excel(app, &r)?.map(|v| abgleich::vergleiche(&r, &da, &v)))
    })
    .await
}

/// Was beim Auffrischen aus Excel gewählt wurde.
#[derive(serde::Deserialize)]
pub(crate) struct Excelwahl {
    gelesen: Bogen,
    vorteile: Vec<Altvorteil>,
    auswahl: Auswahl,
    /// Steht im Namen der Kopie.
    tag: String,
}

/// Legt erst eine Kopie des Bogens in den Baukasten und liefert dann den
/// aufgefrischten Bogen. Gespeichert wird er auf dem gewöhnlichen Weg, damit
/// er sich zurücknehmen lässt.
fn frische_auf(zustand: &Zustand, bogen: &Bogen, w: &Excelwahl) -> Result<Bogen, Fehler> {
    let r = regeln_fuer(zustand, bogen)?;
    let id = bogen.id.clone();
    let neu = abgleich::uebernimm(&r, bogen, &w.gelesen, &w.vorteile, &w.auswahl);
    schreibend(zustand, |p, s| {
        let da = p.lies(&id)?;
        let name = format!("{} (vor dem Auffrischen aus Excel, {})", if da.name.trim().is_empty() { "Charakter" } else { da.name.trim() }, w.tag);
        let besitzer = p.wer().to_string();
        p.ordner.kopiere_mit(&id, &name, s, |b| Bogen { besitzer, art: "baukasten".into(), kampagnen: Vec::new(), zustand: String::new(), blume: false, ..b })
    })?;
    Ok(neu)
}

#[tauri::command]
pub(crate) async fn bogen_excel_auffrischen(app: AppHandle, bogen: Bogen, wahl: Excelwahl) -> Result<Bogen, Fehler> {
    aendernd(app, move |_, z| frische_auf(z, &bogen, &wahl)).await
}

#[tauri::command]
pub(crate) async fn bogen_alten_anlegen(app: AppHandle, bogen: Bogen) -> Result<Offen, Fehler> {
    aendernd(app, move |_, z| lege_alten_an(z, bogen)).await
}

/// Fragt nach einer Datei mit Kacheln und zeigt, was dazukäme (0.6.22).
/// Geschrieben wird nichts.
#[tauri::command]
pub(crate) async fn bogen_kacheln_lesen(app: AppHandle, id: String) -> Result<Option<Kachelvorschau>, Fehler> {
    nebenher(app, move |app, z| {
        let r = regeln_fuer(z, &platz(z)?.lies(&kennung(&id)?)?)?;
        let wahl = app.dialog().file().set_title("Kacheln einlesen").add_filter("Kacheln (.json)", &["json"]).blocking_pick_file();
        let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > kacheldatei::GROESSTE) {
            return Err(Fehler::Regelwerk { grund: "Die Datei ist zu groß (mehr als 4 MB).".into() });
        }
        let name = pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        kacheldatei::lies(&r, &ablage::lies_bytes(&pfad)?, &name).map(Some)
    })
    .await
}

/// Sichert Kacheln eines Bogens als Datei (0.6.22). Liefert, wohin.
#[tauri::command]
pub(crate) async fn bogen_kacheln_sichern(app: AppHandle, id: String, seiten: Vec<String>) -> Result<Option<String>, Fehler> {
    nebenher(app, move |app, z| {
        let text = kacheldatei::schreibe(&platz(z)?.lies(&kennung(&id)?)?, &seiten)?;
        let wahl = app.dialog().file().set_title("Kacheln sichern").set_file_name("Kacheln.json").add_filter("Kacheln (.json)", &["json"]).blocking_save_file();
        let Some(ziel) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
        ablage::schreibe_atomar(&ziel, text.as_bytes())?;
        Ok(Some(ziel.to_string_lossy().into_owned()))
    })
    .await
}

/// Fragt nach einem Bild. `None`, wenn die Spielleitung abbricht.
#[tauri::command]
pub(crate) async fn bogen_bild_waehlen(app: AppHandle, id: String, gegenstand: Option<String>) -> Result<Option<Offen>, Fehler> {
    aendernd(app, move |app, z| {
        betrachter(z)?;
        let wahl = app.dialog().file().set_title("Bild auswählen").add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).blocking_pick_file();
        let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > GROESSTES_BILD) {
            return Err(Fehler::Regelwerk { grund: "Das Bild ist zu groß (mehr als 40 MB).".into() });
        }
        crate::ansicht::darf_aendern(z)?;
        setze_bild(z, &id, gegenstand.as_deref(), &ablage::lies_bytes(&pfad)?).map(Some)
    })
    .await
}

/// Das Bild als Text für die Oberfläche. `None`, wenn es fehlt.
/// Zählt die Suchen nach Wunsch-Grundwerten: Eine neue oder „Abbrechen“ hält die alte an.
static WUNSCHSUCHE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Danach gibt es auf jeden Fall ein Ergebnis, mit Luft zu den zugesagten fünf Sekunden.
const WUNSCHZEIT: std::time::Duration = std::time::Duration::from_millis(4000);

/// Sucht Wege zu Wunsch-Grundwerten (0.6.26). Gespeichert wird nichts.
#[tauri::command]
pub(crate) async fn bogen_wunsch(app: AppHandle, bogen: Bogen, level: u32, wunsch: std::collections::BTreeMap<String, i64>) -> Result<rechner::wunsch::Ergebnis, Fehler> {
    use std::sync::atomic::Ordering::SeqCst;
    let lauf = WUNSCHSUCHE.fetch_add(1, SeqCst) + 1;
    nebenher(app, move |_, z| {
        let beginn = std::time::Instant::now();
        let r = regeln_fuer(z, &bogen)?;
        Ok(rechner::wunsch::suche(&r, &bogen, level.min(100), &wunsch, &|| WUNSCHSUCHE.load(SeqCst) != lauf || beginn.elapsed() > WUNSCHZEIT))
    })
    .await
}

#[tauri::command]
pub(crate) fn bogen_wunsch_abbrechen() {
    WUNSCHSUCHE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

/// Der Bogen mit diesem Weg, soweit er jetzt schon gilt. Gespeichert wird erst danach, wie jede andere Änderung.
#[tauri::command]
pub(crate) async fn bogen_wunsch_anwenden(app: AppHandle, bogen: Bogen, weg: rechner::wunsch::Weg) -> Result<Bogen, Fehler> {
    nebenher(app, move |_, z| Ok(rechner::wunsch::uebernimm(&regeln_fuer(z, &bogen)?, &bogen, &weg))).await
}

#[tauri::command]
pub(crate) async fn bogen_bild(app: AppHandle, id: String, name: String) -> Result<Option<String>, Fehler> {
    nebenher(app, move |_, z| bild(z, &id, &name)).await
}

#[tauri::command]
pub(crate) async fn bogen_pruefen(app: AppHandle, id: String) -> Result<Bericht, Fehler> {
    nebenher(app, move |_, z| {
        let bogen = platz(z)?.lies(&kennung(&id)?)?;
        Ok(bogenpruefung::pruefe(&regeln_fuer(z, &bogen)?, &bogen))
    })
    .await
}

/// Rechnet einen Aufstieg vor. Gespeichert wird dabei nichts.
#[tauri::command]
pub(crate) async fn bogen_aufstieg(app: AppHandle, bogen: Bogen, level: u32) -> Result<Aufstiegsvorschau, Fehler> {
    nebenher(app, move |_, z| vorschau(z, &bogen, level)).await
}

#[tauri::command]
pub(crate) async fn bogen_zauber_teilen(app: AppHandle, zauber: Eintrag) -> Result<(), Fehler> {
    nebenher(app, move |app, z| {
        teile_zauber(z, zauber)?;
        crate::regelbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) async fn bogen_verlauf(app: AppHandle, id: String) -> Result<Vec<Aenderung>, Fehler> {
    nebenher(app, move |_, z| {
        als_spielleitung(z)?;
        Ok(platz(z)?.ordner.verlauf(&kennung(&id)?))
    })
    .await
}

/// Ordnet einen Charakter einem Spieler zu. `besitzer` ist die Kennung des
/// Kontos oder `spielleitung`.
#[tauri::command]
pub(crate) async fn bogen_umhaengen(app: AppHandle, id: String, besitzer: String) -> Result<Offen, Fehler> {
    aendernd(app, move |_, z| haenge_um(z, &id, &besitzer)).await
}

#[cfg(test)]
#[path = "bogenbefehle_tests.rs"]
mod tests;
