//! Ordner im Reiter „Dateien“ einer Kampagne (0.6.23). Eine Freigabe am Ordner
//! gilt für alles darin, auch in seinen Unterordnern. Eine zurückgehaltene
//! Datei bleibt trotzdem verborgen.

use std::collections::BTreeSet;

use crate::kampagne::{Ablage, Ablagesicht, Dateiordner, Kampagne, Nennung};

/// Der Ordner und alle darüber, von innen nach außen.
pub fn weg<'a>(ordner: &'a [Dateiordner], im: &str) -> Vec<&'a Dateiordner> {
    let mut aus: Vec<&Dateiordner> = vec![];
    let mut hier = im;
    while let Some(o) = ordner.iter().find(|o| !hier.is_empty() && o.id == hier).filter(|o| !aus.iter().any(|a| a.id == o.id)) {
        aus.push(o);
        hier = &o.im;
    }
    aus
}

/// Ob jemand die Datei sieht, und ob sie für alle frei ist. `fuer_ihn` sagt, ob
/// eine Liste ihn meint; eine leere meint jeden.
pub fn freigabe(k: &Kampagne, a: &Ablage, fuer_ihn: &dyn Fn(&[Nennung]) -> bool) -> Option<bool> {
    if a.zurueck {
        return None;
    }
    let eigene = a.frei.then_some(a.fuer.as_slice());
    let alle: Vec<&[Nennung]> = eigene.into_iter().chain(weg(&k.dateiordner, &a.im).into_iter().filter(|o| o.frei).map(|o| o.fuer.as_slice())).collect();
    alle.iter().any(|f| fuer_ihn(f)).then(|| alle.iter().any(|f| f.is_empty()))
}

/// Ob irgendjemand die Datei bekommt.
pub fn ist_frei(k: &Kampagne, a: &Ablage) -> bool {
    freigabe(k, a, &|_| true).is_some()
}

/// Der Weg zu einer Datei, soweit er ihn kennen darf: Der Name eines nicht
/// freigegebenen Ordners erscheint nirgends.
pub fn sichtbarer_weg<'a>(k: &'a Kampagne, im: &str, fuer_ihn: &dyn Fn(&[Nennung]) -> bool) -> Vec<&'a Dateiordner> {
    let mut w = weg(&k.dateiordner, im);
    // Bis zum äußersten Ordner, der für ihn frei ist. Darunter gilt es für alles.
    let bis = w.iter().rposition(|o| o.frei && fuer_ihn(&o.fuer)).map_or(0, |i| i + 1);
    w.truncate(bis);
    w
}

pub(crate) fn fuer_spieler(k: &Kampagne, dateien: &[Ablagesicht], fuer_ihn: &dyn Fn(&[Nennung]) -> bool) -> Vec<Dateiordner> {
    let mut aus: Vec<Dateiordner> = vec![];
    for d in dateien {
        let w = sichtbarer_weg(k, &d.im, fuer_ihn);
        for (i, o) in w.iter().enumerate() {
            if !aus.iter().any(|a| a.id == o.id) {
                aus.push(Dateiordner { id: o.id.clone(), name: o.name.clone(), im: w.get(i + 1).map(|x| x.id.clone()).unwrap_or_default(), ..Default::default() });
            }
        }
    }
    aus
}

/// Zwei PCs, die denselben alten Ordner umstellen, sollen denselben bekommen.
fn alte_kennung(name: &str) -> String {
    // FNV-1a, damit es überall und immer dasselbe ist.
    let zahl = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    format!("ordner-{zahl:016x}")
}

/// Macht aus den Ordnernamen bis 0.6.22 richtige Ordner und richtet, was beim
/// Zusammenführen zweier PCs nicht mehr zusammenpasst.
pub(crate) fn ordne(k: &mut Kampagne) {
    for a in &mut k.ablage {
        let name = std::mem::take(&mut a.ordner).trim().to_string();
        if name.is_empty() {
            continue;
        }
        let id = alte_kennung(&name);
        a.im = match k.dateiordner.iter().find(|o| o.id == id).or_else(|| k.dateiordner.iter().find(|o| o.im.is_empty() && o.name == name)) {
            Some(o) => o.id.clone(),
            None => {
                k.dateiordner.push(Dateiordner { id: id.clone(), name, ..Default::default() });
                id
            }
        };
    }
    let da: BTreeSet<String> = k.dateiordner.iter().map(|o| o.id.clone()).collect();
    for im in k.ablage.iter_mut().map(|a| &mut a.im).chain(k.dateiordner.iter_mut().map(|o| &mut o.im)) {
        if !im.is_empty() && !da.contains(im) {
            im.clear();
        }
    }
    // Zwei Ordner, die auf zwei PCs ineinander gelegt wurden: einer kommt nach oben.
    for i in 0..k.dateiordner.len() {
        if weg(&k.dateiordner, &k.dateiordner[i].id).last().is_some_and(|o| !o.im.is_empty()) {
            k.dateiordner[i].im.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(id: &str, im: &str, frei: bool, fuer: &[&str]) -> Dateiordner {
        Dateiordner { id: id.into(), name: format!("Name {id}"), im: im.into(), frei, fuer: fuer.iter().map(|f| Nennung { id: (*f).into(), ..Default::default() }).collect(), ..Default::default() }
    }

    fn d(id: &str, im: &str) -> Ablage {
        Ablage { id: id.into(), im: im.into(), datei: "x".into(), ..Default::default() }
    }

    #[test]
    fn aus_alten_namen_werden_ordner_und_jede_freigabe_bleibt() {
        let mut k = Kampagne::neu("Garten");
        k.ablage = vec![
            Ablage { ordner: "Briefe".into(), frei: true, ..d("a", "") },
            Ablage { ordner: " Briefe ".into(), ..d("b", "") },
            Ablage { ordner: "Karten".into(), ..d("c", "") },
            d("e", ""),
        ];
        let vorher: Vec<_> = k.ablage.iter().map(|a| (a.frei, a.fuer.clone())).collect();
        ordne(&mut k);
        assert_eq!(k.dateiordner.iter().map(|o| (o.name.as_str(), o.frei)).collect::<Vec<_>>(), [("Briefe", false), ("Karten", false)]);
        assert_eq!((k.ablage[0].im.clone(), k.ablage[3].im.as_str()), (k.ablage[1].im.clone(), ""));
        assert_eq!(k.ablage.iter().map(|a| (a.frei, a.fuer.clone())).collect::<Vec<_>>(), vorher);
        // Ein zweites Mal ändert nichts. Nach dem Umbenennen kommt eine Datei
        // einer älteren App trotzdem in denselben Ordner.
        let einmal = k.clone();
        ordne(&mut k);
        assert_eq!(k, einmal);
        k.dateiordner[0].name = "Post".into();
        k.ablage.push(Ablage { ordner: "Briefe".into(), ..d("f", "") });
        ordne(&mut k);
        assert_eq!((k.dateiordner.len(), &k.ablage[4].im), (2, &k.ablage[0].im));
    }

    #[test]
    fn die_freigabe_des_ordners_gilt_bis_ganz_unten_nur_nicht_fuer_zurueckgehaltenes() {
        let mut k = Kampagne::neu("Garten");
        k.dateiordner = vec![o("oben", "", false, &[]), o("mitte", "oben", true, &["p1"]), o("unten", "mitte", false, &[])];
        k.ablage = vec![d("a", "unten"), Ablage { zurueck: true, frei: true, ..d("b", "unten") }, d("c", "oben"), Ablage { frei: true, ..d("e", "oben") }];
        let sieht = |wer: &str| {
            let ihn = |f: &[Nennung]| f.is_empty() || f.iter().any(|n| n.id == wer);
            k.ablage.iter().filter_map(|a| freigabe(&k, a, &ihn).map(|alle| (a.id.clone(), alle, sichtbarer_weg(&k, &a.im, &ihn).iter().map(|o| o.id.clone()).collect::<Vec<_>>().join("<")))).collect::<Vec<_>>()
        };
        let z = |a: &str, b: bool, c: &str| (a.to_string(), b, c.to_string());
        assert_eq!(sieht("p1"), [z("a", false, "unten<mitte"), z("e", true, "")]);
        assert_eq!(sieht("p2"), [z("e", true, "")], "auch der Name „oben“ bleibt aus");
        assert_eq!(k.ablage.iter().filter(|a| ist_frei(&k, a)).count(), 2);
    }

    #[test]
    fn was_nicht_mehr_zusammenpasst_liegt_wieder_oben() {
        let mut k = Kampagne::neu("Garten");
        k.dateiordner = vec![o("x", "y", true, &[]), o("y", "x", false, &[]), o("z", "weg", false, &[])];
        k.ablage = vec![d("a", "weg"), d("b", "y")];
        ordne(&mut k);
        assert_eq!(k.dateiordner.iter().map(|o| o.im.as_str()).collect::<Vec<_>>(), ["", "x", ""]);
        assert_eq!(k.ablage[0].im, "");
        assert_eq!(weg(&k.dateiordner, "y").len(), 2);
    }
}
