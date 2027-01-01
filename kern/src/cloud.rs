//! Die persönliche Cloud (Schritt 12e).
//!
//! Jedes Konto, auch die Spielleitung, legt beim Dienst ab, was ihm gehört:
//! die Lese-Ecke jedes Arbeitsbereichs (Favoriten, Ordner, Spitznamen,
//! Notizen) und die persönlichen Einstellungen (Aussehen, Tastenkürzel,
//! Hauptmenü, Startseite, Hinweisdauer). Fensterplätze, Datenort und alles,
//! was nur zu diesem Gerät gehört, bleiben hier.
//!
//! - **Verschlüsselung** ist wählbar und ab Werk aus. Ist sie an, verschließt
//!   die App alles mit dem Kontoschlüssel (bei der Spielleitung mit ihrem
//!   eigenen Schlüssel). Der Dienst sieht dann nur Zeichensalat; die App der
//!   Spielleitung könnte es öffnen, weil sie die Kontoschlüssel vergibt.
//! - **Notizen „Nur für mich“** eines Spielers gehen nur mit eingeschalteter
//!   Verschlüsselung in die Cloud, und dann mit einem eigenen Schlüssel, den
//!   nur sein Passwort öffnet (E-122). Den hat auch die Spielleitung nicht.
//!   Nach einem Zwangs-Reset sind sie in der Cloud nicht mehr zu öffnen; auf
//!   dem PC bleiben sie.
//! - **Notizen für die Spielleitung** liegen zusätzlich in einer eigenen
//!   Freigabe, immer mit dem Kontoschlüssel verschlossen. Nur die App der
//!   Spielleitung öffnet sie.
//! - **Zusammenführen:** Haben zwei Geräte geändert, gilt jede Notiz, jeder
//!   Favorit und jeder Ordner einzeln. Bei derselben Notiz gewinnt die
//!   neuere. Was ein Gerät gelöscht hat, kommt nicht zurück, außer das
//!   andere hat es inzwischen geändert; dann bleibt es, damit nichts
//!   verloren geht. Dafür merkt sich jedes Gerät den letzten gemeinsamen
//!   Stand (`cloud/basis.json`).
//! - **„Nur für mich“ löschen** darf ein Abgleich nur, wenn der Teil in der
//!   Cloud nachweislich aus dem hervorging, was dieses Gerät zuletzt
//!   mittrug ([`Basis::ist_vorgaenger_von`]). Sonst vereint er nur.
//!
//! ```text
//! <Datenordner>/cloud/basis.json            letzter gemeinsamer Stand
//! <Datenordner>/cloud/privat.json           Schlüssel für „Nur für mich“
//! <Datenordner>/cloud/spielerkonten.json    bei der Spielleitung: Feed und Notizen der Spieler
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::einstellungen::{Aussehen, Einstellungen, Startseite, Tastenkuerzel};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::FORMATVERSION;
use crate::hauptmenue::Hauptmenue;
use crate::kennung::Kennung;
use crate::krypto::{self, Kosten, Schluessel};
use crate::leseecke::{self, LeseEcke, Leseordner, Notiz, Weitere};
use crate::schutz::{aus_hex, hex};
use crate::wiki::suche::grundform;

pub const ORDNER: &str = "cloud";
const BASIS: &str = "basis.json";
const PRIVAT: &str = "privat.json";
const SPIELERKONTEN: &str = "spielerkonten.json";

/// Die Einstellungen, die mit dem Konto reisen.
pub const PERSOENLICHE: [&str; 8] = ["aussehen", "tastenkuerzel", "hauptmenue", "startseite", "hinweisdauer", "statistikkacheln", "bogenplaetze", "bogensterne"];

/// Wessen Cloud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wer {
    Spielleitung,
    Spieler(Kennung),
}

impl Wer {
    /// Der Name der Lese-Ecke (siehe `leseecke.rs`).
    pub fn nutzer(&self) -> String {
        match self {
            Wer::Spielleitung => leseecke::ADMIN.to_string(),
            Wer::Spieler(k) => format!("spieler-{}", k.als_str()),
        }
    }

    pub(crate) fn zweck(&self, art: &str) -> Vec<u8> {
        let wer = match self {
            Wer::Spielleitung => "spielleitung",
            Wer::Spieler(k) => k.als_str(),
        };
        format!("kaiserreich-cloud-{art}\0{wer}").into_bytes()
    }

    pub fn ist_spieler(&self) -> bool {
        matches!(self, Wer::Spieler(_))
    }
}

/// Was einem Konto gehört, im Klartext.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cloudstand {
    /// Die Lese-Ecke je Arbeitsbereich (Kennung des Bereichs).
    #[serde(default)]
    pub ecken: BTreeMap<String, LeseEcke>,
    /// Die persönlichen Einstellungen, siehe [`PERSOENLICHE`].
    #[serde(default)]
    pub einstellungen: BTreeMap<String, Value>,
}

/// Ob eine Notiz nur dem Spieler gehört („Nur für mich“).
fn ist_privat(n: &Notiz) -> bool {
    !n.fuer_admin
}

impl Cloudstand {
    /// Bringt die Notizen in eine feste Reihenfolge (alt vor neu). Die
    /// Oberfläche sortiert ohnehin selbst; so gleicht ein Stand dem anderen,
    /// wenn nur die Reihenfolge abwich.
    pub fn geordnet(mut self) -> Cloudstand {
        for e in self.ecken.values_mut() {
            e.notizen.sort_by(|a, b| a.geaendert.cmp(&b.geaendert).then_with(|| a.id.cmp(&b.id)));
        }
        self
    }

    /// Der Stand ohne die Notizen „Nur für mich“.
    pub fn ohne_private(&self) -> Cloudstand {
        let mut s = self.clone();
        for e in s.ecken.values_mut() {
            e.notizen.retain(|n| !ist_privat(n));
        }
        s
    }

    /// Nur die Notizen „Nur für mich“, je Arbeitsbereich.
    pub fn private(&self) -> BTreeMap<String, Vec<Notiz>> {
        self.ecken
            .iter()
            .map(|(b, e)| (b.clone(), e.notizen.iter().filter(|n| ist_privat(n)).cloned().collect::<Vec<_>>()))
            .filter(|(_, n)| !n.is_empty())
            .collect()
    }

    /// Ersetzt die Notizen „Nur für mich“ durch diese.
    pub fn mit_privaten(mut self, private: &BTreeMap<String, Vec<Notiz>>) -> Cloudstand {
        for e in self.ecken.values_mut() {
            e.notizen.retain(|n| !ist_privat(n));
        }
        for (b, notizen) in private {
            self.ecken.entry(b.clone()).or_default().notizen.extend(notizen.iter().cloned());
        }
        self.geordnet()
    }

    /// Die Notizen, die ein Spieler der Spielleitung freigibt.
    pub fn freigegebene(&self) -> Vec<Spielernotiz> {
        let mut aus: Vec<Spielernotiz> = self
            .ecken
            .iter()
            .flat_map(|(b, e)| e.notizen.iter().filter(|n| n.fuer_admin).map(|n| Spielernotiz { bereich: b.clone(), notiz: n.clone() }))
            .collect();
        aus.sort_by(|a, b| a.notiz.id.cmp(&b.notiz.id));
        aus
    }
}

/// Eine Notiz, die ein Spieler der Spielleitung freigibt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spielernotiz {
    pub bereich: String,
    pub notiz: Notiz,
}

// ---------- Zusammenführen ----------

/// Drei-Wege-Vergleich eines Werts: unverändert übernimmt die andere Seite.
/// Haben beide geändert, entscheidet `beide`. Hat eine Seite gelöscht und
/// die andere geändert, bleibt die Änderung.
fn drei<T: PartialEq + Clone>(b: Option<&T>, l: Option<&T>, f: Option<&T>, beide: impl Fn(&T, &T) -> T) -> Option<T> {
    if l == f || f == b {
        return l.cloned();
    }
    if l == b {
        return f.cloned();
    }
    match (l, f) {
        (Some(l), Some(f)) => Some(beide(l, f)),
        (Some(x), None) | (None, Some(x)) => Some(x.clone()),
        (None, None) => None,
    }
}

/// Eine einzelne Angabe, die beide Seiten geändert haben könnten: Es gilt die
/// geänderte, bei zweien die von hier.
fn angabe<T: PartialEq + Clone>(b: Option<&T>, l: &T, f: &T) -> T {
    if b == Some(l) { f.clone() } else { l.clone() }
}

/// Unbekannte Angaben einer neueren Version, jede für sich.
fn weitere(b: Option<&Weitere>, l: &Weitere, f: &Weitere) -> Weitere {
    let leer = Weitere::default();
    let b = b.unwrap_or(&leer);
    let schluessel: std::collections::BTreeSet<&String> = l.0.keys().chain(f.0.keys()).collect();
    Weitere(schluessel.into_iter().filter_map(|k| Some((k.clone(), drei(b.0.get(k), l.0.get(k), f.0.get(k), |l, _| l.clone())?))).collect())
}

/// Eine Liste: Was eine Seite hinzugefügt hat, kommt dazu; was eine Seite
/// entfernt hat, fällt weg. Die Reihenfolge dieses Geräts gilt, außer nur
/// das andere hat umgeordnet (0.5.1).
fn liste(b: &[String], l: &[String], f: &[String]) -> Vec<String> {
    let weg = |x: &String| b.contains(x) && (!l.contains(x) || !f.contains(x));
    let mut aus: Vec<String> = Vec::new();
    let (zuerst, danach) = if umgeordnet(b, f) && !umgeordnet(b, l) { (f, l) } else { (l, f) };
    for x in zuerst.iter().chain(danach) {
        if !aus.contains(x) && !weg(x) {
            aus.push(x.clone());
        }
    }
    aus
}

/// Ob die Einträge, die es schon vorher gab, jetzt anders gereiht sind.
fn umgeordnet(b: &[String], jetzt: &[String]) -> bool {
    let alt = b.iter().filter(|x| jetzt.contains(x));
    let neu = jetzt.iter().filter(|x| b.contains(x));
    !alt.eq(neu)
}

fn nach_schluessel<T>(liste: &[T], schluessel: impl Fn(&T) -> String) -> BTreeMap<String, &T> {
    liste.iter().map(|x| (schluessel(x), x)).collect()
}

pub(crate) fn ecke(b: &LeseEcke, l: &LeseEcke, f: &LeseEcke) -> LeseEcke {
    let favoriten = liste(&b.favoriten, &l.favoriten, &f.favoriten);
    let mut spitznamen = BTreeMap::new();
    for k in l.spitznamen.keys().chain(f.spitznamen.keys()).chain(b.spitznamen.keys()) {
        if spitznamen.contains_key(k) {
            continue;
        }
        let wert = drei(b.spitznamen.get(k), l.spitznamen.get(k), f.spitznamen.get(k), |l, f| liste(&[], l, f));
        if let Some(namen) = wert.filter(|n| !n.is_empty()) {
            spitznamen.insert(k.clone(), namen);
        }
    }
    let name = |o: &Leseordner| grundform(&o.name);
    let (ob, ol, of) = (nach_schluessel(&b.ordner, name), nach_schluessel(&l.ordner, name), nach_schluessel(&f.ordner, name));
    let mut ordner: Vec<Leseordner> = Vec::new();
    let folge = |e: &LeseEcke| e.ordner.iter().map(name).collect::<Vec<_>>();
    // Was hier gelöscht und dort geändert ist, bleibt, also zählt die ganze Reihe.
    let mut reihe = liste(&folge(b), &folge(l), &folge(f));
    for k in folge(l).into_iter().chain(folge(f)) {
        if !reihe.contains(&k) {
            reihe.push(k);
        }
    }
    for k in reihe {
        let basis = ob.get(&k).copied();
        let wert = drei(basis, ol.get(&k).copied(), of.get(&k).copied(), |l, f| Leseordner {
            name: l.name.clone(),
            voruebergehend: l.voruebergehend,
            darin: angabe(basis.map(|b| &b.darin), &l.darin, &f.darin),
            farbe: angabe(basis.map(|b| &b.farbe), &l.farbe, &f.farbe),
            symbol: angabe(basis.map(|b| &b.symbol), &l.symbol, &f.symbol),
            beschreibung: angabe(basis.map(|b| &b.beschreibung), &l.beschreibung, &f.beschreibung),
            titelbild: angabe(basis.map(|b| &b.titelbild), &l.titelbild, &f.titelbild),
            sortierung: angabe(basis.map(|b| &b.sortierung), &l.sortierung, &f.sortierung),
            ansicht: angabe(basis.map(|b| &b.ansicht), &l.ansicht, &f.ansicht),
            teilen: angabe(basis.map(|b| &b.teilen), &l.teilen, &f.teilen),
            weitere: weitere(basis.map(|b| &b.weitere), &l.weitere, &f.weitere),
            artikel: liste(basis.map_or(&[][..], |b| &b.artikel), &l.artikel, &f.artikel),
        });
        if let Some(o) = wert {
            ordner.push(o);
        }
    }
    // Haben zwei Geräte Ordner gegenläufig ineinandergelegt, entstünde ein Kreis.
    leseecke::ordne_ebenen(&mut ordner);
    let id = |n: &Notiz| n.id.clone();
    let (nb, nl, nf) = (nach_schluessel(&b.notizen, id), nach_schluessel(&l.notizen, id), nach_schluessel(&f.notizen, id));
    let mut notizen: Vec<Notiz> = Vec::new();
    for n in l.notizen.iter().chain(&f.notizen) {
        if notizen.iter().any(|x| x.id == n.id) {
            continue;
        }
        let neuere = |l: &Notiz, f: &Notiz| if f.geaendert > l.geaendert { f.clone() } else { l.clone() };
        if let Some(n) = drei(nb.get(&n.id).copied(), nl.get(&n.id).copied(), nf.get(&n.id).copied(), neuere) {
            notizen.push(n);
        }
    }
    let kommentare = crate::kommentare::vereine(&l.kommentare, &f.kommentare);
    LeseEcke { formatversion: FORMATVERSION, favoriten, spitznamen, ordner, notizen, kommentare,
        // Eine Anordnung gilt als Ganzes: Halb hier, halb dort ergäbe keine Seite.
        bausteine: angabe(Some(&b.bausteine), &l.bausteine, &f.bausteine),
        startbausteine: angabe(Some(&b.startbausteine), &l.startbausteine, &f.startbausteine),
        lesen: weitere(Some(&b.lesen), &l.lesen, &f.lesen),
        weitere: weitere(Some(&b.weitere), &l.weitere, &f.weitere),
    }
}

/// Vereint zwei Lese-Ecken ohne gemeinsamen Stand: Nichts fällt weg, bei
/// derselben Notiz gilt die neuere.
pub(crate) fn vereine_ecken(hier: &LeseEcke, andere: &LeseEcke) -> LeseEcke {
    ecke(&LeseEcke::default(), hier, andere)
}

/// Führt die Stände zweier Geräte zusammen. `basis` ist der letzte Stand,
/// den beide kannten.
pub fn fuehre_zusammen(basis: &Cloudstand, lokal: &Cloudstand, fern: &Cloudstand) -> Cloudstand {
    let leer = LeseEcke::default();
    let mut ecken = BTreeMap::new();
    for k in lokal.ecken.keys().chain(fern.ecken.keys()) {
        if ecken.contains_key(k) {
            continue;
        }
        let e = ecke(basis.ecken.get(k).unwrap_or(&leer), lokal.ecken.get(k).unwrap_or(&leer), fern.ecken.get(k).unwrap_or(&leer));
        if e != leer {
            ecken.insert(k.clone(), e);
        }
    }
    let mut einstellungen = BTreeMap::new();
    for k in PERSOENLICHE {
        // Haben beide geändert, gilt dieses Gerät. Nur Sterne gelten einzeln (0.6.26).
        // Ein Gerät vor 0.6.26 schickt sie nicht mit: Dann ist nichts weggenommen.
        let alt = basis.einstellungen.get(k).filter(|_| k == "bogensterne");
        let sterne = |w: Option<&Value>| w.and_then(|w| serde_json::from_value::<Vec<String>>(w.clone()).ok()).unwrap_or_default();
        let beide = |l: &Value, f: &Value| if k == "bogensterne" { eigener_wert(&liste(&sterne(basis.einstellungen.get(k)), &sterne(Some(l)), &sterne(Some(f)))) } else { l.clone() };
        if let Some(w) = drei(basis.einstellungen.get(k), lokal.einstellungen.get(k), fern.einstellungen.get(k).or(alt), beide) {
            einstellungen.insert(k.to_string(), w);
        }
    }
    Cloudstand { ecken, einstellungen }.geordnet()
}

// ---------- Verpacken ----------

/// Der Schlüssel für die Notizen „Nur für mich“, verschlossen mit dem
/// Passwort des Spielers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Privatfach {
    pub salz: String,
    pub kosten: Kosten,
    pub siegel: String,
}

const ZWECK_FACH: &[u8] = b"kaiserreich-cloud-privatfach";

impl Privatfach {
    /// Verschließt `schluessel` mit dem Passwort.
    pub fn neu(schluessel: &Schluessel, passwort: &str, kosten: Kosten) -> Ergebnis<Privatfach> {
        let salz: [u8; 16] = krypto::zufall();
        let k = krypto::leite_ab(passwort.as_bytes(), &salz, kosten)?;
        Ok(Privatfach { salz: hex(&salz), kosten, siegel: hex(&krypto::versiegle(&k, schluessel.bytes(), ZWECK_FACH)) })
    }

    /// Öffnet das Fach; mit einem falschen Passwort kommt nichts.
    pub fn oeffne(&self, passwort: &str) -> Option<Schluessel> {
        let k = krypto::leite_ab(passwort.as_bytes(), &aus_hex(&self.salz)?, self.kosten).ok()?;
        let mut bytes = krypto::entsiegle(&k, &aus_hex(&self.siegel)?, ZWECK_FACH)?;
        let s = Schluessel::aus(&bytes);
        zeroize::Zeroize::zeroize(&mut bytes);
        s
    }
}

/// Die Notizen „Nur für mich“ in der Cloud.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Privatteil {
    pub fach: Privatfach,
    /// Hex, verschlossen mit dem Schlüssel aus dem Fach.
    pub notizen: String,
    /// Kennungen aller Fassungen, die in dieser stecken, die eigene zuletzt.
    /// Wer eine Fassung ersetzt, ohne sie zu lesen, führt sie hier nicht. Bis
    /// 0.4.8 fehlt die Folge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folge: Vec<String>,
}

/// So viele Fassungen führt eine Folge. War ein Gerät länger weg, vereint
/// sein nächster Abgleich nur.
const FOLGE_HOECHSTENS: usize = 500;

/// Die Folge einer neuen Fassung, in der diese beiden stecken.
pub fn neue_folge(hier: &[String], dort: &[String]) -> Vec<String> {
    let mut aus = hier.to_vec();
    aus.extend(dort.iter().filter(|x| !hier.contains(x)).cloned());
    aus.push(hex(&krypto::zufall::<6>()));
    aus.drain(..aus.len().saturating_sub(FOLGE_HOECHSTENS));
    aus
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Inhalt {
    #[serde(default)]
    formatversion: u32,
    #[serde(flatten)]
    stand: Cloudstand,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    privat: Option<Privatteil>,
}

/// Womit die App eine Cloud verschließt und öffnet.
#[derive(Clone)]
pub struct Cloudschluessel {
    pub wer: Wer,
    /// Der Kontoschlüssel eines Spielers oder der Schlüssel der
    /// Spielleitung. Ohne ihn geht keine Verschlüsselung.
    pub haupt: Option<Schluessel>,
    /// Nur Spieler: der Schlüssel für „Nur für mich“ und sein Fach.
    pub privat: Option<(Schluessel, Privatfach)>,
}

impl Cloudschluessel {
    /// Ob „Nur für mich“ mit in die Cloud geht.
    pub fn mit_privaten(&self, verschluesselt: bool) -> bool {
        !self.wer.ist_spieler() || (verschluesselt && self.haupt.is_some() && self.privat.is_some())
    }

    /// Der ganze Stand aus der Cloud. Ließen sich „Nur für mich“ nicht
    /// öffnen oder waren sie nicht dabei, gelten die aus `basis`: So löscht
    /// ein Gerät ohne den Schlüssel dafür keine davon.
    pub fn fern_stand(&self, e: &Entpackt, basis: &Cloudstand) -> Cloudstand {
        if !self.wer.ist_spieler() {
            return e.stand.clone();
        }
        match &e.private {
            Some(p) => e.stand.clone().mit_privaten(p),
            None => e.stand.clone().mit_privaten(&basis.private()),
        }
    }

    /// Was davon wirklich in der Cloud steht, zum Vergleich mit [`Self::sichtbar`].
    pub fn wie_hochgeladen(&self, e: &Entpackt) -> Cloudstand {
        match (&e.private, self.wer.ist_spieler()) {
            (Some(p), true) => e.stand.clone().mit_privaten(p),
            _ => e.stand.clone(),
        }
    }

    /// Was von diesem Stand in die Cloud geht.
    pub fn sichtbar(&self, stand: &Cloudstand, verschluesselt: bool) -> Cloudstand {
        if self.mit_privaten(verschluesselt) || !self.wer.ist_spieler() { stand.clone() } else { stand.ohne_private() }
    }

    /// Verpackt einen Stand für die Cloud: `(verschlüsselt, Daten)`.
    pub fn packe(&self, stand: &Cloudstand, verschluesseln: bool) -> Ergebnis<(bool, String)> {
        self.packe_mit(stand, verschluesseln, None, Vec::new()).map(|(v, daten, _)| (v, daten))
    }

    /// Ob der Teil „Nur für mich“ aus der Cloud ungeöffnet wieder mitgeht:
    /// Diesem Gerät fehlt der Schlüssel dafür.
    pub fn reicht_weiter(&self, verschluesseln: bool) -> bool {
        self.wer.ist_spieler() && verschluesseln && self.haupt.is_some() && self.privat.is_none()
    }

    /// Öffnet den Teil „Nur für mich“ mit dem Schlüssel dieses Geräts.
    fn oeffne_privatteil(&self, teil: &Privatteil) -> Option<BTreeMap<String, Vec<Notiz>>> {
        let (p, _) = self.privat.as_ref()?;
        serde_json::from_slice(&krypto::entsiegle(p, &aus_hex(&teil.notizen)?, &self.wer.zweck("privat"))?).ok()
    }

    /// Wie [`Self::packe`]. Fehlt hier der Schlüssel für „Nur für mich“ oder
    /// hat sich darin nichts geändert, geht der Teil aus der Cloud (`bisher`)
    /// unverändert wieder mit; ein neuer bekommt `folge`. Dazu die Folge, die
    /// jetzt in der Cloud steht.
    pub fn packe_mit(&self, stand: &Cloudstand, verschluesseln: bool, bisher: Option<&Privatteil>, folge: Vec<String>) -> Ergebnis<(bool, String, Vec<String>)> {
        let haupt = match (verschluesseln, &self.haupt) {
            (true, Some(h)) => Some(h),
            (true, None) => return Err(Fehler::Gesperrt),
            (false, _) => None,
        };
        let mut inhalt = Inhalt { formatversion: FORMATVERSION, stand: stand.clone(), privat: None };
        if self.wer.ist_spieler() {
            inhalt.stand = stand.ohne_private();
            if self.reicht_weiter(verschluesseln) {
                inhalt.privat = bisher.cloned();
            }
            if let (Some(_), Some((p, fach))) = (haupt, &self.privat) {
                let private = stand.private();
                let gleich = |t: &&Privatteil| t.fach == *fach && !t.folge.is_empty() && self.oeffne_privatteil(t).as_ref() == Some(&private);
                inhalt.privat = Some(bisher.filter(gleich).cloned().unwrap_or_else(|| {
                    let klar = serde_json::to_vec(&private).unwrap_or_default();
                    Privatteil { fach: fach.clone(), notizen: hex(&krypto::versiegle(p, &klar, &self.wer.zweck("privat"))), folge }
                }));
            }
        }
        let folge = inhalt.privat.as_ref().map(|t| t.folge.clone()).unwrap_or_default();
        let json = serde_json::to_string(&inhalt).map_err(|e| Fehler::Dienst { grund: e.to_string() })?;
        Ok(match haupt {
            Some(h) => (true, hex(&krypto::versiegle(h, json.as_bytes(), &self.wer.zweck("daten"))), folge),
            None => (false, json, folge),
        })
    }

    /// Öffnet, was in der Cloud liegt. `None`, wenn es sich nicht öffnen
    /// lässt (etwa nach einem Zwangs-Reset mit neuem Kontoschlüssel).
    pub fn entpacke(&self, verschluesselt: bool, daten: &str) -> Option<Entpackt> {
        let json = if verschluesselt {
            let h = self.haupt.as_ref()?;
            String::from_utf8(krypto::entsiegle(h, &aus_hex(daten)?, &self.wer.zweck("daten"))?).ok()?
        } else {
            daten.to_string()
        };
        let inhalt: Inhalt = serde_json::from_str(&json).ok()?;
        let private = inhalt.privat.as_ref().and_then(|t| self.oeffne_privatteil(t));
        Some(Entpackt { stand: inhalt.stand.geordnet(), private, fach: inhalt.privat.as_ref().map(|t| t.fach.clone()), privatteil: inhalt.privat })
    }
}

/// Was aus der Cloud kam.
#[derive(Debug, Clone)]
pub struct Entpackt {
    /// Ohne „Nur für mich“; die stehen in `private`.
    pub stand: Cloudstand,
    /// Die Notizen „Nur für mich“, wenn sie dabei waren und sich öffnen ließen.
    pub private: Option<BTreeMap<String, Vec<Notiz>>>,
    /// Das Fach mit dem Schlüssel dafür, wenn es eines gab.
    pub fach: Option<Privatfach>,
    /// Der verschlossene Teil „Nur für mich“, wie er kam.
    pub privatteil: Option<Privatteil>,
}

/// Verschließt die Notizen für die Spielleitung mit dem Kontoschlüssel.
pub fn versiegle_freigabe(kontoschluessel: &Schluessel, konto: &Kennung, notizen: &[Spielernotiz]) -> String {
    let klar = serde_json::to_vec(notizen).unwrap_or_default();
    hex(&krypto::versiegle(kontoschluessel, &klar, &Wer::Spieler(konto.clone()).zweck("freigabe")))
}

pub(crate) fn oeffne_freigabe_mit(kontoschluessel: &Schluessel, konto: &Kennung, daten: &str) -> Option<Vec<Spielernotiz>> {
    let klar = krypto::entsiegle(kontoschluessel, &aus_hex(daten)?, &Wer::Spieler(konto.clone()).zweck("freigabe"))?;
    serde_json::from_slice(&klar).ok()
}

// ---------- Auf diesem Gerät ----------

/// Der letzte gemeinsame Stand mit der Cloud.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Basis {
    /// Die Fassung beim Dienst, auf der dieser Stand beruht.
    #[serde(default)]
    pub version: u64,
    #[serde(default)]
    pub stand: Cloudstand,
    /// Was zuletzt an die Spielleitung freigegeben ging.
    #[serde(default)]
    pub freigabe: Vec<Spielernotiz>,
    /// Ob die Freigabe überhaupt schon einmal ging.
    #[serde(default)]
    pub freigabe_gesendet: bool,
    /// Wann zuletzt abgeglichen wurde (Sekunden seit 1970).
    #[serde(default)]
    pub zuletzt: Option<u64>,
    /// Ob beim letzten Abgleich verschlüsselt war. Weicht die Einstellung
    /// davon ab, hat sie jemand an diesem Gerät geändert.
    #[serde(default)]
    pub verschluesselt: bool,
    /// Wahr, nachdem jemand an diesem Gerät die Cloud wieder eingeschaltet
    /// hat: Dann gilt ein „aus“ beim Dienst als veraltet.
    #[serde(default)]
    pub eingeschaltet: bool,
    /// Die Folge der Fassung „Nur für mich“, die dieses Gerät zuletzt mittrug
    /// (siehe [`Privatteil::folge`]). Zu ihr gehören die privaten Notizen in
    /// `stand`, auch wenn sie gerade nicht mit in die Cloud gehen.
    #[serde(default)]
    pub folge: Vec<String>,
    /// Das Siegel des Fachs in der Cloud bei `version`, wenn dieses Gerät
    /// „Nur für mich“ dort mittrug.
    #[serde(default)]
    pub fach: Option<String>,
    /// In der Cloud liegt ein Fach, das hier erst das Passwort öffnet. Bis
    /// dahin bleiben „Nur für mich“ auf diesem Gerät.
    #[serde(default)]
    pub private_warten: bool,
}

impl Basis {
    /// Ob „Nur für mich“ in der Cloud (Fassung `version` beim Dienst) aus dem
    /// hervorgingen, was dieses Gerät zuletzt mittrug. Nur dann heißt „fehlt
    /// dort“ auch „gelöscht“.
    ///
    /// Eine App bis 0.4.8 schreibt keine Folge. Ihr Stand gilt nur, wenn er
    /// direkt auf den gemeinsamen folgt und dasselbe Fach hat: Dann konnte sie
    /// ihn lesen.
    pub fn ist_vorgaenger_von(&self, dort: &Entpackt, version: u64) -> bool {
        let (Some(_), Some(teil)) = (&dort.private, &dort.privatteil) else {
            return false;
        };
        if teil.folge.is_empty() {
            return version == self.version + 1 && self.fach.as_ref() == Some(&teil.fach.siegel);
        }
        self.folge.last().is_some_and(|x| teil.folge.contains(x))
    }
}

/// Der Schlüssel für „Nur für mich“ auf diesem Gerät.
#[derive(Serialize, Deserialize)]
struct Privatdatei {
    schluessel: String,
    #[serde(default)]
    fach: Option<Privatfach>,
    #[serde(default)]
    ueberholt: Vec<String>,
}

fn eigener_wert<T: Serialize>(w: &T) -> Value {
    serde_json::to_value(w).unwrap_or(Value::Null)
}

/// Die persönlichen Einstellungen als Werte. Was nur für dieses Gerät gilt,
/// steht nicht darin: ob es Texturen zeigt und welche Fassung der Videos (0.5.3).
pub fn persoenliche(e: &Einstellungen) -> BTreeMap<String, Value> {
    let mut e = e.clone();
    e.aussehen.gestaltung.texturen_aus = false;
    e.hauptmenue.fassung = Default::default();
    e.hauptmenue.lang = Vec::new();
    e.hauptmenue.interaktiv = String::new();
    BTreeMap::from([
        ("aussehen".to_string(), eigener_wert(&e.aussehen)),
        ("tastenkuerzel".to_string(), eigener_wert(&e.tastenkuerzel)),
        ("hauptmenue".to_string(), eigener_wert(&e.hauptmenue)),
        ("startseite".to_string(), eigener_wert(&e.allgemein.startseite)),
        ("hinweisdauer".to_string(), eigener_wert(&e.allgemein.hinweisdauer)),
        ("statistikkacheln".to_string(), eigener_wert(&e.allgemein.statistikkacheln)),
        ("bogenplaetze".to_string(), eigener_wert(&e.allgemein.bogenplaetze)),
        ("bogensterne".to_string(), eigener_wert(&e.allgemein.bogensterne)),
    ])
}

/// Übernimmt persönliche Einstellungen. Ein Hintergrundbild oder eine
/// Schrift, die auf diesem Gerät fehlt, bleibt wie hier.
fn uebernimm_einstellungen(daten: &Datenordner, e: &mut Einstellungen, neu: &BTreeMap<String, Value>) -> bool {
    let vorher = persoenliche(e);
    for (k, w) in neu {
        if vorher.get(k) == Some(w) {
            continue;
        }
        let w = w.clone();
        match k.as_str() {
            "aussehen" => {
                if let Ok(mut a) = serde_json::from_value::<Aussehen>(w) {
                    if a.hintergrund.as_deref().is_some_and(|n| daten.hintergrund_pfad(n).is_none()) {
                        a.hintergrund = e.aussehen.hintergrund.clone();
                    }
                    if a.eigene_schrift.as_deref().is_some_and(|n| daten.schrift_pfad(n).is_none()) {
                        a.eigene_schrift = e.aussehen.eigene_schrift.clone();
                    }
                    a.gestaltung.texturen_aus = e.aussehen.gestaltung.texturen_aus;
                    e.aussehen = a;
                }
            }
            "tastenkuerzel" => {
                if let Ok(t) = serde_json::from_value::<Tastenkuerzel>(w) {
                    e.tastenkuerzel = t;
                }
            }
            "hauptmenue" => {
                if let Ok(h) = serde_json::from_value::<Hauptmenue>(w) {
                    e.hauptmenue = Hauptmenue { fassung: e.hauptmenue.fassung, lang: std::mem::take(&mut e.hauptmenue.lang), interaktiv: std::mem::take(&mut e.hauptmenue.interaktiv), ..h };
                }
            }
            "startseite" => {
                if let Ok(s) = serde_json::from_value::<Startseite>(w) {
                    e.allgemein.startseite = s;
                }
            }
            "hinweisdauer" => {
                if let Ok(s) = serde_json::from_value::<u32>(w) {
                    e.allgemein.hinweisdauer = s;
                }
            }
            "statistikkacheln" => {
                if let Ok(s) = serde_json::from_value::<Option<Vec<String>>>(w) {
                    e.allgemein.statistikkacheln = s;
                }
            }
            "bogenplaetze" => {
                if let Ok(s) = serde_json::from_value::<Vec<crate::einstellungen::Bogenplatz>>(w) {
                    e.allgemein.bogenplaetze = s;
                }
            }
            "bogensterne" => {
                if let Ok(s) = serde_json::from_value::<Vec<String>>(w) {
                    e.allgemein.bogensterne = s;
                }
            }
            _ => {}
        }
    }
    persoenliche(e) != vorher
}

/// Was sich beim Übernehmen geändert hat, damit die Oberfläche nachlädt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Uebernommen {
    /// Arbeitsbereiche, deren Lese-Ecke sich geändert hat.
    pub ecken: Vec<String>,
    pub einstellungen: bool,
}

impl Datenordner {
    fn cloud_datei(&self, name: &str) -> std::path::PathBuf {
        self.wurzel.join(ORDNER).join(name)
    }

    fn lies_json<T: serde::de::DeserializeOwned + Default>(&self, name: &str) -> Ergebnis<T> {
        let datei = self.cloud_datei(name);
        if !datei.is_file() {
            return Ok(T::default());
        }
        serde_json::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei, grund: e.to_string() })
    }

    fn schreibe_json(&self, name: &str, wert: &impl Serialize) -> Ergebnis<()> {
        let datei = self.cloud_datei(name);
        if let Some(o) = datei.parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        // Was mit einem fremden Schlüssel verschlossen ist, ersetzt nichts.
        // Der Wechsel des Kontoschlüssels räumt es vorher weg.
        if krypto::datei_ist_verschluesselt(&datei) && matches!(ablage::lies_bytes(&datei), Err(Fehler::NichtEntschluesselbar(_))) {
            let daneben = datei.with_file_name(format!("{}-{name}", crate::kennung::AbsatzId::neu()));
            ablage::benenne_um(&datei, &daneben).map_err(Fehler::datei(&datei))?;
        }
        ablage::schreibe_atomar(&datei, &serde_json::to_vec(wert).unwrap_or_default())
    }

    /// Lässt er sich nicht lesen, beginnt der gemeinsame Stand neu. Das
    /// löscht nichts: Ohne ihn führt der Abgleich beide Seiten zusammen.
    pub fn cloudbasis(&self) -> Ergebnis<Basis> {
        match self.lies_json(BASIS) {
            Err(Fehler::NichtEntschluesselbar(_) | Fehler::EinstellungUnlesbar { .. } | Fehler::KeinUtf8(_)) => Ok(Basis::default()),
            sonst => sonst,
        }
    }

    pub fn speichere_cloudbasis(&self, basis: &Basis) -> Ergebnis<()> {
        self.schreibe_json(BASIS, basis)
    }

    /// Vergisst den gemeinsamen Stand, etwa wenn die Cloud aus ist.
    pub fn vergiss_cloudbasis(&self) {
        let _ = crate::platte::remove_file(self.cloud_datei(BASIS));
    }

    /// Der eigene Stand auf diesem Gerät. Arbeitsbereiche, die es hier nicht
    /// gibt, behalten ihren Stand aus `basis`; so löscht ein Gerät nichts,
    /// was es nur nicht kennt.
    pub fn cloudstand(&self, wer: &Wer, basis: &Cloudstand) -> Ergebnis<Cloudstand> {
        let nutzer = wer.nutzer();
        let mut ecken = BTreeMap::new();
        let mut hier = Vec::new();
        for b in self.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
            let id = b.angaben.id.als_str().to_string();
            let e = b.lese_ecke(&nutzer)?;
            if e != LeseEcke::default() {
                ecken.insert(id.clone(), e);
            }
            hier.push(id);
        }
        for (k, e) in &basis.ecken {
            if !hier.contains(k) {
                ecken.insert(k.clone(), e.clone());
            }
        }
        Ok(Cloudstand { ecken, einstellungen: persoenliche(&self.lies_einstellungen()?) }.geordnet())
    }

    /// Schreibt einen Stand aus der Cloud auf dieses Gerät. `None`, und
    /// geschrieben ist nichts, wenn hier seit `lokal` etwas gespeichert wurde:
    /// Sonst ginge etwa eine Notiz von eben verloren.
    pub fn uebernimm_cloudstand(&self, wer: &Wer, neu: &Cloudstand, lokal: &Cloudstand) -> Ergebnis<Option<Uebernommen>> {
        let nutzer = wer.nutzer();
        let leer = LeseEcke::default();
        let mut aus = Uebernommen::default();
        if self.cloudstand(wer, lokal)? != *lokal {
            return Ok(None);
        }
        for b in self.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
            let id = b.angaben.id.als_str().to_string();
            let soll = neu.ecken.get(&id).unwrap_or(&leer);
            if lokal.ecken.get(&id).unwrap_or(&leer) != soll {
                b.schreibe_lese_ecke(&nutzer, soll)?;
                aus.ecken.push(id);
            }
        }
        if neu.einstellungen != lokal.einstellungen {
            let mut e = self.lies_einstellungen()?;
            if uebernimm_einstellungen(self, &mut e, &neu.einstellungen) {
                self.speichere_einstellungen(&e)?;
                aus.einstellungen = true;
            }
        }
        Ok(Some(aus))
    }

    /// Der Schlüssel für „Nur für mich“ auf diesem Gerät, mit seinem Fach.
    pub fn privatschluessel(&self) -> Option<(Schluessel, Option<Privatfach>)> {
        let d: Privatdatei = serde_json::from_str(&ablage::lies_text(&self.cloud_datei(PRIVAT)).ok()?).ok()?;
        let mut bytes = aus_hex(&d.schluessel)?;
        let s = Schluessel::aus(&bytes);
        zeroize::Zeroize::zeroize(&mut bytes);
        Some((s?, d.fach))
    }

    /// Die Siegel der Fächer, die das jetzige Passwort nachweislich nicht mehr
    /// öffnet. Nur ein solches Fach ersetzt dieses Gerät in der Cloud, und
    /// jedes nur einmal. Jedes andere gilt für alle Geräte.
    pub fn ueberholte_faecher(&self) -> Vec<String> {
        ablage::lies_text(&self.cloud_datei(PRIVAT)).ok().and_then(|t| serde_json::from_str::<Privatdatei>(&t).ok()).map(|d| d.ueberholt).unwrap_or_default()
    }

    pub fn speichere_privatschluessel(&self, schluessel: &Schluessel, fach: Option<&Privatfach>, ueberholt: &[String]) -> Ergebnis<()> {
        self.schreibe_json(PRIVAT, &Privatdatei { schluessel: hex(schluessel.bytes()), fach: fach.cloned(), ueberholt: ueberholt.to_vec() })
    }

    /// Bei der Spielleitung: was zuletzt über die Spieler kam.
    pub fn spielerkonten_cloud(&self) -> Ergebnis<BTreeMap<String, Value>> {
        self.lies_json(SPIELERKONTEN)
    }

    pub fn speichere_spielerkonten_cloud(&self, konten: &BTreeMap<String, Value>) -> Ergebnis<()> {
        self.schreibe_json(SPIELERKONTEN, konten)
    }

    /// Der Schlüssel der angemeldeten Spielleitung für ihre eigene Cloud.
    pub fn cloudschluessel_spielleitung(&self) -> Option<Schluessel> {
        self.schluessel_kennung().and_then(|id| krypto::bekannter_schluessel(&id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;

    fn notiz(id: &str, text: &str, fuer_admin: bool, sek: i64) -> Notiz {
        Notiz { id: id.into(), artikel: String::new(), praesentation: String::new(), folie: None, text: text.into(), fuer_admin, geaendert: Timestamp::from_second(sek).unwrap(), ..Notiz::default() }
    }

    fn stand(fav: &[&str], notizen: Vec<Notiz>) -> Cloudstand {
        let e = LeseEcke { favoriten: fav.iter().map(|s| s.to_string()).collect(), notizen, ..LeseEcke::default() };
        Cloudstand { ecken: BTreeMap::from([("welt".to_string(), e)]), einstellungen: BTreeMap::new() }
    }

    /// Was ein Gerät mitschickt, muss auch das Zusammenführen kennen.
    #[test]
    fn texturen_und_fassung_der_videos_gelten_nur_fuer_dieses_geraet() {
        use crate::hauptmenue::Fassung;
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let mut dort = Einstellungen::default();
        dort.aussehen.gestaltung.texturen_aus = true;
        dort.hauptmenue.fassung = Fassung::VierK;
        assert_eq!(persoenliche(&dort), persoenliche(&Einstellungen::default()), "beides reist nicht");

        let mut hier = Einstellungen::default();
        hier.aussehen.gestaltung.texturen_aus = true;
        hier.hauptmenue.fassung = Fassung::Standbild;
        dort.hauptmenue.takt = 60;
        dort.aussehen.hintergrund_staerke = 12;
        assert!(uebernimm_einstellungen(&daten, &mut hier, &persoenliche(&dort)));
        assert_eq!((hier.hauptmenue.takt, hier.hauptmenue.fassung), (60, Fassung::Standbild));
        assert_eq!((hier.aussehen.hintergrund_staerke, hier.aussehen.gestaltung.texturen_aus), (12, true));
    }

    #[test]
    fn jede_mitgeschickte_einstellung_uebersteht_das_zusammenfuehren() {
        let e = persoenliche(&Einstellungen::default());
        assert!(e.keys().map(String::as_str).eq({ let mut l = PERSOENLICHE; l.sort_unstable(); l }));
    }

    #[test]
    fn sterne_von_zwei_geraeten_kommen_zusammen() {
        let mit = |s: &[&str]| Cloudstand { einstellungen: BTreeMap::from([("bogensterne".to_string(), serde_json::json!(s))]), ..Default::default() };
        let neu = fuehre_zusammen(&mit(&["a", "b"]), &mit(&["a", "b", "c"]), &mit(&["b", "d"]));
        let mut da: Vec<String> = serde_json::from_value(neu.einstellungen["bogensterne"].clone()).unwrap();
        da.sort();
        assert_eq!(da, ["b", "c", "d"], "dazugekommenes bleibt, weggenommenes geht");
        let ohne = fuehre_zusammen(&mit(&["a"]), &mit(&["a"]), &Cloudstand::default());
        assert_eq!(ohne.einstellungen["bogensterne"], serde_json::json!(["a"]), "ein älteres Gerät nimmt keinen Stern weg");
    }

    #[test]
    fn eine_notiz_von_eben_wird_nicht_ueberschrieben() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path().to_path_buf());
        let b = d.lege_arbeitsbereich_an("Probe", crate::datenordner::Art::Welt).unwrap();
        let id = b.angaben.id.als_str().to_string();
        let wer = Wer::Spielleitung;
        let mit = |n: Vec<Notiz>| LeseEcke { notizen: n, ..LeseEcke::default() };
        b.schreibe_lese_ecke(&wer.nutzer(), &mit(vec![notiz("a", "Alt", false, 1)])).unwrap();
        let lokal = d.cloudstand(&wer, &Cloudstand::default()).unwrap();
        let mut gemischt = lokal.clone();
        gemischt.ecken.insert(id, mit(vec![notiz("a", "Alt", false, 1), notiz("b", "Vom anderen PC", false, 2)]));

        // Zwischen Lesen und Schreiben kommt hier eine Notiz dazu.
        let eben = mit(vec![notiz("a", "Alt", false, 1), notiz("c", "Eben geschrieben", false, 3)]);
        b.schreibe_lese_ecke(&wer.nutzer(), &eben).unwrap();
        assert!(d.uebernimm_cloudstand(&wer, &gemischt, &lokal).unwrap().is_none());
        assert_eq!(b.lese_ecke(&wer.nutzer()).unwrap().notizen.len(), 2);
        assert!(b.lese_ecke(&wer.nutzer()).unwrap().notizen.iter().any(|n| n.text == "Eben geschrieben"));

        // Der nächste Versuch kennt sie und verliert nichts.
        let jetzt = d.cloudstand(&wer, &Cloudstand::default()).unwrap();
        let alle = fuehre_zusammen(&lokal, &jetzt, &gemischt);
        assert!(d.uebernimm_cloudstand(&wer, &alle, &jetzt).unwrap().is_some());
        assert_eq!(b.lese_ecke(&wer.nutzer()).unwrap().notizen.len(), 3);
    }

    #[test]
    fn zwei_geraete_verlieren_keine_notiz() {
        let b = stand(&["a"], vec![notiz("n1", "alt", false, 10)]);
        // Gerät 1 schreibt eine neue Notiz und ändert n1, Gerät 2 schreibt eine andere neue.
        let l = stand(&["a", "b"], vec![notiz("n1", "neu hier", false, 20), notiz("n2", "eins", true, 20)]);
        let f = stand(&["a", "c"], vec![notiz("n1", "neu dort", false, 30), notiz("n3", "zwei", false, 25)]);
        let m = fuehre_zusammen(&b, &l, &f);
        let e = &m.ecken["welt"];
        assert_eq!(e.favoriten, vec!["a", "b", "c"]);
        let texte: Vec<&str> = e.notizen.iter().map(|n| n.text.as_str()).collect();
        assert_eq!(texte, vec!["eins", "zwei", "neu dort"], "die neuere Fassung von n1 gewinnt, nichts geht verloren");
    }

    fn ordner(name: &str, darin: Option<&str>, artikel: &[&str]) -> Leseordner {
        Leseordner { name: name.into(), voruebergehend: false, darin: darin.map(Into::into), artikel: artikel.iter().map(|s| s.to_string()).collect(), ..Leseordner::default() }
    }
    fn mit_ordnern(o: Vec<Leseordner>) -> Cloudstand {
        let mut s = stand(&["a", "b", "c"], vec![]);
        s.ecken.get_mut("welt").unwrap().ordner = o;
        s
    }

    #[test]
    fn eine_neue_reihenfolge_kommt_auf_dem_anderen_geraet_an() {
        let b = mit_ordnern(vec![ordner("Eins", None, &["a", "b"]), ordner("Zwei", None, &[])]);
        let mut f = mit_ordnern(vec![ordner("Zwei", None, &[]), ordner("Eins", None, &["b", "a"])]);
        f.ecken.get_mut("welt").unwrap().favoriten = vec!["c".into(), "a".into(), "b".into()];
        // Hier ist nichts geschehen: Es gilt genau, was von dort kommt.
        assert_eq!(fuehre_zusammen(&b, &b, &f), f);
        assert_eq!(fuehre_zusammen(&b, &f, &b), f);
        // Hier kam inzwischen ein Favorit dazu: Die neue Reihe gilt trotzdem.
        let mut l = b.clone();
        l.ecken.get_mut("welt").unwrap().favoriten.push("d".into());
        assert_eq!(fuehre_zusammen(&b, &l, &f).ecken["welt"].favoriten, vec!["c", "a", "b", "d"]);
    }

    #[test]
    fn gegenlaeufig_verschachtelte_ordner_bleiben_sichtbar() {
        let b = mit_ordnern(vec![ordner("Eins", None, &["a"]), ordner("Zwei", None, &["b"])]);
        let l = mit_ordnern(vec![ordner("Eins", Some("Zwei"), &["a"]), ordner("Zwei", None, &["b"])]);
        let f = mit_ordnern(vec![ordner("Eins", None, &["a"]), ordner("Zwei", Some("Eins"), &["b"])]);
        for m in [fuehre_zusammen(&b, &l, &f), fuehre_zusammen(&b, &f, &l)] {
            let o = &m.ecken["welt"].ordner;
            assert_eq!(o.len(), 2);
            assert_eq!(o.iter().filter(|o| o.darin.is_none()).count(), 1, "einer liegt oben, einer darin: {o:?}");
        }
        // Eine ältere Version speichert ohne die Ebenen: Ordner und Artikel bleiben alle.
        let alt = fuehre_zusammen(&l, &l, &b);
        assert_eq!(alt.ecken["welt"].ordner, b.ecken["welt"].ordner);
        // Löscht ein Gerät den äußeren Ordner, rückt der innere nach oben.
        let weg = mit_ordnern(vec![ordner("Eins", None, &["a"])]);
        assert_eq!(fuehre_zusammen(&l, &weg, &l).ecken["welt"].ordner, weg.ecken["welt"].ordner);
    }

    #[test]
    fn geloeschtes_kommt_nicht_zurueck() {
        let b = stand(&["a", "b"], vec![notiz("n1", "x", false, 10), notiz("n2", "y", false, 10)]);
        let l = stand(&["a"], vec![notiz("n2", "y", false, 10)]);
        let f = stand(&["a", "b"], vec![notiz("n1", "x", false, 10), notiz("n2", "y", false, 10)]);
        let m = fuehre_zusammen(&b, &l, &f);
        assert_eq!(m.ecken["welt"].favoriten, vec!["a"]);
        assert_eq!(m.ecken["welt"].notizen.len(), 1);
        // Hat das andere Gerät die gelöschte Notiz inzwischen geändert, bleibt sie.
        let f2 = stand(&["a", "b"], vec![notiz("n1", "x geändert", false, 50), notiz("n2", "y", false, 10)]);
        let m2 = fuehre_zusammen(&b, &l, &f2);
        assert!(m2.ecken["welt"].notizen.iter().any(|n| n.text == "x geändert"));
    }

    #[test]
    fn verschluesselt_ist_nichts_lesbar_und_private_brauchen_ihr_fach() {
        let konto = Kennung::neu();
        let p = Schluessel::neu();
        let fach = Privatfach::neu(&p, "Passwort 1", Kosten::PROBE).unwrap();
        let bund = Cloudschluessel { wer: Wer::Spieler(konto.clone()), haupt: Some(Schluessel::neu()), privat: Some((p, fach.clone())) };
        let s = stand(&["a"], vec![notiz("n1", "Geheimtext Spinne", false, 10), notiz("n2", "Für die Spielleitung", true, 10)]);
        let (v, daten) = bund.packe(&s, true).unwrap();
        assert!(v && !daten.contains("Spinne") && !daten.contains("Spielleitung"));
        let e = bund.entpacke(true, &daten).unwrap();
        assert_eq!(e.stand.clone().mit_privaten(e.private.as_ref().unwrap()), s.clone().mit_privaten(&s.private()));
        // Unverschlüsselt bleibt „Nur für mich“ zu Hause.
        let (v, klar) = bund.packe(&s, false).unwrap();
        assert!(!v && klar.contains("Für die Spielleitung") && !klar.contains("Spinne"));
        // Das Fach öffnet nur das richtige Passwort.
        assert!(fach.oeffne("Passwort 1").is_some() && fach.oeffne("falsch").is_none());
        // Mit einem anderen Kontoschlüssel lässt sich nichts öffnen.
        let fremd = Cloudschluessel { wer: Wer::Spieler(konto), haupt: Some(Schluessel::neu()), privat: None };
        assert!(fremd.entpacke(true, &daten).is_none());
    }

    /// Nur eine Fassung, in der die eigene steckt, darf private Notizen löschen.
    #[test]
    fn nur_eine_folgefassung_darf_private_notizen_loeschen() {
        let p = Schluessel::neu();
        let fach = |pw: &str| Privatfach::neu(&p, pw, Kosten::PROBE).unwrap();
        let bund = |f: &Privatfach| Cloudschluessel { wer: Wer::Spieler(Kennung::neu()), haupt: Some(Schluessel::neu()), privat: Some((p.clone(), f.clone())) };
        let (f1, f2) = (fach("eins"), fach("zwei"));
        let b = bund(&f1);
        let s = stand(&[], vec![notiz("n1", "privat", false, 10)]);
        let (_, daten, a) = b.packe_mit(&s, true, None, neue_folge(&[], &[])).unwrap();
        let e1 = b.entpacke(true, &daten).unwrap();
        let basis = Basis { version: 3, folge: a.clone(), fach: Some(f1.siegel.clone()), ..Basis::default() };
        // Ohne Änderung bleibt die Fassung dieselbe, auch in einem neuen Stand.
        let (_, daten, gleich) = b.packe_mit(&stand(&["a"], s.ecken["welt"].notizen.clone()), true, e1.privatteil.as_ref(), neue_folge(&a, &a)).unwrap();
        assert_eq!(gleich, a);
        assert!(basis.ist_vorgaenger_von(&b.entpacke(true, &daten).unwrap(), 9));
        // Eine Folgefassung darf, eine unabhängige nicht.
        let leer = stand(&["a"], vec![]);
        let packe = |b: &Cloudschluessel, folge| b.entpacke(true, &b.packe_mit(&leer, true, None, folge).unwrap().1).unwrap();
        let danach = packe(&b, neue_folge(&a, &[]));
        assert!(basis.ist_vorgaenger_von(&danach, 9));
        assert!(!basis.ist_vorgaenger_von(&packe(&b, neue_folge(&[], &[])), 4));
        assert!(!Basis::default().ist_vorgaenger_von(&danach, 1));
        assert!(!basis.ist_vorgaenger_von(&Entpackt { private: None, ..danach }, 9), "was zu bleibt, beweist nichts");
        // Ohne Folge (0.4.8) nur direkt danach und mit demselben Fach.
        assert!(basis.ist_vorgaenger_von(&packe(&b, vec![]), 4));
        assert!(!basis.ist_vorgaenger_von(&packe(&b, vec![]), 5));
        assert!(!basis.ist_vorgaenger_von(&packe(&bund(&f2), vec![]), 4));
        // Die Folge wächst nicht ohne Ende, die eigene Kennung bleibt.
        let lang = (0..700).fold(vec![], |f: Vec<String>, _| neue_folge(&f, &a));
        assert_eq!(lang.len(), FOLGE_HOECHSTENS);
    }

    #[test]
    fn freigaben_oeffnet_nur_der_kontoschluessel() {
        let konto = Kennung::neu();
        let k = Schluessel::neu();
        let s = stand(&[], vec![notiz("n2", "An die Spielleitung", true, 10), notiz("n1", "privat", false, 10)]);
        let f = s.freigegebene();
        assert_eq!(f.len(), 1);
        let d = versiegle_freigabe(&k, &konto, &f);
        assert_eq!(oeffne_freigabe_mit(&k, &konto, &d).unwrap(), f);
        assert!(oeffne_freigabe_mit(&Schluessel::neu(), &konto, &d).is_none());
        assert!(oeffne_freigabe_mit(&k, &Kennung::neu(), &d).is_none(), "an das Konto gebunden");
    }

    #[test]
    fn anordnung_und_ordnerangaben_wandern_einzeln() {
        use crate::leseecke::Baustein;
        let o = |farbe: &str, ansicht: &str| Leseordner { name: "Abend".into(), farbe: farbe.into(), ansicht: ansicht.into(), ..Leseordner::default() };
        let bau = |art: &str| Some(vec![Baustein { id: art.into(), art: art.into(), ..Baustein::default() }]);
        let mit = |ordner, bausteine| LeseEcke { ordner: vec![ordner], bausteine, ..LeseEcke::default() };
        let b = mit(o("", ""), None);
        // Hier die Farbe, dort die Ansicht und die Anordnung: Alles gilt.
        let m = ecke(&b, &mit(o("rot", ""), None), &mit(o("", "liste"), bau("oft")));
        assert_eq!((m.ordner[0].farbe.as_str(), m.ordner[0].ansicht.as_str()), ("rot", "liste"));
        assert_eq!(m.bausteine, bau("oft"));
        // An beiden umgebaut: Es gilt das Gerät, das gerade abgleicht.
        assert_eq!(ecke(&b, &mit(o("", ""), bau("oft")), &mit(o("", ""), bau("text"))).bausteine, bau("oft"));
        // Auf Standard gesetzt kommt auch drüben an.
        let alt = mit(o("", ""), bau("oft"));
        assert_eq!(ecke(&alt, &alt, &b).bausteine, None);
        let neu = |k: &str| LeseEcke { weitere: Weitere([(k.to_string(), Value::from(1))].into()), ..LeseEcke::default() };
        assert_eq!(ecke(&LeseEcke::default(), &neu("a"), &neu("b")).weitere.0.len(), 2);
    }
}
