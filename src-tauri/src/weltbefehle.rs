//! Friedhöfe, Akten, Profile und die Seite „Spieler“ in der App (0.6.13).
//! Der Kern rechnet und filtert (`kern/src/spielerwelt.rs`); jeder Befehl
//! hier prüft selbst, wer ihn ruft.

use std::collections::{BTreeMap, BTreeSet};

use kaiserreich_kern::bogen::{Bogen, Bogenordner, Profilangabe, Schreiber};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::regelwerk::Regelordner;
use kaiserreich_kern::sammler::Jahreswerte;
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::spielerwelt::{self as welt, Abschied, Blick, Festkopf, Festteil, Spielerwelt, Weltordner, Weltsicht};
use kaiserreich_kern::{Fehler, ablage, base64};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::bogenbefehle::{betrachter, kennung, melde_neu, regeln, sicht_von};
use crate::dienstbefehle::als_spielleitung;
use crate::regelbefehle::geraetekennung;
use crate::{Zustand, sperre};

/// Länger ist keine Angabe im Profil.
const LAENGSTE_ANGABE: usize = 4000;
/// Was ein Spieler an seinem Profil einträgt.
const ANGABEN: [&str; 16] = [
    "bild", "hintergrund", "seitenbild", "zitat", "aktuell", "pin1", "pin2", "pin3", "notiz", "bloecke", "besonders1", "besonders2", "besonders3", "besonderer1", "besonderer2", "besonderer3",
];

fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

fn lesbare(o: &Bogenordner) -> Vec<Bogen> {
    o.alle().into_iter().filter_map(|g| g.ergebnis.ok()).collect()
}

/// Friedhöfe und Profile, wie der Betrachter sie sieht. `als` zeigt der
/// Spielleitung die Sicht eines Kontos.
pub(crate) fn stand(zustand: &Zustand, als: Option<&str>) -> Result<Weltsicht, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let ordner = Weltordner::neu(&daten)?;
    let boegen = lesbare(&Bogenordner::neu(&daten)?);
    let r = Regelordner::neu(&daten)?.lies()?;
    if let Some(konto) = konto {
        // Was von der Spielleitung kam, mit dem, was er hier selbst geändert hat.
        let mut w = welt::beigelegt(&r);
        let wer = sperre(&zustand.betrachter).clone();
        welt::mit_eigenem(&mut w, konto.als_str(), &boegen, &|a| crate::bogenreisen::sieht(zustand, &wer, a));
        return Ok(w);
    }
    let konten = welt::konten(&daten)?;
    match als {
        None => Ok(welt::sicht_der_leitung(&ordner.lies()?, &konten, &boegen, &r, &Blick { konto: "", sieht: &|_| true, todestag: &|a| crate::bogenreisen::todestag(zustand, &Betrachter::Spielleiter, a) })),
        Some(konto) => {
            let k = daten.kontenstand(crate::geraet::jetzt())?.konten.into_iter().find(|k| k.kennung.als_str() == konto).ok_or(Fehler::KontoFehlt)?;
            let wer = Betrachter::Spieler { konto: k.kennung, gruppen: k.gruppen };
            let sieht = |a: &str| crate::bogenreisen::sieht(zustand, &wer, a);
            let blick = Blick { konto, sieht: &sieht, todestag: &|a| crate::bogenreisen::todestag(zustand, &wer, a) };
            Ok(ordner.sicht_mit_dateien(&blick, &konten, &boegen, &r)?.0)
        }
    }
}

/// Setzt den Stand eines Charakters. Nur die Spielleitung.
fn setze_stand(zustand: &Zustand, id: &str, stand: &str, wie: &Abschied) -> Result<(), Fehler> {
    let daten = als_spielleitung(zustand)?;
    let id = kennung(id)?;
    let da = Bogenordner::neu(&daten)?.lies(&id)?;
    let r = regeln(zustand)?;
    let geraet = geraetekennung(zustand)?;
    let sieht = sicht_von(zustand, &da.besitzer);
    let sieht = |a: &str| sieht.as_ref().is_none_or(|s| s(a));
    let _schreiben = sperre(&zustand.schreibsperre);
    Weltordner::neu(&daten)?.setze_stand(&r, &id, stand, wie, &sieht, Schreiber { wer: "spielleitung", geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

/// Hält einen Charakter fest, wie er gerade ist.
fn halte_fest(zustand: &Zustand, id: &str, name: &str) -> Result<Vec<Festkopf>, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let id = kennung(id)?;
    let da = Bogenordner::neu(&daten)?.lies(&id)?;
    let r = regeln(zustand)?;
    let sieht = sicht_von(zustand, &da.besitzer);
    let ordner = Weltordner::neu(&daten)?;
    let f = ordner.friere(&r, &da, name.trim(), &|a| sieht.as_ref().is_none_or(|s| s(a)), crate::geraet::jetzt() as i64 * 1000)?;
    let _schreiben = sperre(&zustand.schreibsperre);
    ordner.lege_fest_ab(&f)?;
    Ok(ordner.feste(&id))
}

/// Eine feste Fassung zum Ansehen. Die Spielleitung bekommt die ganze, ein
/// Spieler nur, was bei ihm ankam.
pub(crate) fn fest(zustand: &Zustand, bogen: &str, fassung: &str, datei: &str) -> Result<Festteil, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let ordner = Weltordner::neu(&daten)?;
    if konto.is_none() {
        return Ok(ordner.lies_fest(&kennung(bogen)?, &kennung(fassung)?)?.leitung);
    }
    let r = Regelordner::neu(&daten)?.lies()?;
    let nennt = welt::beigelegt(&r).spieler.iter().flat_map(|s| &s.graeber).any(|g| !g.datei.is_empty() && g.datei == datei);
    let pfad = ordner.reisedatei(datei).filter(|_| nennt).ok_or_else(|| kaputt("Dieser Bogen ist nicht (mehr) freigegeben."))?;
    serde_json::from_str(&ablage::lies_text(&pfad)?).map_err(|_| kaputt("Dieser Bogen lässt sich nicht lesen."))
}

/// Ein Bild der Spielerwelt. `wer` ist der Bogen oder die Akte, zu der es gehört.
pub(crate) fn bild(zustand: &Zustand, wer: &str, name: &str) -> Result<Option<String>, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let (ordner, boegen) = (Weltordner::neu(&daten)?, Bogenordner::neu(&daten)?);
    let id = Kennung::parse(wer).ok();
    // Ein Spieler hat nur die Dateien, die zu ihm reisten, und die eigenen Bögen.
    let eigener = |k: &Kennung| konto.is_none() || boegen.lies(k).is_ok_and(|b| konto.as_ref().is_some_and(|x| x.als_str() == b.besitzer));
    let pfad = id
        .as_ref()
        .filter(|k| eigener(k))
        .and_then(|k| boegen.bildpfad(k, name).or_else(|| konto.is_none().then(|| ordner.archivbild(k, name)).flatten()))
        .or_else(|| if name.ends_with(".jpg") { ordner.reisedatei(name) } else { None })
        .or_else(|| {
            let w = konto.is_none().then(|| ordner.lies().ok()).flatten()?;
            w.akten.iter().find(|a| a.id == wer && a.bild == name).and_then(|a| ordner.bildpfad(a))
        });
    let Some(pfad) = pfad else { return Ok(None) };
    Ok(Some(format!("data:image/jpeg;base64,{}", base64::kodiere(&ablage::lies_bytes(&pfad)?))))
}

/// Speichert Akten und Bilderlisten. Plätze der Steine vergibt nur die App.
fn speichere(zustand: &Zustand, gelesen: &Spielerwelt, neu: &Spielerwelt) -> Result<Spielerwelt, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let geraet = geraetekennung(zustand)?;
    let _schreiben = sperre(&zustand.schreibsperre);
    let aus = Weltordner::neu(&daten)?.speichere_akten(gelesen, neu, Schreiber { wer: "spielleitung", geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(aus)
}

/// Ändert den eigenen Bogen eines Spielers unter der Sperre.
fn als_besitzer(zustand: &Zustand, tu: impl FnOnce(&Bogenordner, &Kennung, Schreiber) -> Result<(), Fehler>) -> Result<(), Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let konto = konto.ok_or_else(|| kaputt("Das entscheidet der Spieler selbst."))?;
    let geraet = geraetekennung(zustand)?;
    let _schreiben = sperre(&zustand.schreibsperre);
    tu(&Bogenordner::neu(&daten)?, &konto, Schreiber { wer: konto.als_str(), geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

/// Legt eine Blume ans eigene Grab oder nimmt sie weg.
fn setze_blume(zustand: &Zustand, id: &str, an: bool) -> Result<(), Fehler> {
    let id = kennung(id)?;
    als_besitzer(zustand, |o, konto, s| {
        let da = o.lies(&id).ok().filter(|b| b.besitzer == konto.als_str() && b.zustand == welt::GEFALLEN).ok_or_else(|| kaputt("Eine Blume gibt es nur am eigenen Grab."))?;
        o.speichere(Some(&da), &Bogen { blume: an, ..da.clone() }, s).map(|_| ())
    })
}

/// Schreibt Angaben ins eigene Profil. Ein leerer Wert nimmt sie heraus.
fn setze_profil(zustand: &Zustand, angaben: Vec<Profilangabe>) -> Result<(), Fehler> {
    if angaben.iter().any(|a| !ANGABEN.contains(&a.id.as_str()) || a.wert.chars().count() > LAENGSTE_ANGABE) {
        return Err(kaputt("Diese Angabe passt nicht ins Profil."));
    }
    als_besitzer(zustand, |o, konto, s| {
        let da = lesbare(o).into_iter().find(|b| b.art == welt::PROFIL && b.besitzer == konto.als_str());
        let mut neu = da.clone().unwrap_or_else(|| Bogen { art: welt::PROFIL.into(), besitzer: konto.to_string(), ..Bogen::neu("") });
        for a in angaben {
            neu.profil.retain(|p| p.id != a.id);
            if !a.wert.trim().is_empty() {
                neu.profil.push(Profilangabe { id: a.id, wert: a.wert.trim().into(), ..Default::default() });
            }
        }
        o.speichere(da.as_ref(), &neu, s).map(|_| ())
    })
}

// ---------- Eine Liste früherer Charaktere ----------

/// Eine Zeile der Liste, noch nicht übernommen.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Listenzeile {
    /// Mehrere, wenn derselbe Charakter in mehreren Zeilen steht.
    kampagnen: Vec<String>,
    name: String,
    volk: String,
    spieler: String,
    /// Wie er in der Datei steht.
    angabe: String,
    todestag: String,
    /// `gefallen`, `lebt` oder `offen`; so liest ihn die App.
    stand: String,
    /// Artikel, die so heißen. Verknüpft wird erst, was die Spielleitung bestätigt.
    vorschlaege: Vec<(String, String)>,
}

/// Zerlegt eine Zeile mit Trennzeichen, Anführungszeichen eingeschlossen.
fn zellen(zeile: &str, trenner: char) -> Vec<String> {
    let (mut aus, mut wort, mut innen) = (vec![], String::new(), false);
    let mut z = zeile.chars().peekable();
    while let Some(c) = z.next() {
        match c {
            '"' if innen && z.peek() == Some(&'"') => {
                wort.push('"');
                z.next();
            }
            '"' => innen = !innen,
            c if c == trenner && !innen => aus.push(std::mem::take(&mut wort).trim().to_string()),
            c => wort.push(c),
        }
    }
    aus.push(wort.trim().to_string());
    aus
}

/// Liest eine CSV-Datei mit Kopfzeile. Die Spalten dürfen in jeder Folge stehen.
fn lies_liste(text: &str) -> Result<Vec<Listenzeile>, Fehler> {
    let text = text.trim_start_matches('\u{feff}');
    let mut zeilen = text.lines().filter(|z| !z.trim().is_empty());
    let kopf = zeilen.next().ok_or_else(|| kaputt("Diese Datei ist leer."))?;
    let trenner = [';', '\t', ','].into_iter().find(|t| kopf.contains(*t)).unwrap_or(';');
    let kopf: Vec<String> = zellen(kopf, trenner).iter().map(|k| k.to_lowercase()).collect();
    let spalte = |namen: &[&str]| kopf.iter().position(|k| namen.contains(&k.as_str())).or_else(|| kopf.iter().position(|k| namen.iter().any(|n| k.starts_with(n))));
    let (name, spieler) = (spalte(&["charakter", "name"]), spalte(&["spieler"]));
    let (Some(name), Some(spieler)) = (name, spieler) else { return Err(kaputt("In der ersten Zeile fehlen die Spalten „Charakter“ und „Spieler“.")) };
    let (kampagne, volk, status, tag) = (spalte(&["kampagne"]), spalte(&["volk"]), spalte(&["status", "stand"]), spalte(&["todestag", "todesdatum"]));
    let mut aus: Vec<Listenzeile> = vec![];
    for z in zeilen {
        let z = zellen(z, trenner);
        let hol = |i: Option<usize>| i.and_then(|i| z.get(i)).cloned().unwrap_or_default();
        let angabe = hol(status);
        let klein = angabe.to_lowercase();
        // Nur das Eindeutige. Alles andere bleibt offen und wird gefragt.
        let stand = match klein.as_str() {
            "tot" | "gestorben" | "gefallen" => welt::GEFALLEN,
            "lebt" | "lebend" => welt::LEBT,
            _ => welt::OFFEN,
        };
        let neu = Listenzeile { kampagnen: Some(hol(kampagne)).filter(|k| !k.is_empty()).into_iter().collect(), name: hol(Some(name)), volk: hol(volk), spieler: hol(Some(spieler)), todestag: hol(tag), stand: stand.into(), angabe, vorschlaege: vec![] };
        if neu.name.is_empty() {
            continue;
        }
        // Derselbe Name beim selben Spieler und vom selben Volk ist ein
        // Charakter, der in mehreren Kampagnen spielte.
        let gleich = |a: &Listenzeile| [(&a.name, &neu.name), (&a.spieler, &neu.spieler), (&a.volk, &neu.volk)].iter().all(|(x, y)| x.to_lowercase() == y.to_lowercase());
        match aus.iter_mut().find(|a| gleich(a)) {
            Some(da) => {
                da.kampagnen.extend(neu.kampagnen.into_iter().filter(|k| !k.is_empty()));
                da.kampagnen.dedup();
                // Fiel er in einer davon, ist er gefallen.
                if da.stand != welt::GEFALLEN && neu.stand != da.stand {
                    (da.stand, da.angabe) = if neu.stand == welt::GEFALLEN || da.stand == welt::OFFEN { (neu.stand, neu.angabe) } else { (da.stand.clone(), da.angabe.clone()) };
                }
                if da.todestag.is_empty() {
                    da.todestag = neu.todestag;
                }
            }
            None => aus.push(neu),
        }
    }
    Ok(aus)
}

/// Sucht zu jedem Namen Artikel, die genau so heißen, auch unter einem weiteren Namen.
fn schlage_artikel_vor(zustand: &Zustand, zeilen: &mut [Listenzeile]) -> Result<(), Fehler> {
    let form = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let mut nach: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for b in als_spielleitung(zustand)?.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
        let id = b.angaben.id.to_string();
        for (kennung, titel, namen) in crate::bogenreisen::alle_titel(zustand, &b)? {
            for n in std::iter::once(&titel).chain(&namen) {
                let l = nach.entry(form(n)).or_default();
                let ziel = format!("{id}/{kennung}");
                if !l.iter().any(|(a, _)| *a == ziel) {
                    l.push((ziel, titel.clone()));
                }
            }
        }
    }
    for z in zeilen {
        // „Anna/Berta“ nennt zwei Namen für dieselbe Person.
        let mut da = BTreeSet::new();
        z.vorschlaege = std::iter::once(z.name.as_str()).chain(z.name.split('/')).filter_map(|n| nach.get(&form(n))).flatten().filter(|(a, _)| da.insert(a.clone())).cloned().collect();
    }
    Ok(())
}

// ---------- Seite „Spieler“ ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Aktion {
    am: i64,
    /// `bogen`, `aufstieg`, `buch`, `blog`, `platz`, `blume`, `profil` oder `angelegt`.
    pub(crate) art: &'static str,
    bogen: String,
    name: String,
    /// So viele Stellen am selben Tag.
    anzahl: usize,
}

/// Was die Spielleitung über einen Spieler sieht. Gelesene Artikel stehen
/// nur als Zahl darin, nie welcher.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Spieleruebersicht {
    aktionen: Vec<Aktion>,
    jahre: Vec<Jahreswerte>,
    /// Warum die Zahlen fehlen.
    problem: Option<String>,
}

const AKTIONEN: usize = 400;

pub(crate) fn aktionen(ordner: &Bogenordner, konto: &str) -> Vec<Aktion> {
    let mut aus: BTreeMap<(i64, String, &'static str), Aktion> = BTreeMap::new();
    for b in lesbare(ordner).into_iter().filter(|b| b.besitzer == konto) {
        for a in ordner.verlauf(&b.id).into_iter().filter(|a| a.wer == konto) {
            let art = match a.ort.split('/').next().unwrap_or_default() {
                _ if b.art == welt::PROFIL => "profil",
                "" => "angelegt",
                "aufstiege" => "aufstieg",
                "blog" => "blog",
                "bucheintraege" | "blattnotizen" => "buch",
                "abgaben" | "antraege" => "unterschrift",
                "kampagnen" => "platz",
                "blume" => "blume",
                _ => "bogen",
            };
            // Je Tag, Bogen und Art eine Zeile mit dem letzten Zeitpunkt.
            let e = aus.entry((a.am.div_euclid(86_400_000), b.id.to_string(), art)).or_insert_with(|| Aktion { am: a.am, art, bogen: b.id.to_string(), name: b.name.clone(), anzahl: 0 });
            (e.am, e.anzahl) = (e.am.max(a.am), e.anzahl + 1);
        }
    }
    let mut aus: Vec<Aktion> = aus.into_values().collect();
    aus.sort_by_key(|a| std::cmp::Reverse(a.am));
    aus.truncate(AKTIONEN);
    aus
}

fn uebersicht(zustand: &Zustand, konto: &str) -> Result<Spieleruebersicht, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let mut aus = Spieleruebersicht { aktionen: aktionen(&Bogenordner::neu(&daten)?, konto), ..Default::default() };
    match crate::sammlerbefehle::jahre_von(&daten, konto) {
        Ok(jahre) => aus.jahre = jahre.into_iter().map(|j| Jahreswerte { meistgelesen: vec![], ..j }).collect(),
        Err(f) => aus.problem = Some(f.to_string()),
    }
    Ok(aus)
}

// ---------- Befehle ----------

async fn nebenher<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&AppHandle, &Zustand) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    tauri::async_runtime::spawn_blocking(move || tu(&app, &app.state::<Zustand>())).await.map_err(|_| kaputt("Das ist abgestürzt. Die Stelle steht im Fehlerbericht."))?
}

async fn aendernd<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&AppHandle, &Zustand) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    nebenher(app, |app, z| tu(app, z).inspect(|_| melde_neu(app))).await
}

#[tauri::command]
pub(crate) async fn welt_stand(app: AppHandle, als: Option<String>) -> Result<Weltsicht, Fehler> {
    nebenher(app, move |_, z| stand(z, als.as_deref())).await
}

#[tauri::command]
pub(crate) async fn welt_bild(app: AppHandle, wer: String, name: String) -> Result<Option<String>, Fehler> {
    nebenher(app, move |_, z| bild(z, &wer, &name)).await
}

#[tauri::command]
pub(crate) async fn welt_fest(app: AppHandle, bogen: String, fassung: String, datei: String) -> Result<Festteil, Fehler> {
    nebenher(app, move |_, z| fest(z, &bogen, &fassung, &datei)).await
}

#[tauri::command]
pub(crate) async fn welt_blume(app: AppHandle, bogen: String, an: bool) -> Result<(), Fehler> {
    aendernd(app, move |_, z| setze_blume(z, &bogen, an)).await
}

#[tauri::command]
pub(crate) async fn welt_profil(app: AppHandle, angaben: Vec<Profilangabe>) -> Result<(), Fehler> {
    aendernd(app, move |_, z| setze_profil(z, angaben)).await
}

#[tauri::command]
pub(crate) async fn charakter_stand(app: AppHandle, id: String, stand: String, wie: Abschied) -> Result<(), Fehler> {
    aendernd(app, move |_, z| setze_stand(z, &id, &stand, &wie)).await
}

#[tauri::command]
pub(crate) async fn charakter_festhalten(app: AppHandle, id: String, name: String) -> Result<Vec<Festkopf>, Fehler> {
    nebenher(app, move |_, z| halte_fest(z, &id, &name)).await
}

#[tauri::command]
pub(crate) async fn charakter_feste(app: AppHandle, id: String) -> Result<Vec<Festkopf>, Fehler> {
    nebenher(app, move |_, z| Ok(Weltordner::neu(&als_spielleitung(z)?)?.feste(&kennung(&id)?))).await
}

#[tauri::command]
pub(crate) async fn welt_akten(app: AppHandle) -> Result<Spielerwelt, Fehler> {
    nebenher(app, |_, z| Weltordner::neu(&als_spielleitung(z)?)?.lies()).await
}

#[tauri::command]
pub(crate) async fn welt_akten_speichern(app: AppHandle, gelesen: Spielerwelt, neu: Spielerwelt) -> Result<Spielerwelt, Fehler> {
    aendernd(app, move |_, z| speichere(z, &gelesen, &neu)).await
}

/// Ein Bild für eine Akte ohne Bogen oder, mit `art`, der Stein oder die Szene
/// eines besonderen Grabs. Liefert seinen Namen.
#[tauri::command]
pub(crate) async fn welt_bild_waehlen(app: AppHandle, art: Option<String>) -> Result<Option<String>, Fehler> {
    nebenher(app, move |app, z| {
        als_spielleitung(z)?;
        let wahl = app.dialog().file().set_title("Bild auswählen").add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).blocking_pick_file();
        let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > 40 * 1024 * 1024) {
            return Err(kaputt("Das Bild ist zu groß (mehr als 40 MB)."));
        }
        let roh = ablage::lies_bytes(&pfad)?;
        let gross = match art.as_deref() {
            Some("stein") => crate::grabbild::stein(&roh)?,
            Some("szene") => crate::grabbild::szene(&roh)?,
            _ => crate::feedbackbefehle::verkleinere(&roh)?.0,
        };
        // Erst jetzt geholt: Beim Aussuchen kann gesperrt oder umgeschaltet worden sein.
        let _schreiben = sperre(&z.schreibsperre);
        Weltordner::neu(&als_spielleitung(z)?)?.lege_bild(&gross).map(Some)
    })
    .await
}

/// Eigene Banner und Hintergründe für die Freigabeseite, gern mehrere auf
/// einmal. Liefert zu jedem den Namen der Datei beim Aussuchen und den hier.
#[tauri::command]
pub(crate) async fn welt_bilder_waehlen(app: AppHandle) -> Result<Vec<(String, String)>, Fehler> {
    nebenher(app, |app, z| {
        als_spielleitung(z)?;
        let wahl = app.dialog().file().set_title("Bilder auswählen").add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).blocking_pick_files();
        let mut bilder = vec![];
        for pfad in wahl.into_iter().flatten().filter_map(|w| w.into_path().ok()) {
            if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > 40 * 1024 * 1024) {
                return Err(kaputt("Eines der Bilder ist zu groß (mehr als 40 MB)."));
            }
            let name = pfad.file_stem().map(|n| n.to_string_lossy().replace(['-', '_'], " ")).unwrap_or_default();
            bilder.push((name, crate::feedbackbefehle::verkleinere_auf(&ablage::lies_bytes(&pfad)?, kaiserreich_kern::kampagne::STUECK)?));
        }
        // Erst jetzt geholt: Beim Aussuchen kann gesperrt oder umgeschaltet worden sein.
        let _schreiben = sperre(&z.schreibsperre);
        let ordner = Weltordner::neu(&als_spielleitung(z)?)?;
        bilder.into_iter().map(|(name, b)| Ok((name, ordner.lege_bild(&b)?))).collect()
    })
    .await
}

/// Liest eine Liste früherer Charaktere. Gespeichert wird dabei nichts.
#[tauri::command]
pub(crate) async fn welt_liste_einlesen(app: AppHandle) -> Result<Option<Vec<Listenzeile>>, Fehler> {
    nebenher(app, |app, z| {
        als_spielleitung(z)?;
        let wahl = app.dialog().file().set_title("Liste der Charaktere auswählen").add_filter("Tabelle als CSV", &["csv", "txt"]).blocking_pick_file();
        let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > 5 * 1024 * 1024) {
            return Err(kaputt("Die Datei ist zu groß (mehr als 5 MB)."));
        }
        let mut zeilen = lies_liste(&ablage::lies_text(&pfad)?)?;
        schlage_artikel_vor(z, &mut zeilen)?;
        Ok(Some(zeilen))
    })
    .await
}

#[tauri::command]
pub(crate) async fn spieler_uebersicht(app: AppHandle, konto: String) -> Result<Spieleruebersicht, Fehler> {
    nebenher(app, move |_, z| uebersicht(z, &konto)).await
}

/// Wie viel Platz die früheren Fassungen der Artikel belegen.
#[tauri::command]
pub(crate) async fn fassungen_umfang(app: AppHandle) -> Result<kaiserreich_kern::fassungen::Umfang, Fehler> {
    nebenher(app, |_, z| Ok(als_spielleitung(z)?.umfang_der_fassungen())).await
}

#[cfg(test)]
#[path = "welt_tests.rs"]
mod tests;
