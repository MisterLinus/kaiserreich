//! Das Formular `karte.yaml` (0.6.20): Bild, Besitzer, Provinzen, Orte, Figuren.
//!
//! Orte und Grenzen stehen dort in Prozent des Bildes von links oben. Was in
//! der App schon steht, hakt die Vorschau nicht von selbst an: Besitzer und
//! Figuren wechseln im Spiel, die Lieferung bleibt stehen.

use super::*;
use crate::karte::{Besitzer, Karte, ORTSARTEN, Ort, Ortszeichen, Pin, Provinz, Wechsel, hundertstel, punkte, ring};
use crate::reise::{Reiseart, WEGARTEN, Weg, Zuschlag, ort};

pub(super) const KARTE: &str = "Karte";

/// Kennung und Name aus der Lieferung.
type Wer = (String, String);

fn karte(k: &mut Kampagne) -> &mut Karte {
    if k.karten.is_empty() {
        k.karten.push(Karte { id: neue_id(), ..Default::default() });
    }
    &mut k.karten[0]
}

/// Was sich wiedererkennen lässt: an der Kennung, sonst am Namen.
trait Zeile {
    fn wer(&self) -> (&str, &str, &str);
    fn neu(id: String, wer: &Wer) -> Self;
    fn nenne(&mut self, kennung: &str);
}
macro_rules! zeile {
    ($($t:ident)*) => { $(impl Zeile for $t {
        fn wer(&self) -> (&str, &str, &str) { (&self.id, &self.kennung, &self.name) }
        fn neu(id: String, wer: &Wer) -> Self { Self { id, name: wer.1.clone(), ..Default::default() } }
        fn nenne(&mut self, kennung: &str) { if self.id != kennung { self.kennung = kennung.into(); } }
    })* };
}
zeile!(Besitzer Provinz Ort Pin Reiseart Zuschlag);

fn finde<'a, T: Zeile>(l: &'a [T], wer: &Wer) -> Option<&'a T> {
    let i = stelle(l, wer)?;
    Some(&l[i])
}

fn stelle<T: Zeile>(l: &[T], (kennung, name): &Wer) -> Option<usize> {
    l.iter().position(|x| x.wer().0 == kennung || x.wer().1 == kennung).or_else(|| l.iter().position(|x| x.wer().1.is_empty() && !name.is_empty() && schlicht(x.wer().2) == schlicht(name)))
}

fn hole<'a, T: Zeile>(l: &'a mut Vec<T>, wer: &Wer) -> &'a mut T {
    let i = stelle(l, wer).unwrap_or_else(|| {
        l.push(T::neu(neue_id(), wer));
        l.len() - 1
    });
    l[i].nenne(&wer.0);
    &mut l[i]
}

/// Ein Besitzer, den eine andere Zeile mitbringt. Entsteht er dabei erst, gilt
/// gleich, ob die Spieler ihn kennen: Seine eigene Zeile ist vielleicht nicht
/// angehakt, und ohne das stünde bei ihnen sein echter Name.
fn hole_besitzer<'a>(l: &'a mut Vec<Besitzer>, wer: &Wer, unbekannt: bool) -> &'a mut Besitzer {
    let neu = stelle(l, wer).is_none();
    let b = hole(l, wer);
    b.unbekannt |= neu && unbekannt;
    b
}

fn ist_unbekannt(b: &Value) -> bool {
    !wort(b, "name_spieler").is_empty()
}

fn offen(v: &Value) -> Option<bool> {
    sicht(v).map(|s| s == "alle")
}

fn wort_offen(o: bool) -> &'static str {
    sichtwort(if o { "alle" } else { "" })
}

fn kommazahl(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())
}

/// Ein Punkt in Prozent, `None`, wenn er fehlt oder neben dem Bild liegt.
fn punkt(v: &Value) -> Option<(i64, i64)> {
    let lies = |f: &str| kommazahl(&v[f]).filter(|p| (0.0..=100.0).contains(p)).map(hundertstel);
    Some((lies("x")?, lies("y")?))
}

impl Leser<'_> {
    fn kartenbild(&mut self, id: String, titel: String, status: String, rel: &str, art: &'static str, da: impl Fn(&Kampagne) -> bool + 'static, setze: impl Fn(&mut Kampagne, String) + 'static) {
        if rel.is_empty() {
            return;
        }
        let Some(p) = self.pfad(rel, GROESSTE_DATEI) else { return };
        self.dazu(Posten {
            id,
            gruppe: KARTE,
            titel,
            status,
            datei: true,
            zeige: Box::new(move |k| if da(k) { "ausgewählt".into() } else { String::new() }),
            tu: Box::new(move |k, lege| {
                let bild = lege(art, &p)?;
                setze(k, bild);
                Ok(())
            }),
        });
    }

    pub(super) fn karte(&mut self) {
        let v = self.formular("karte.yaml");
        if v.is_null() {
            return;
        }
        let kopf = &v["karte"];
        let (name, breite, frei, st) = (wort(kopf, "name"), ganzzahl(kopf, "breite_km").filter(|b| *b > 0), offen(kopf), status(kopf));
        if !name.is_empty() {
            self.dazu(Posten {
                id: "karte".into(),
                gruppe: KARTE,
                titel: format!("Karte: {name}"),
                status: st.clone(),
                datei: false,
                zeige: Box::new(|k| k.karten.first().filter(|k| !k.name.is_empty()).map(|k| zeilen(&[("", &k.name), ("Breite in km", &if k.breite_km > 0 { k.breite_km.to_string() } else { String::new() }), ("", wort_offen(k.offen))])).unwrap_or_default()),
                tu: Box::new(move |k, _| {
                    let x = karte(k);
                    x.name.clone_from(&name);
                    x.breite_km = breite.unwrap_or(x.breite_km);
                    x.offen = frei.unwrap_or(x.offen);
                    Ok(())
                }),
            });
        }
        self.kartenbild("kartenbild".into(), "Kartenbild".into(), st.clone(), &wort(kopf, "bild"), "landkarte", |k| k.karten.first().is_some_and(|k| !k.bild.is_empty()), |k, bild| karte(k).bild = bild);
        for art in ORTSARTEN {
            let da = move |k: &Kampagne| k.karten.first().is_some_and(|k| k.ortszeichen.iter().any(|z| z.id == art && !z.bild.is_empty()));
            self.kartenbild(format!("ortszeichen-{art}"), format!("Zeichen: {art}"), st.clone(), &wort(&kopf["ortszeichen"], art), "kartenzeichen", da, move |k, bild| {
                let l = &mut karte(k).ortszeichen;
                match l.iter_mut().find(|z| z.id == art) {
                    Some(z) => z.bild = bild,
                    None => l.push(Ortszeichen { id: art.into(), bild, ..Default::default() }),
                }
            });
        }
        self.kartenbesitzer(&v);
        self.provinzen(&v);
        self.orte(&v);
        self.pins(&v);
    }

    /// Wege, Tempo und Zuschläge aus `reisen.yaml` (0.6.21).
    pub(super) fn reisen(&mut self) {
        let v = self.formular("reisen.yaml");
        let mut gesehen = BTreeSet::new();
        for w in liste(&v, "wege") {
            let [kennung, von, nach, art, notiz] = ["kennung", "von", "nach", "art", "besonderheit"].map(|f| wort(w, f));
            if !self.einmalig(&kennung, &mut gesehen, "Ein Weg") {
                continue;
            }
            let km = ganzzahl(w, "km").unwrap_or(0);
            if von.is_empty() || nach.is_empty() || km <= 0 || WEGARTEN.iter().all(|(a, _)| *a != art) {
                self.mangel(format!("Dem Weg „{kennung}“ fehlen Anfang, Ende, Kilometer oder eine bekannte Art. Er wird übergangen."));
                continue;
            }
            let stelle = |k: &Karte, kennung: &str| k.wege.iter().position(|w| w.kennung == kennung || w.id == kennung);
            let k1 = kennung.clone();
            self.dazu(Posten {
                id: format!("weg-{kennung}"),
                gruppe: KARTE,
                titel: format!("Weg: {von} – {nach}"),
                status: status(w),
                datei: false,
                zeige: Box::new(move |k| {
                    let Some((x, w)) = k.karten.first().and_then(|x| Some((x, &x.wege[stelle(x, &k1)?]))) else { return String::new() };
                    let name = |wer: &str| ort(x, wer).map_or(wer.to_string(), |o| o.name.clone());
                    zeilen(&[("", &format!("{} – {}", name(&w.von), name(&w.nach))), ("Kilometer", &w.km.to_string()), ("Art", WEGARTEN.iter().find(|(a, _)| *a == w.art).map_or("", |(_, n)| n)), ("Notiz", &w.notiz)])
                }),
                tu: Box::new(move |k, _| {
                    let x = karte(k);
                    let i = stelle(x, &kennung).unwrap_or_else(|| {
                        x.wege.push(Weg { id: neue_id(), kennung: kennung.clone(), ..Default::default() });
                        x.wege.len() - 1
                    });
                    // Meint er denselben Ort nur anders geschrieben, bleibt es dabei.
                    let ende = |alt: &str, neu: &str| if ort(x, neu).is_some_and(|o| ort(x, alt).is_some_and(|a| a.id == o.id)) { alt.to_string() } else { neu.to_string() };
                    let (a, b) = (ende(&x.wege[i].von, &von), ende(&x.wege[i].nach, &nach));
                    let w = &mut x.wege[i];
                    (w.von, w.nach, w.km) = (a, b, km);
                    w.art.clone_from(&art);
                    setze(&mut w.notiz, &notiz);
                    Ok(())
                }),
            });
        }
        let mut gesehen = BTreeSet::new();
        for t in liste(&v, "tempo") {
            let wer: Wer = (wort(t, "kennung"), wort(t, "name"));
            if !self.einmalig(&wer.0, &mut gesehen, "Eine Reiseart") {
                continue;
            }
            // Was fehlt, geht dort nicht.
            let neu = WEGARTEN.map(|(a, _)| ganzzahl(t, a).unwrap_or(0).max(0));
            let w1 = wer.clone();
            self.dazu(Posten {
                id: format!("tempo-{}", wer.0),
                gruppe: KARTE,
                titel: format!("Reiseart: {}", wer.1),
                status: status(t),
                datei: false,
                zeige: Box::new(move |k| {
                    let Some(r) = k.karten.first().and_then(|x| finde(&x.reisearten, &w1)) else { return String::new() };
                    let tempo = WEGARTEN.iter().filter(|(a, _)| r.tempo(a) > 0).map(|(a, n)| format!("{n} {}", r.tempo(a))).collect::<Vec<_>>().join(", ");
                    zeilen(&[("", &r.name), ("Kilometer am Tag", &tempo)])
                }),
                tu: Box::new(move |k, _| {
                    let r = hole(&mut karte(k).reisearten, &wer);
                    setze(&mut r.name, &wer.1);
                    [r.strasse, r.pfad, r.gebirge, r.wasserweg, r.see, r.luft] = neu;
                    Ok(())
                }),
            });
        }
        let mut gesehen = BTreeSet::new();
        for z in liste(&v, "zuschlaege") {
            let name = wort(z, "name");
            let wer: Wer = (schlicht(&name), name);
            if !self.einmalig(&wer.0, &mut gesehen, "Ein Zuschlag") {
                continue;
            }
            // „2 Tage zusätzlich“: Es gilt die erste Zahl.
            let wirkung = wort(z, "wirkung");
            let Some(tage) = wirkung.split(|c: char| !c.is_ascii_digit()).find(|s| !s.is_empty()).and_then(|s| s.parse::<i64>().ok()) else {
                self.mangel(format!("Beim Zuschlag „{}“ steht keine Zahl von Tagen. Er wird übergangen.", wer.1));
                continue;
            };
            let (w1, wann) = (wer.clone(), wort(z, "wann"));
            self.dazu(Posten {
                id: format!("zuschlag-{}", wer.0),
                gruppe: KARTE,
                titel: format!("Zuschlag: {}", wer.1),
                status: status(z),
                datei: false,
                zeige: Box::new(move |k| k.karten.first().and_then(|x| finde(&x.zuschlaege, &w1)).map(|z| zeilen(&[("", &z.name), ("Wann", &z.wann), ("Tage", &z.tage.to_string())])).unwrap_or_default()),
                tu: Box::new(move |k, _| {
                    let z = hole(&mut karte(k).zuschlaege, &wer);
                    setze(&mut z.name, &wer.1);
                    setze(&mut z.wann, &wann);
                    z.tage = tage;
                    Ok(())
                }),
            });
        }
    }

    fn kartenbesitzer(&mut self, v: &Value) {
        let mut gesehen = BTreeSet::new();
        for b in liste(v, "besitzer") {
            let wer: Wer = (wort(b, "kennung"), wort(b, "name"));
            if !self.einmalig(&wer.0, &mut gesehen, "Ein Besitzer auf der Karte") {
                continue;
            }
            let mut farbe = wort(b, "farbe").to_lowercase();
            if !(farbe.is_empty() || farbe.len() == 7 && farbe.starts_with('#') && farbe[1..].bytes().all(|b| b.is_ascii_hexdigit())) {
                self.mangel(format!("„{farbe}“ bei {} ist keine Farbe wie #7a1f1f.", wer.1));
                farbe.clear();
            }
            // Fehlt das Feld, bleibt es, wie es hier steht.
            let unbekannt = b.get("name_spieler").map(|_| ist_unbekannt(b));
            let fk = wort(b, "fraktion");
            let fname = self.fraktionsnamen.iter().find(|(k, _)| *k == fk).map(|(_, n)| n.clone()).unwrap_or_default();
            let (w1, w2) = (wer.clone(), wer.clone());
            self.dazu(Posten {
                id: format!("besitzer-{}", wer.0),
                gruppe: KARTE,
                titel: format!("Besitzer: {}", wer.1),
                status: status(b),
                datei: false,
                zeige: Box::new(move |k| k.karten.first().and_then(|x| finde(&x.kartenbesitzer, &w1)).map(|b| zeilen(&[("", &b.name), ("Farbe", &b.farbe), ("", if b.unbekannt { "den Spielern unbekannt" } else { "den Spielern bekannt" }), ("Fraktion", finde_fraktion(k, &b.fraktion, "").map_or(b.fraktion.as_str(), |i| &k.fraktionen[i].name))])).unwrap_or_default()),
                tu: Box::new(move |k, _| {
                    let fraktion = finde_fraktion(k, &fk, &fname).filter(|_| !fk.is_empty()).map_or(fk.clone(), |i| k.fraktionen[i].id.clone());
                    let x = hole(&mut karte(k).kartenbesitzer, &w2);
                    setze(&mut x.name, &w2.1);
                    setze(&mut x.farbe, &farbe);
                    setze(&mut x.fraktion, &fraktion);
                    x.unbekannt = unbekannt.unwrap_or(x.unbekannt);
                    Ok(())
                }),
            });
            for (feld, titel) in [("wappen", "Wappen"), ("wappen_spieler", "Wappen für die Spieler")] {
                let (geheim, verborgen) = (feld == "wappen_spieler", ist_unbekannt(b));
                let (w1, w2) = (wer.clone(), wer.clone());
                let da = move |k: &Kampagne| k.karten.first().and_then(|x| finde(&x.kartenbesitzer, &w1)).is_some_and(|b| !if geheim { &b.wappen_spieler } else { &b.wappen }.is_empty());
                self.kartenbild(format!("{feld}-besitzer-{}", wer.0), format!("{titel}: {}", wer.1), status(b), &wort(b, feld), "kartenwappen", da, move |k, bild| {
                    let x = hole_besitzer(&mut karte(k).kartenbesitzer, &w2, verborgen);
                    *if geheim { &mut x.wappen_spieler } else { &mut x.wappen } = bild;
                });
            }
        }
    }

    fn provinzen(&mut self, v: &Value) {
        let besitzer: Vec<(Wer, bool)> = liste(v, "besitzer").iter().map(|b| ((wort(b, "kennung"), wort(b, "name")), ist_unbekannt(b))).collect();
        let mut gesehen = BTreeSet::new();
        for p in liste(v, "provinzen") {
            let wer: Wer = (wort(p, "kennung"), wort(p, "name"));
            if !self.einmalig(&wer.0, &mut gesehen, "Eine Provinz") {
                continue;
            }
            let bk = wort(p, "besitzer");
            let von = besitzer.iter().find(|((k, _), _)| *k == bk && !bk.is_empty()).cloned();
            if von.is_none() && !bk.is_empty() {
                self.mangel(format!("{} gehört „{bk}“, aber dieser Besitzer steht nicht im Formular.", wer.1));
            }
            let mut umriss = vec![];
            for r in liste(p, "umriss") {
                let ecken: Option<Vec<(f64, f64)>> = r.as_array().and_then(|l| l.iter().map(|e| Some((kommazahl(&e[0])?, kommazahl(&e[1])?))).collect());
                match ecken.and_then(|e| ring(&e)) {
                    Some(r) => umriss.push(r),
                    None => self.mangel(format!("Eine Grenze von {} ist keine Fläche auf dem Bild und bleibt weg.", wer.1)),
                }
            }
            let nachbarn: Vec<String> = liste(p, "nachbarn").iter().filter_map(Value::as_str).map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
            let felder = ["landschaft", "bedeutung", "notiz_spielleitung"].map(|f| wort(p, f));
            let (w1, w2, frei, kaestchen) = (wer.clone(), wer.clone(), offen(p), p["kaestchen"].as_bool());
            self.dazu(Posten {
                id: format!("provinz-{}", wer.0),
                gruppe: KARTE,
                titel: format!("Provinz: {}", wer.1),
                status: status(p),
                datei: false,
                zeige: Box::new(move |k| {
                    let Some((x, p)) = k.karten.first().and_then(|x| Some((x, finde(&x.provinzen, &w1)?))) else { return String::new() };
                    let bei = x.kartenbesitzer.iter().find(|b| b.id == p.besitzer).map_or("niemand", |b| &b.name);
                    let grenze = if p.umriss.is_empty() { String::new() } else { format!("{} mit {} Punkten", if p.umriss.len() == 1 { "eine Fläche".into() } else { format!("{} Flächen", p.umriss.len()) }, p.umriss.iter().map(|r| punkte(r).len()).sum::<usize>()) };
                    zeilen(&[("", &p.name), ("Besitzer", bei), ("", wort_offen(p.offen)), ("Grenze", &grenze), ("Nachbarn", &p.nachbarn.join(", ")), ("", if p.kaestchen { "in einem eigenen Kästchen" } else { "" }), ("Landschaft", &p.landschaft), ("Bedeutung", &p.bedeutung), ("Notiz", &p.notiz)])
                }),
                tu: Box::new(move |k, _| {
                    let tag = k.heute.clone();
                    let x = karte(k);
                    let neuer = von.as_ref().map(|(b, unbekannt)| hole_besitzer(&mut x.kartenbesitzer, b, *unbekannt).id.clone()).unwrap_or_default();
                    let p = hole(&mut x.provinzen, &w2);
                    setze(&mut p.name, &w2.1);
                    if !neuer.is_empty() && p.besitzer != neuer {
                        if !p.besitzer.is_empty() {
                            x.wechsel.push(Wechsel { id: neue_id(), am: jiff::Timestamp::now().as_millisecond(), tag, provinz: p.id.clone(), von: p.besitzer.clone(), nach: neuer.clone(), ..Default::default() });
                        }
                        p.besitzer = neuer;
                    }
                    if !umriss.is_empty() {
                        p.umriss.clone_from(&umriss);
                    }
                    if !nachbarn.is_empty() {
                        p.nachbarn.clone_from(&nachbarn);
                    }
                    for (ziel, neu) in [&mut p.landschaft, &mut p.bedeutung, &mut p.notiz].into_iter().zip(&felder) {
                        setze(ziel, neu);
                    }
                    p.offen = frei.unwrap_or(p.offen);
                    p.kaestchen = kaestchen.unwrap_or(p.kaestchen);
                    Ok(())
                }),
            });
        }
    }

    fn orte(&mut self, v: &Value) {
        let mut gesehen = BTreeSet::new();
        for o in liste(v, "orte") {
            let wer: Wer = (wort(o, "kennung"), wort(o, "name"));
            if !self.einmalig(&wer.0, &mut gesehen, "Ein Ort") {
                continue;
            }
            let Some((ox, oy)) = punkt(o) else {
                self.mangel(format!("{} hat keinen Platz auf dem Bild und wird übergangen.", wer.1));
                continue;
            };
            let art = Some(wort(o, "art")).filter(|a| ORTSARTEN.contains(&a.as_str())).unwrap_or_else(|| "sonstiges".into());
            let artikel = self.artikel(&wort(o, "wikiartikel"), "");
            let stichpunkte = liste(o, "stichpunkte").iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n");
            let (provinz, notiz, einwohner, frei) = (wort(o, "provinz"), wort(o, "notiz_spielleitung"), ganzzahl(o, "einwohner").filter(|e| *e > 0), offen(o));
            let (w1, w2) = (wer.clone(), wer.clone());
            self.dazu(Posten {
                id: format!("ort-{}", wer.0),
                gruppe: KARTE,
                titel: format!("Ort: {}", wer.1),
                status: status(o),
                datei: false,
                zeige: Box::new(move |k| {
                    let Some(o) = k.karten.first().and_then(|x| finde(&x.orte, &w1)) else { return String::new() };
                    let einwohner = if o.einwohner > 0 { o.einwohner.to_string() } else { "unbekannt".into() };
                    zeilen(&[("", &o.name), ("Art", &o.art), ("", wort_offen(o.offen)), ("Einwohner", &einwohner), ("Platz auf dem Bild", &platz(o.x, o.y)), ("", &o.stichpunkte), ("Notiz", &o.notiz)])
                }),
                tu: Box::new(move |k, _| {
                    let o = hole(&mut karte(k).orte, &w2);
                    for (ziel, neu) in [(&mut o.name, &w2.1), (&mut o.art, &art), (&mut o.provinz, &provinz), (&mut o.stichpunkte, &stichpunkte), (&mut o.artikel, &artikel), (&mut o.notiz, &notiz)] {
                        setze(ziel, neu);
                    }
                    (o.x, o.y) = (ox, oy);
                    o.einwohner = einwohner.unwrap_or(o.einwohner);
                    o.offen = frei.unwrap_or(o.offen);
                    Ok(())
                }),
            });
        }
    }

    /// Figuren nennen einen Ort oder einen eigenen Platz. Am Ort stehen sie
    /// nebeneinander darüber, damit man beide und den Ort noch trifft.
    fn pins(&mut self, v: &Value) {
        let am_ort = |p: &Value| liste(v, "orte").iter().find(|o| wort(o, "kennung") == wort(p, "ort")).and_then(punkt);
        let mut gesehen = BTreeSet::new();
        let mut schon: Vec<(i64, i64)> = vec![];
        for p in liste(v, "pins") {
            let name = wort(p, "charakter");
            let kennung = Some(wort(p, "kennung")).filter(|k| !k.is_empty()).unwrap_or_else(|| schlicht(&name));
            if !self.einmalig(&kennung, &mut gesehen, "Eine Figur auf der Karte") {
                continue;
            }
            let ort = if p.get("x").is_some() { punkt(p) } else {
                am_ort(p).map(|(x, y)| {
                    let n = schon.iter().filter(|s| **s == (x, y)).count() as i64;
                    schon.push((x, y));
                    // 0, 1, −1, 2, −2 … nebeneinander.
                    let seite = (n + 1) / 2 * if n % 2 == 1 { 1 } else { -1 };
                    ((x + seite * 450).clamp(0, crate::karte::GANZ), (y - 600).max(0))
                })
            };
            let Some((px, py)) = ort else {
                self.mangel(format!("Für {name} fehlt der Ort auf der Karte."));
                continue;
            };
            let (notiz, frei) = (wort(p, "notiz_spielleitung"), offen(p));
            let wer: Wer = (kennung.clone(), name.clone());
            let (w1, w2, w3, w4) = (wer.clone(), wer.clone(), wer.clone(), wer);
            self.dazu(Posten {
                id: format!("pin-{kennung}"),
                gruppe: KARTE,
                titel: format!("Figur auf der Karte: {name}"),
                status: status(p),
                datei: false,
                zeige: Box::new(move |k| k.karten.first().and_then(|x| finde(&x.pins, &w1)).map(|p| zeilen(&[("", &p.name), ("", wort_offen(p.offen)), ("Platz auf dem Bild", &platz(p.x, p.y)), ("Notiz", &p.notiz)])).unwrap_or_default()),
                tu: Box::new(move |k, _| {
                    let x = hole(&mut karte(k).pins, &w2);
                    setze(&mut x.name, &w2.1);
                    setze(&mut x.notiz, &notiz);
                    (x.x, x.y) = (px, py);
                    x.offen = frei.unwrap_or(x.offen);
                    Ok(())
                }),
            });
            self.kartenbild(format!("pinbild-{kennung}"), format!("Bild auf der Karte: {name}"), status(p), &wort(p, "bild"), "pin", move |k| k.karten.first().and_then(|x| finde(&x.pins, &w3)).is_some_and(|p| !p.bild.is_empty()), move |k, bild| hole(&mut karte(k).pins, &w4).bild = bild);
        }
    }
}

fn platz(x: i64, y: i64) -> String {
    format!("{} % von links, {} % von oben", x as f64 / 100.0, y as f64 / 100.0)
}
