//! Hinweise zu den Bögen der Spieler im Postfach der Spielleitung (0.6.4).
//!
//! Je Charakter höchstens einer, der alles sammelt, was nicht zu den Regeln
//! passt. Ungelesen wird er nur durch einen neuen Fehler. Begründete
//! Abweichungen stehen still dabei. Was die Spielleitung mit „Passt so“
//! abhakt, meldet sich erst wieder, wenn sich der Wert ändert: Der Schlüssel
//! eines Punkts ist sein Text samt Zahlen.
//!
//! Bögen im Baukasten und die der Spielleitung selbst melden nichts.
//!
//! ```text
//! <Datenordner>/postfach/bogen-<Kennung>.json   gelesen, erledigt, abgehakt
//! ```

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::bogen::{Bogen, Bogenordner};
use crate::bogenpruefung::{Befund, Gruppe, befunde};
use crate::datenordner::Datenordner;
use crate::fehler::Ergebnis;
use crate::feedback::Status;
use crate::kennung::Kennung;
use crate::postfach::ORDNER;
use crate::regelwerk::Regelordner;
use crate::schutz::hex;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Vermerk {
    status: Status,
    /// Was beim letzten Lesen dastand.
    gesehen: BTreeSet<String>,
    passt: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Punkt {
    pub schluessel: String,
    pub text: String,
    /// Wie im Prüfbericht, etwa `probe:p1`.
    pub stelle: String,
    /// Begründet anders, kein Fehler.
    pub bewusst: bool,
    /// Von der Spielleitung abgehakt.
    pub passt: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bogenhinweis {
    /// Kennung des Bogens.
    pub id: String,
    pub charakter: String,
    pub konto: String,
    /// Letzte Änderung am Bogen, Sekunden seit 1970.
    pub zeit: u64,
    pub status: Status,
    pub punkte: Vec<Punkt>,
}

fn schluessel(stelle: &str, text: &str) -> String {
    let mut h = Sha256::new();
    h.update(stelle.as_bytes());
    h.update([0]);
    h.update(text.as_bytes());
    hex(&h.finalize())[..16].to_string()
}

/// Ein übernommener Wert, der nicht zur Rechnung passt.
fn alt(b: &Bogen, x: &Befund) -> bool {
    x.gruppe == Gruppe::Fehler && x.stelle.strip_prefix("wert:").is_some_and(|z| b.uebernommen.iter().any(|u| u.ziel == z))
}

fn status(v: &Vermerk, punkte: &[Punkt]) -> Status {
    let gesehen = |p: &Punkt| v.gesehen.contains(&p.schluessel);
    let mut offene = punkte.iter().filter(|p| !p.bewusst && !p.passt);
    if offene.clone().any(|p| !gesehen(p)) {
        return Status::Neu;
    }
    let abgehakt = offene.next().is_none() && punkte.iter().any(|p| p.passt);
    if (v.status == Status::Erledigt || abgehakt) && punkte.iter().filter(|p| p.bewusst).all(gesehen) { Status::Erledigt } else { Status::Gelesen }
}

impl Datenordner {
    fn hinweisdatei(&self, id: &Kennung) -> PathBuf {
        self.wurzel.join(ORDNER).join(format!("bogen-{}.json", id.als_str()))
    }

    fn hinweisvermerk(&self, id: &Kennung) -> Vermerk {
        ablage::lies_text(&self.hinweisdatei(id)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    fn schreibe_hinweisvermerk(&self, id: &Kennung, v: &Vermerk) -> Ergebnis<()> {
        ablage::schreibe_atomar(&self.hinweisdatei(id), &serde_json::to_vec(v).expect("immer schreibbar"))
    }

    /// Alle Hinweise, der zuletzt geänderte Bogen zuerst.
    pub fn bogenhinweise(&self) -> Vec<Bogenhinweis> {
        let Ok(ordner) = Bogenordner::neu(self) else { return Vec::new() };
        let boegen: Vec<_> = ordner.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| b.art != "baukasten" && b.art != crate::spielerwelt::PROFIL && !b.besitzer.is_empty() && b.besitzer != "spielleitung").collect();
        if boegen.is_empty() {
            return Vec::new();
        }
        let Some(r) = Regelordner::neu(self).and_then(|o| o.lies()).ok().filter(|r| !r.eintraege.is_empty()) else { return Vec::new() };
        let kampagnen: Vec<_> = crate::kampagne::Kampagnenordner::neu(self).map(|o| o.alle()).unwrap_or_default().into_iter().filter_map(|(_, k)| k.ok()).collect();
        let mut aus: Vec<Bogenhinweis> = boegen
            .iter()
            .filter_map(|b| {
                let v = self.hinweisvermerk(&b.id);
                let befunde = befunde(&r, b);
                let mut punkte: Vec<Punkt> = befunde
                    .iter()
                    .filter(|x| x.gruppe != Gruppe::Offen && !alt(b, x))
                    .map(|x| {
                        let schluessel = schluessel(&x.stelle, &x.text);
                        let bewusst = x.gruppe == Gruppe::Abweichung;
                        Punkt { passt: !bewusst && v.passt.contains(&schluessel), schluessel, text: x.text.clone(), stelle: x.stelle.clone(), bewusst }
                    })
                    .collect();
                // Ein alter Bogen rechnet anders. Das ist bekannt und steht in einem Satz.
                let anders = befunde.iter().filter(|x| alt(b, x)).count();
                if anders > 0 {
                    let text = format!("{} aus dem alten Bogen {} von der Rechnung ab.", if anders == 1 { "Ein Wert".into() } else { format!("{anders} Werte") }, if anders == 1 { "weicht" } else { "weichen" });
                    punkte.push(Punkt { schluessel: schluessel("alt", &text), text, stelle: "alt".into(), bewusst: true, passt: false });
                }
                for (k, text) in kampagnen.iter().filter_map(|k| crate::kampagne::passt_nicht(k, b, &r).map(|t| (k, t))) {
                    let (stelle, schluessel) = (format!("kampagne:{}", k.id), schluessel("kampagne", &text));
                    punkte.push(Punkt { passt: v.passt.contains(&schluessel), schluessel, text, stelle, bewusst: false });
                }
                if punkte.is_empty() {
                    return None;
                }
                punkte.sort_by_key(|p| (p.bewusst, p.passt));
                Some(Bogenhinweis { id: b.id.als_str().into(), charakter: b.name.clone(), konto: b.besitzer.clone(), zeit: u64::try_from(b.geaendert() / 1000).unwrap_or(0), status: status(&v, &punkte), punkte })
            })
            .collect();
        aus.sort_by(|a, b| b.zeit.cmp(&a.zeit).then_with(|| a.id.cmp(&b.id)));
        aus
    }

    /// Neu, gelesen oder erledigt, bezogen auf das, was gerade dasteht.
    pub fn setze_hinweisstatus(&self, id: &Kennung, status: Status) -> Ergebnis<()> {
        let mut v = self.hinweisvermerk(id);
        v.gesehen = match status {
            Status::Neu => BTreeSet::new(),
            _ => self.bogenhinweise().into_iter().filter(|h| h.id == id.als_str()).flat_map(|h| h.punkte).map(|p| p.schluessel).collect(),
        };
        v.status = status;
        self.schreibe_hinweisvermerk(id, &v)
    }

    /// „Passt so“, oder doch nicht.
    pub fn hake_hinweis_ab(&self, id: &Kennung, schluessel: &str, passt: bool) -> Ergebnis<()> {
        let mut v = self.hinweisvermerk(id);
        if passt {
            v.passt.insert(schluessel.into());
        } else {
            v.passt.remove(schluessel);
            v.gesehen.insert(schluessel.into());
            v.status = Status::Gelesen;
        }
        self.schreibe_hinweisvermerk(id, &v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bogen::{Abweichung, Punkte, Schreiber, Wahl};
    use crate::regelwerk::{Entwurf, tests::garten};

    const S: Schreiber = Schreiber { wer: "konto-bena", geraet: "g" };

    fn aendere(o: &Bogenordner, b: &Bogen, tu: impl FnOnce(&mut Bogen)) -> Bogen {
        let mut neu = b.clone();
        tu(&mut neu);
        o.speichere(Some(b), &neu, S).unwrap()
    }

    #[test]
    fn ein_hinweis_je_bogen_und_er_schweigt_nach_passt_so() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path().to_path_buf());
        let r = Regelordner::neu(&d).unwrap();
        let entwurf = Entwurf { eintraege: garten().eintraege, ..Default::default() };
        let stand = r.pruefe(&entwurf).unwrap().stand;
        r.uebernimm(&entwurf, &stand, Schreiber { wer: "spielleitung", geraet: "g" }).unwrap();
        let o = Bogenordner::neu(&d).unwrap();
        let fehlerhaft = |b: &mut Bogen, n: i64| b.proben = vec![Punkte { id: "p1".into(), punkte: n, ..Default::default() }, Punkte { id: "gibt-es-nicht".into(), punkte: n, ..Default::default() }];
        let b = o.speichere(None, &Bogen { besitzer: "konto-bena".into(), art: "charakter".into(), wahl: vec![Wahl { id: "v".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }], ..Bogen::neu("Tinka") }, S).unwrap();
        assert!(d.bogenhinweise().is_empty(), "nur Offenes ist kein Hinweis");

        let b = aendere(&o, &b, |b| fehlerhaft(b, 2));
        let h = d.bogenhinweise();
        assert_eq!((h.len(), h[0].status, h[0].charakter.as_str(), d.post_neu()), (1, Status::Neu, "Tinka", 1));
        d.setze_hinweisstatus(&b.id, Status::Gelesen).unwrap();
        assert_eq!(d.bogenhinweise()[0].status, Status::Gelesen);

        // Eine begründete Abweichung kommt still dazu.
        let b = aendere(&o, &b, |b| b.abweichungen = vec![Abweichung { id: "a".into(), ziel: "g1".into(), art: "plus".into(), wert: 1.into(), grund: "Segen".into(), ..Default::default() }]);
        let h = d.bogenhinweise();
        assert!(h[0].punkte.iter().any(|p| p.bewusst && p.text.contains("Segen")), "{h:?}");
        assert_eq!((h[0].status, d.post_neu()), (Status::Gelesen, 0));

        // „Passt so“ für alle Fehler: erledigt, bis sich ein Wert ändert.
        d.setze_hinweisstatus(&b.id, Status::Gelesen).unwrap();
        for p in h[0].punkte.iter().filter(|p| !p.bewusst) {
            d.hake_hinweis_ab(&b.id, &p.schluessel, true).unwrap();
        }
        assert_eq!(d.bogenhinweise()[0].status, Status::Erledigt);
        let b = aendere(&o, &b, |b| b.titel = "Gärtnerin".into());
        assert_eq!(d.bogenhinweise()[0].status, Status::Erledigt, "anderes am Bogen stört nicht");
        let b = aendere(&o, &b, |b| fehlerhaft(b, 3));
        assert_eq!((d.bogenhinweise()[0].status, d.post_neu()), (Status::Neu, 1));

        // Im Baukasten und bei der Spielleitung bleibt es still.
        let b = aendere(&o, &b, |b| b.art = "baukasten".into());
        assert!(d.bogenhinweise().is_empty());
        aendere(&o, &b, |b| (b.art, b.besitzer) = ("charakter".into(), "spielleitung".into()));
        assert!(d.bogenhinweise().is_empty());
    }
}
