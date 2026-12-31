//! Beute verteilen (0.6.23). Zuerst steht die Verteilung in der Kampagne, dann
//! kommt sie an jeden Bogen. Bricht es dazwischen ab, holt [`hole_nach`] den
//! Rest nach. Jeder Schritt lässt sich wiederholen: Woran die Verteilung schon
//! steht, bleibt, wie es ist. Zwei PCs schreiben dieselben Kennungen, beim
//! Zusammenführen wird daraus eine.

use std::collections::BTreeSet;

use crate::ablage;
use crate::bogen::{Beute, Bogen, Bogenordner, Gegenstand, Schreiber};
use crate::bogenreise::gib_frei;
use crate::bruch::Bruch;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kampagne::{Anteil, Kampagne, Kampagnenordner, Verteilung};
use crate::kennung::Kennung;
use crate::regelwerk::Regelwerk;

fn kaputt(grund: String) -> Fehler {
    Fehler::Regelwerk { grund }
}

fn dingname(g: &Gegenstand, r: &Regelwerk) -> String {
    let name = if g.name.trim().is_empty() { r.eintrag(&g.vorlage).map(|e| e.name.as_str()).unwrap_or("Gegenstand") } else { g.name.trim() };
    if g.anzahl == Bruch::ganz(1) || g.anzahl == Bruch::NULL { name.into() } else { format!("{} × {name}", g.anzahl) }
}

struct Lage<'a> {
    kampagnen: Kampagnenordner,
    boegen: Bogenordner,
    r: &'a Regelwerk,
    s: Schreiber<'a>,
}

impl Lage<'_> {
    fn lies(&self, a: &Anteil) -> Ergebnis<Bogen> {
        let id = Kennung::parse(&a.bogen).map_err(|_| kaputt("Diesen Charakter gibt es nicht.".into()))?;
        self.boegen.lies(&id)
    }

    /// Ein Gegenstand, wie er zu diesem Bogen passt: nicht angelegt, und neben
    /// Zahlen aus einem alten Bogen kommt alles, was er ändert, obendrauf.
    fn passend(&self, b: &Bogen, g: &Gegenstand) -> Gegenstand {
        let mut g = Gegenstand { angelegt: false, ..g.clone() };
        if !b.uebernommen.is_empty() {
            g.wirkung.iter_mut().for_each(|w| w.obendrauf = true);
            let e = self.r.eintrag(&g.vorlage);
            let immer = e.iter().flat_map(|e| &e.bedingt).filter(|x| x.bei == "immer").flat_map(|x| &x.wirkungen);
            let ziele: BTreeSet<&str> = e.iter().flat_map(|e| &e.wirkungen).chain(immer).map(|w| w.ziel.as_str()).collect();
            g.regeln_obendrauf = ziele.into_iter().filter(|z| *z != "waffenangriff" && b.uebernommen.iter().any(|u| u.ziel == *z && u.zahl.is_some())).map(String::from).collect();
        }
        g
    }

    /// Legt einem seinen Anteil an den Bogen und sagt, wie viel Geld er danach hat.
    fn gib(&self, k: &Kampagne, v: &Verteilung, a: &Anteil) -> Ergebnis<Bogen> {
        let da = self.lies(a)?;
        if da.beute.iter().any(|b| b.id == v.id) {
            return Ok(da);
        }
        let mut neu = da.clone();
        for g in &a.dinge {
            if !g.bild.is_empty() && self.boegen.bildpfad(&da.id, &g.bild).is_none() {
                if let Some(pfad) = self.kampagnen.dateipfad(&k.id, &g.bild) {
                    self.boegen.schreibe_bild(&da.id, &g.bild, &ablage::lies_bytes(&pfad)?)?;
                }
            }
            if !neu.gegenstaende.iter().any(|x| x.id == g.id) {
                neu.gegenstaende.push(self.passend(&da, g));
            }
        }
        for x in &a.abweichungen {
            if !neu.abweichungen.iter().any(|y| y.id == x.id) {
                neu.abweichungen.push(x.clone());
            }
        }
        let was = a.dinge.iter().map(|g| dingname(g, self.r)).collect::<Vec<_>>().join(", ");
        neu.beute.push(Beute { id: v.id.clone(), am: v.am, von: v.von.clone(), was, geld: a.geld.clone(), ..Default::default() });
        gib_frei(self.r, Some(&da), &mut neu);
        self.boegen.speichere(Some(&da), &neu, self.s)
    }

    /// Nimmt einem seinen Anteil wieder ab, soweit er noch da ist.
    fn nimm(&self, v: &Verteilung, a: &Anteil) -> Ergebnis<()> {
        let da = self.lies(a)?;
        if !da.beute.iter().any(|b| b.id == v.id) {
            return Ok(());
        }
        let mut neu = da.clone();
        let dinge: BTreeSet<&str> = a.dinge.iter().map(|g| g.id.as_str()).collect();
        neu.gegenstaende.retain(|g| !dinge.contains(g.id.as_str()));
        neu.abweichungen.retain(|x| !x.ziel.strip_prefix("waffe:").is_some_and(|id| dinge.contains(id)));
        neu.verbraucht.retain(|x| !x.id.split('@').next().is_some_and(|id| dinge.contains(id)));
        neu.beute.retain(|b| b.id != v.id);
        // Was ausgegeben ist, ist weg: Schulden macht dadurch niemand.
        for art in a.geld.keys().filter(|art| neu.muenzen(art) < Bruch::NULL).cloned().collect::<Vec<_>>() {
            neu.setze_muenzen(&art, Bruch::NULL);
        }
        self.boegen.speichere(Some(&da), &neu, self.s).map(|_| ())
    }

    fn halte_fest(&self, id: &Kennung, v: &Verteilung) -> Ergebnis<Kampagne> {
        let da = self.kampagnen.lies(id)?;
        let mut neu = da.clone();
        match neu.beute.iter_mut().find(|x| x.id == v.id) {
            Some(x) => *x = v.clone(),
            None => neu.beute.push(v.clone()),
        }
        self.kampagnen.speichere(Some(&da), &neu, self.s)
    }

    /// Bringt eine offene Verteilung zu Ende. Ein Charakter, den es nicht mehr
    /// gibt, hält die anderen nicht auf.
    /// Klappt es bei einem nicht, bekommen die anderen ihren Teil trotzdem,
    /// und die Verteilung bleibt offen.
    fn vollende(&self, k: &Kampagne, mut v: Verteilung) -> Ergebnis<Kampagne> {
        let mut fehler = None;
        for i in 0..v.anteile.len() {
            let a = v.anteile[i].clone();
            if Kennung::parse(&a.bogen).map_or(true, |id| !self.boegen.pfad(&id).is_file()) {
                continue;
            }
            let getan = if v.zurueck { self.nimm(&v, &a).map(|_| None) } else { self.gib(k, &v, &a).map(Some) };
            match getan {
                Ok(Some(b)) => v.anteile[i].danach = a.geld.keys().map(|art| (art.clone(), b.muenzen(art).abgerundet())).collect(),
                Ok(None) => {}
                Err(f) => fehler = Some(f),
            }
        }
        v.offen = fehler.is_some();
        let k = self.halte_fest(&k.id, &v)?;
        fehler.map_or(Ok(k), Err)
    }
}

fn lage<'a>(daten: &Datenordner, r: &'a Regelwerk, s: Schreiber<'a>) -> Ergebnis<Lage<'a>> {
    Ok(Lage { kampagnen: Kampagnenordner::neu(daten)?, boegen: Bogenordner::neu(daten)?, r, s })
}

/// Verteilt. Dieselbe Verteilung noch einmal ändert nichts, außer sie war
/// zurückgenommen: Dann kommt sie wieder.
pub fn verteile(daten: &Datenordner, r: &Regelwerk, kampagne: &Kennung, v: &Verteilung, s: Schreiber) -> Ergebnis<Kampagne> {
    let l = lage(daten, r, s)?;
    let k = l.kampagnen.lies(kampagne)?;
    if v.id.is_empty() || v.anteile.is_empty() {
        return Err(kaputt("Es gibt noch nichts zu verteilen.".into()));
    }
    if let Some(da) = k.beute.iter().find(|x| x.id == v.id && !x.zurueck) {
        return if da.offen { l.vollende(&k, da.clone()) } else { Ok(k) };
    }
    let mut dinge = BTreeSet::new();
    for a in &v.anteile {
        l.lies(a).map_err(|_| kaputt("Einen der Charaktere kann die App gerade nicht lesen. Es ist noch nichts verteilt.".into()))?;
        if a.geld.values().any(|n| *n < 0) || a.dinge.iter().any(|g| g.id.is_empty() || g.anzahl < Bruch::NULL || !dinge.insert(g.id.as_str())) {
            return Err(kaputt("An dieser Verteilung stimmt etwas nicht. Es ist noch nichts verteilt.".into()));
        }
    }
    let boegen: BTreeSet<&str> = v.anteile.iter().map(|a| a.bogen.as_str()).collect();
    if boegen.len() != v.anteile.len() {
        return Err(kaputt("Ein Charakter steht zweimal in dieser Verteilung. Es ist noch nichts verteilt.".into()));
    }
    let mut v = Verteilung { offen: true, zurueck: false, ..v.clone() };
    for a in &mut v.anteile {
        a.id = a.bogen.clone();
        a.danach.clear();
        a.geld.retain(|_, n| *n > 0);
    }
    let k = l.halte_fest(kampagne, &v)?;
    l.vollende(&k, v)
}

/// Nimmt eine Verteilung zurück.
pub fn nimm_zurueck(daten: &Datenordner, r: &Regelwerk, kampagne: &Kennung, id: &str, s: Schreiber) -> Ergebnis<Kampagne> {
    let l = lage(daten, r, s)?;
    let k = l.kampagnen.lies(kampagne)?;
    let v = k.beute.iter().find(|v| v.id == id).cloned().ok_or_else(|| kaputt("Diese Verteilung gibt es nicht (mehr).".into()))?;
    if v.zurueck && !v.offen {
        return Ok(k);
    }
    let v = Verteilung { zurueck: true, offen: true, ..v };
    let k = l.halte_fest(kampagne, &v)?;
    l.vollende(&k, v)
}

/// Was sich seit dem Verteilen getan hat, als Sätze. Leer: Alles ist noch da.
pub fn pruefe(daten: &Datenordner, r: &Regelwerk, kampagne: &Kennung, id: &str) -> Ergebnis<Vec<String>> {
    let l = lage(daten, r, Schreiber { wer: "", geraet: "" })?;
    let k = l.kampagnen.lies(kampagne)?;
    let mut aus = vec![];
    for (v, a) in k.beute.iter().filter(|v| v.id == id && !v.zurueck).flat_map(|v| v.anteile.iter().map(move |a| (v, a))) {
        let Ok(b) = l.lies(a) else {
            aus.push("Einen der Charaktere gibt es nicht mehr. Bei ihm ändert sich nichts.".into());
            continue;
        };
        if !b.beute.iter().any(|x| x.id == v.id) {
            continue;
        }
        let wer = if b.name.trim().is_empty() { "Ein Charakter ohne Namen" } else { b.name.trim() };
        for g in &a.dinge {
            let name = dingname(&Gegenstand { anzahl: Bruch::ganz(1), ..g.clone() }, r);
            match b.gegenstaende.iter().find(|x| x.id == g.id) {
                None => aus.push(format!("{wer} hat „{name}“ nicht mehr.")),
                Some(x) if x.anzahl != g.anzahl => aus.push(format!("{wer} hat von „{name}“ jetzt {} statt {}.", x.anzahl, g.anzahl)),
                Some(x) if x.angelegt => aus.push(format!("{wer} trägt „{name}“ gerade.")),
                Some(_) => {}
            }
        }
        for (art, n) in &a.geld {
            let (hat, name) = (b.muenzen(art), r.eintrag(art).map_or(art.as_str(), |e| e.name.as_str()));
            if hat.abgerundet() < *n {
                aus.push(format!("{wer} hat nur noch {hat} von {n} {name}. Mehr lässt sich nicht zurückholen."));
            } else if a.danach.get(art).is_some_and(|d| hat.abgerundet() < *d) {
                aus.push(format!("{wer} hat seitdem {name} ausgegeben oder umgetauscht."));
            }
        }
    }
    Ok(aus)
}

/// Bringt zu Ende, was beim letzten Mal abbrach. Wahr, wenn es etwas gab.
pub fn hole_nach(daten: &Datenordner, r: &Regelwerk, s: Schreiber) -> Ergebnis<bool> {
    let l = lage(daten, r, s)?;
    let mut etwas = false;
    for k in l.kampagnen.lesbare() {
        for v in k.beute.iter().filter(|v| v.offen) {
            // Was wieder nicht klappt, kommt beim nächsten Mal dran.
            etwas |= l.vollende(&k, v.clone()).is_ok();
        }
    }
    Ok(etwas)
}

#[cfg(test)]
#[path = "beute_tests.rs"]
mod tests;
