//! Historikbäume: Länder, Dynastien und Organisationen als Balken auf einem
//! Zeitstrahl (Schritt 6).
//!
//! Ein Historikbaum ist ein Artikel unter „Historikbäume“, in dessen Kopf
//! seine Zeilen stehen. Zeiten sind durchgezählte Tage, damit ein Balken in
//! jedem Kalender an derselben Stelle steht. Ein neuer Balken übernimmt die
//! Zeit seines Artikels; danach bestimmt der Baum, wo er steht. Den Artikel
//! ändert nur, wer es beim Verschieben ausdrücklich will.

use std::collections::HashSet;

use serde::Serialize;

use super::suche::grundform;
use super::{Bezug, Kurz, Wiki, Wikieinstellungen, schreiben};
use crate::artikel::kopf::{Historikbaum, Historikzeile};
use crate::fehler::{Ergebnis, Fehler};
use crate::kalender::{Kalender, genauigkeit};
use crate::kennung::Kennung;
use crate::sicht::Sicht;
use crate::zeit::{Weltdatum, Zeitraum};

/// Die Unter-Kategorie, in der Historikbäume liegen.
pub const UNTER: &str = "Historikbäume";

/// Ob ein Artikel ein Historikbaum ist: Er trägt einen, oder er steht in der
/// Unter-Kategorie „Historikbäume“. Ein dort von Hand angelegter Artikel ist
/// so ein leerer Historikbaum; beim ersten Speichern bekommt er seinen.
pub fn ist_historikbaum(kopf: &crate::artikel::kopf::Kopf) -> bool {
    kopf.historik.is_some() || kopf.unter.as_deref().is_some_and(|u| grundform(u) == grundform(UNTER))
}
/// So viele Jahresmarken schickt der Kern höchstens; bei längeren Spannen
/// zählt er in größeren Schritten.
const MARKEN: i64 = 6000;
/// Rand vor dem ersten und nach dem letzten Balken, in Jahren.
const RAND: i64 = 25;
/// Ein leerer Baum zeigt so viele Jahre vor und nach der Gegenwart.
const LEER: i64 = 100;

/// Der Historikbaum zum Anzeigen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Historikansicht {
    pub kennung: String,
    pub titel: String,
    /// So, wie er gespeichert ist; die Oberfläche schickt ihn geändert zurück.
    pub roh: Historikbaum,
    /// Der Kalender der Zeitachse.
    pub kalender: Option<Bezug>,
    /// Tage eines Jahres in diesem Kalender, für den Zoom.
    pub jahreslaenge: i64,
    /// Die Zeilen in Anzeigereihenfolge: jede Oberzeile, darunter ihre Zeilen.
    pub zeilen: Vec<Historikbalken>,
    /// Jahresanfänge im gezeigten Bereich.
    pub jahre: Vec<Jahresmarke>,
    /// Der heutige Tag der Welt.
    pub gegenwart: Option<i64>,
    /// Der Bereich, den die Achse zeigt.
    pub von: i64,
    pub bis: i64,
    /// Das eingetragene Anfangs- und Endjahr des Strahls, in Worten.
    pub anfang_text: Option<String>,
    pub ende_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Historikbalken {
    pub id: String,
    /// Wie tief die Zeile hängt: 0 oben, 1 unter einer anderen Zeile …
    pub ebene: usize,
    pub unter: Option<String>,
    pub titel: String,
    pub artikel: Option<Kurz>,
    pub farbe: Option<String>,
    pub von: Option<i64>,
    pub bis: Option<i64>,
    /// Ohne Ende läuft der Balken bis heute.
    pub offen: bool,
    /// Anfang und Ende in Worten, im Kalender der Achse.
    pub zeit_text: String,
    /// Die Zeit, die der Artikel selbst nennt, in Tagen.
    pub artikel_von: Option<i64>,
    pub artikel_bis: Option<i64>,
    pub marken: Vec<Historikmarke>,
    /// Alle weiteren Artikel des Balkens, auch die ohne Zeit.
    pub eintraege: Vec<Bezug>,
    /// Die Reihe, in der der Balken liegt, von oben gezählt.
    pub reihe: u32,
    /// Der Artikel der Zeile ist gelöscht.
    pub fehlt: bool,
    pub nur_spielleitung: bool,
}

/// Ein Ereignis, eine Geburt oder ein Tod auf einem Balken.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Historikmarke {
    pub kennung: String,
    pub titel: String,
    /// `krieg`, `ereignis`, `geburt` oder `tod`.
    pub art: String,
    pub tag: i64,
    /// Bei Ereignissen mit Dauer, etwa einem Krieg: das Ende.
    pub bis: Option<i64>,
    pub text: String,
    pub bild: Option<String>,
    pub bildmitte: Option<super::verzeichnis::Bildmitte>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Jahresmarke {
    pub tag: i64,
    /// Durchgezählt, für Zehner- und Hunderterschritte.
    pub jahr: i64,
    pub text: String,
}

/// Wörter, an denen die App einen Krieg erkennt.
const KRIEG: [&str; 4] = ["krieg", "schlacht", "feldzug", "belagerung"];

impl Wiki<'_> {
    fn historik_lesen(&self, kennung: &str) -> Ergebnis<(crate::artikel::Artikel, Historikbaum)> {
        let k = Kennung::parse(kennung).map_err(|_| Fehler::ArtikelFehlt(kennung.to_string()))?;
        // Über das Verzeichnis gelesen, damit der Sichtfilter greift (P-14).
        let artikel = self.verzeichnis.lies(&k)?;
        if !ist_historikbaum(&artikel.kopf) {
            return Err(Fehler::AufbauUngueltig(format!("„{}“ ist kein Historikbaum.", artikel.kopf.titel)));
        }
        let baum = artikel.kopf.historik.clone().unwrap_or_default();
        Ok((artikel, baum))
    }

    /// Anfang und Ende eines Artikels als Tage (Ende: der letzte Tag, den das
    /// Datum meint, also bei „1211“ der letzte Tag des Jahres).
    fn artikeltage(&self, e: &super::verzeichnis::Eintrag) -> (Option<i64>, Option<i64>) {
        let Some(kal) = self.kalender_von(e.kalender.as_ref(), None) else {
            return (None, None);
        };
        let von = e.beginn.and_then(|d| kal.spanne(&d).ok()).map(|(a, _)| a);
        let bis = e.ende.and_then(|d| kal.spanne(&d).ok()).map(|(_, b)| b);
        (von, bis)
    }

    fn ist_krieg(e: &super::verzeichnis::Eintrag) -> bool {
        let text = grundform(&format!("{} {}", e.titel, e.unter.as_deref().unwrap_or("")));
        KRIEG.iter().any(|w| text.contains(w))
    }

    /// Die Marken eines zugeordneten Artikels: bei Lebewesen Geburt und Tod,
    /// sonst ein Ereignis (mit Dauer, wenn es ein Ende hat).
    fn marken_von(
        &self,
        k: &Kennung,
        lebensdaten: bool,
        kal: Option<&Kalender>,
    ) -> Vec<Historikmarke> {
        let Some(e) = self.verzeichnis.finde(k) else {
            return Vec::new();
        };
        let (von, bis) = self.artikeltage(e);
        let in_worten = |tag: i64| {
            kal.and_then(|k| k.datum(tag))
                .map(|d| kal.map_or_else(String::new, |k| k.in_worten(&d)))
                .unwrap_or_default()
        };
        let kurz = self.kurz(e);
        let marke = |art: &str, tag: i64, bis: Option<i64>, text: String| Historikmarke {
            kennung: e.kennung.als_str().to_string(),
            titel: e.titel.clone(),
            art: art.into(),
            tag,
            bis,
            text,
            bild: kurz.bild.clone(),
            bildmitte: kurz.bildmitte,
        };
        if e.typ == "lebewesen" {
            if !lebensdaten {
                return Vec::new();
            }
            let mut aus = Vec::new();
            if let Some(t) = von {
                aus.push(marke(
                    "geburt",
                    t,
                    None,
                    format!("Geboren {}", in_worten(t)),
                ));
            }
            if let (Some(d), Some(kal_e)) = (e.ende, self.kalender_von(e.kalender.as_ref(), None))
                && let Ok((t, _)) = kal_e.spanne(&d)
            {
                aus.push(marke("tod", t, None, format!("Gestorben {}", in_worten(t))));
            }
            return aus;
        }
        let Some(t) = von.or(bis) else {
            return Vec::new();
        };
        let ende = bis.filter(|b| *b > t + 1 && e.beginn.is_some());
        let text = match ende {
            Some(b) => format!("{} bis {}", in_worten(t), in_worten(b)),
            None => in_worten(t),
        };
        vec![marke(
            if Self::ist_krieg(e) {
                "krieg"
            } else {
                "ereignis"
            },
            t,
            ende,
            text,
        )]
    }

    /// Der Historikbaum zum Anzeigen, mit der Zeitachse im gewählten Kalender.
    pub fn historikbaum(
        &self,
        kennung: &str,
        einst: &Wikieinstellungen,
    ) -> Ergebnis<Historikansicht> {
        let (artikel, baum) = self.historik_lesen(kennung)?;
        let kal = self
            .kalender_von(baum.kalender.as_ref(), Some(einst))
            .or_else(|| self.kalender_von(None, Some(einst)));
        let gegenwart = self.gegenwart(einst).map(|(_, t)| t);
        let in_worten = |tag: i64| {
            kal.and_then(|k| Some(k.in_worten(&k.datum(tag)?)))
                .unwrap_or_default()
        };

        // Reihenfolge: jede Zeile, gleich darunter die Zeilen, die an ihr hängen.
        let ids: HashSet<&str> = baum.zeilen.iter().map(|z| z.id.as_str()).collect();
        let mut reihe: Vec<(usize, &Historikzeile)> = Vec::new();
        fn haenge<'b>(
            zeilen: &'b [Historikzeile],
            oben: Option<&str>,
            ebene: usize,
            ids: &HashSet<&str>,
            reihe: &mut Vec<(usize, &'b Historikzeile)>,
        ) {
            for z in zeilen.iter().filter(|z| match oben {
                None => z
                    .unter
                    .as_deref()
                    .is_none_or(|u| !ids.contains(u) || u == z.id),
                Some(o) => z.unter.as_deref() == Some(o) && z.id != o,
            }) {
                if reihe.iter().any(|(_, x)| x.id == z.id) || ebene > 8 {
                    continue;
                }
                reihe.push((ebene, z));
                haenge(zeilen, Some(&z.id), ebene + 1, ids, reihe);
            }
        }
        haenge(&baum.zeilen, None, 0, &ids, &mut reihe);

        // Ohne eigene Reihe liegt ein Balken unter allen, die eine haben; hat
        // keiner eine (Bäume bis 0.4.3), gilt damit die alte Reihenfolge.
        let mut naechste = reihe.iter().filter_map(|(_, z)| z.reihe).max().map_or(0, |r| r.saturating_add(1));
        let zeilen: Vec<Historikbalken> = reihe
            .into_iter()
            .map(|(ebene, z)| {
                let hoehe = z.reihe.unwrap_or_else(|| {
                    naechste = naechste.saturating_add(1);
                    naechste - 1
                });
                let eintrag = z.artikel.as_ref().and_then(|k| self.verzeichnis.finde(k));
                let (artikel_von, artikel_bis) =
                    eintrag.map_or((None, None), |e| self.artikeltage(e));
                let fehlt = z.artikel.is_some() && eintrag.is_none();
                let titel = match (eintrag, &z.name) {
                    (Some(e), _) => e.titel.clone(),
                    (None, Some(n)) if !n.trim().is_empty() => n.clone(),
                    (None, _) if fehlt => "Artikel fehlt".into(),
                    _ => "Ohne Namen".into(),
                };
                let zeit_text = match (z.von, z.bis) {
                    (Some(v), Some(b)) => format!("{} bis {}", in_worten(v), in_worten(b)),
                    (Some(v), None) => format!("seit {}", in_worten(v)),
                    (None, Some(b)) => format!("bis {}", in_worten(b)),
                    (None, None) => "noch ohne Zeit".into(),
                };
                let mut marken: Vec<Historikmarke> = z
                    .eintraege
                    .iter()
                    .flat_map(|k| self.marken_von(k, !baum.lebensdaten_aus, kal))
                    .collect();
                marken.sort_by_key(|m| m.tag);
                Historikbalken {
                    id: z.id.clone(),
                    ebene,
                    unter: z.unter.clone().filter(|u| ids.contains(u.as_str())),
                    titel,
                    artikel: eintrag.map(|e| self.kurz(e)),
                    farbe: z.farbe.clone(),
                    von: z.von,
                    bis: z.bis,
                    offen: z.von.is_some() && z.bis.is_none(),
                    zeit_text,
                    artikel_von,
                    artikel_bis,
                    marken,
                    eintraege: z.eintraege.iter().filter_map(|k| self.bezug(k)).collect(),
                    reihe: hoehe,
                    fehlt,
                    nur_spielleitung: z.sicht.as_ref().is_some_and(|s| *s != Sicht::Alle)
                        || eintrag.is_some_and(|e| e.nur_spielleitung),
                }
            })
            .collect();

        // Der Bereich der Achse: alles, was im Baum steht, mit etwas Rand.
        let laenge = kal.map_or(365, Kalender::jahreslaenge);
        let mut tage: Vec<i64> = zeilen
            .iter()
            .flat_map(|z| {
                [z.von, z.bis]
                    .into_iter()
                    .flatten()
                    .chain(z.marken.iter().flat_map(|m| [Some(m.tag), m.bis]).flatten())
            })
            .collect();
        tage.extend(gegenwart);
        let ohne_balken = tage.len() <= usize::from(gegenwart.is_some());
        let rand = if ohne_balken { LEER } else { RAND } * laenge;
        let (von, bis) = match (tage.iter().min(), tage.iter().max()) {
            (Some(a), Some(b)) => {
                // Ein eingetragener Anfang gilt; ein Balken davor bleibt trotzdem zu sehen.
                let ohne_heute = || tage.iter().filter(|t| Some(**t) != gegenwart);
                (
                    baum.anfang.map_or(a - rand, |s| ohne_heute().min().map_or(s, |t| s.min(*t))),
                    baum.ende.map_or(b + rand, |s| ohne_heute().max().map_or(s, |t| s.max(*t))),
                )
            }
            _ => (baum.anfang.unwrap_or(-rand), baum.ende.unwrap_or(rand)),
        };
        // Nur eine Seite eingetragen, und sie liegt hinter der anderen.
        let bis = if bis <= von { von + 2 * rand } else { bis };
        let jahr_text = |tag: i64| kal.and_then(|k| Some(k.jahr_in_worten(&k.datum(tag)?)));
        let (anfang_text, ende_text) = (baum.anfang.and_then(jahr_text), baum.ende.and_then(jahr_text));
        let jahre = kal.map(|k| jahresmarken(k, von, bis)).unwrap_or_default();

        Ok(Historikansicht {
            kennung: artikel.kopf.id.als_str().to_string(),
            titel: artikel.kopf.titel.clone(),
            kalender: kal
                .and_then(|k| k.kennung.as_ref())
                .and_then(|k| self.bezug(k)),
            jahreslaenge: laenge,
            roh: baum,
            zeilen,
            jahre,
            gegenwart,
            von,
            bis,
            anfang_text,
            ende_text,
        })
    }

    /// Eine neue Zeile für einen Artikel: Sie übernimmt seine Zeit.
    pub fn historikzeile(&self, artikel: &str) -> Ergebnis<Historikzeile> {
        let e = self
            .verzeichnis
            .finde_str(artikel)
            .ok_or_else(|| Fehler::ArtikelFehlt(artikel.to_string()))?;
        let (von, bis) = self.artikeltage(e);
        Ok(Historikzeile {
            id: neue_id(),
            artikel: Some(e.kennung.clone()),
            von,
            bis,
            ..Default::default()
        })
    }

    /// Speichert Zeilen, Kalender und Schalter eines Historikbaums.
    pub fn speichere_historikbaum(&self, kennung: &str, mut neu: Historikbaum) -> Ergebnis<()> {
        if let (Some(a), Some(e)) = (neu.anfang, neu.ende)
            && e < a
        {
            return Err(Fehler::Kalender("Das Ende des Zeitstrahls liegt vor seinem Anfang.".into()));
        }
        neu.start = neu.start.filter(|s| s.brauchbar());
        let mut gesehen = HashSet::new();
        neu.zeilen
            .retain(|z| !z.id.trim().is_empty() && gesehen.insert(z.id.clone()));
        for z in &mut neu.zeilen {
            z.name = z
                .name
                .as_ref()
                .map(|n| n.trim().to_string())
                .filter(|n| !n.is_empty());
            z.farbe = z
                .farbe
                .as_ref()
                .map(|f| f.trim().to_string())
                .filter(|f| !f.is_empty());
            if z.unter
                .as_ref()
                .is_some_and(|u| u == &z.id || !gesehen.contains(u))
            {
                z.unter = None;
            }
            if let (Some(v), Some(b)) = (z.von, z.bis)
                && b < v
            {
                (z.von, z.bis) = (Some(b), Some(v));
            }
            let mut doppelt = HashSet::new();
            z.eintraege.retain(|k| doppelt.insert(k.clone()));
        }
        // Ringe (A unter B unter A) lösen sich: Die spätere Zeile hängt oben.
        for i in 0..neu.zeilen.len() {
            let mut gesehen = vec![neu.zeilen[i].id.clone()];
            let mut oben = neu.zeilen[i].unter.clone();
            while let Some(o) = oben {
                if gesehen.contains(&o) {
                    neu.zeilen[i].unter = None;
                    break;
                }
                gesehen.push(o.clone());
                oben = neu
                    .zeilen
                    .iter()
                    .find(|z| z.id == o)
                    .and_then(|z| z.unter.clone());
            }
        }
        self.historik_lesen(kennung)?;
        self.aendere_artikel(kennung, |a| {
            let alt = a.kopf.historik.replace(neu.clone());
            alt.as_ref() != Some(&neu)
        })?;
        Ok(())
    }

    /// Legt einen Historikbaum unter „Historikbäume“ an, in der Kategorie
    /// der Kalender (sonst „Welt-Zeit“).
    pub fn lege_historikbaum_an(&self, titel: &str) -> Ergebnis<Kennung> {
        let (typ, unter) = self.historik_ort().ok_or_else(|| Fehler::AufbauUngueltig(format!("Es gibt keine Unter-Kategorie „{UNTER}“. Lege sie unter „Kategorien und Felder“ an.")))?;
        schreiben::lege_an_mit(
            self.verzeichnis,
            self.aufbau,
            titel,
            &typ,
            Some(&unter),
            None,
            |k| {
                k.historik = Some(Historikbaum::default());
            },
        )
    }

    /// Kategorie und Unter-Kategorie der Historikbäume, wenn es sie gibt.
    pub fn historik_ort(&self) -> Option<(String, String)> {
        let ziel = grundform(UNTER);
        self.aufbau.kategorien.iter().find_map(|k| {
            k.unter
                .iter()
                .find(|u| grundform(u) == ziel)
                .map(|u| (k.kennung.clone(), u.clone()))
        })
    }

    /// Die Kategorie, unter die „Historikbäume“ gehört: die der Kalender,
    /// sonst „Welt-Zeit“, sonst die erste.
    pub fn historik_kategorie(&self) -> Option<String> {
        self.verzeichnis
            .eintraege()
            .find(|e| e.ist_kalender)
            .map(|e| e.typ.clone())
            .or_else(|| {
                self.aufbau
                    .kategorien
                    .iter()
                    .find(|k| {
                        k.kennung == "welt-zeit" || grundform(&k.name) == grundform("Welt-Zeit")
                    })
                    .map(|k| k.kennung.clone())
            })
            .or_else(|| self.aufbau.kategorien.first().map(|k| k.kennung.clone()))
    }

    /// Gibt einem Artikel eine neue Zeit aus Tagen, in seinem eigenen
    /// Kalender und so genau, wie er sie bisher hatte (nur Jahr, Monat oder
    /// Tag). Liefert die alte Zeit, damit „Rückgängig“ sie zurückschreiben kann.
    pub fn setze_artikelzeit_aus_tagen(
        &self,
        kennung: &str,
        von: Option<i64>,
        bis: Option<i64>,
    ) -> Ergebnis<Option<Zeitraum>> {
        let e = self
            .verzeichnis
            .finde_str(kennung)
            .ok_or_else(|| Fehler::ArtikelFehlt(kennung.to_string()))?;
        let kal = self
            .kalender_von(e.kalender.as_ref(), None)
            .ok_or_else(|| {
                Fehler::Kalender(
                    "Es gibt keinen Kalender, in dem sich die Zeit schreiben ließe.".into(),
                )
            })?;
        let alt = self.verzeichnis.lies(&e.kennung)?.kopf.zeit;
        // Ohne alte Angabe gilt das Jahr, wie bei den meisten Artikeln.
        let genau = |d: Option<&Weltdatum>| d.map_or(0, genauigkeit);
        let als_datum = |tag: i64, wie: u8| -> Ergebnis<Weltdatum> {
            let d = kal.datum(tag).ok_or_else(|| {
                Fehler::Kalender("Vor dem ersten Tag dieses Kalenders gibt es kein Datum.".into())
            })?;
            Ok(match wie {
                0 => Weltdatum {
                    monat: None,
                    tag: None,
                    ..d
                },
                1 => Weltdatum { tag: None, ..d },
                _ => d,
            })
        };
        let neu = Zeitraum {
            von: von
                .map(|t| als_datum(t, genau(alt.as_ref().and_then(|z| z.von.as_ref()))))
                .transpose()?,
            bis: bis
                .map(|t| als_datum(t, genau(alt.as_ref().and_then(|z| z.bis.as_ref()))))
                .transpose()?,
            kalender: alt.as_ref().and_then(|z| z.kalender.clone()),
        };
        let neu = (neu.von.is_some() || neu.bis.is_some()).then_some(neu);
        self.setze_artikelzeit(kennung, neu)?;
        Ok(alt)
    }

    /// Liest „1205“ oder „3. Demes 788“ im Kalender eines Historikbaums zu
    /// Tagen: dem ersten und dem letzten Tag, den die Angabe meint.
    pub fn historik_tage(
        &self,
        kalender: Option<&str>,
        text: &str,
        einst: &Wikieinstellungen,
    ) -> Ergebnis<(i64, i64)> {
        let k = kalender.map(Kennung::parse).transpose()?;
        let kal = self
            .kalender_von(k.as_ref(), Some(einst))
            .or_else(|| self.kalender_von(None, Some(einst)))
            .ok_or_else(|| Fehler::Kalender("Es gibt noch keinen Kalender.".into()))?;
        let d = kal.lies(text).map_err(Fehler::Kalender)?;
        kal.pruefe(&d).map_err(Fehler::Kalender)?;
        kal.spanne(&d).map_err(Fehler::Kalender)
    }

    /// Nach dem endgültigen Löschen eines Artikels: Seine Balken behalten
    /// seinen Namen. War er geheim, bleibt es der Balken auch. Liefert die
    /// Zahl der geänderten Bäume.
    pub fn balken_ohne_artikel(&self, artikel: &crate::artikel::Artikel) -> Ergebnis<usize> {
        let weg = &artikel.kopf.id;
        let mut geaendert = 0;
        let baeume: Vec<Kennung> = self.verzeichnis.eintraege().filter(|e| e.ist_historik).map(|e| e.kennung.clone()).collect();
        for baum in baeume {
            let trifft = |h: &Historikbaum| h.zeilen.iter().any(|z| z.artikel.as_ref() == Some(weg));
            if !self.verzeichnis.lies(&baum)?.kopf.historik.as_ref().is_some_and(trifft) {
                continue;
            }
            geaendert += usize::from(self.aendere_artikel(baum.als_str(), |a| {
                let Some(h) = a.kopf.historik.as_mut() else { return false };
                for z in h.zeilen.iter_mut().filter(|z| z.artikel.as_ref() == Some(weg)) {
                    z.artikel = None;
                    z.name = Some(artikel.kopf.titel.clone());
                    if artikel.kopf.sicht != Sicht::Alle {
                        // Zwei verschiedene Freigaben: im Zweifel sieht ihn niemand.
                        z.sicht = Some(match z.sicht.take() {
                            Some(s) if s != Sicht::Alle && s != artikel.kopf.sicht => Sicht::Spielleiter,
                            _ => artikel.kopf.sicht.clone(),
                        });
                    }
                }
                true
            })?);
        }
        Ok(geaendert)
    }

    /// Schreibt die Zeit eines Artikels, etwa für „Rückgängig“.
    pub fn setze_artikelzeit(&self, kennung: &str, zeit: Option<Zeitraum>) -> Ergebnis<()> {
        self.aendere_artikel(kennung, |a| {
            let gleich = a.kopf.zeit == zeit;
            a.kopf.zeit = zeit;
            !gleich
        })?;
        Ok(())
    }
}

/// Jahresanfänge zwischen zwei Tagen. Bei sehr langen Spannen nur jedes
/// zehnte, hundertste … Jahr.
fn jahresmarken(kal: &Kalender, von: i64, bis: i64) -> Vec<Jahresmarke> {
    let laenge = kal.jahreslaenge();
    let (Some(erstes), Some(letztes)) = (
        kal.datum(von.max(kal.erster_tag().unwrap_or(von))),
        kal.datum(bis),
    ) else {
        return Vec::new();
    };
    let (a, b) = (kal.jahr_von(&erstes), kal.jahr_von(&letztes));
    let mut schritt = 1;
    while (b - a) / schritt > MARKEN {
        schritt *= 10;
    }
    let mut aus = Vec::new();
    let mut jahr = a - a.rem_euclid(schritt);
    while jahr <= b {
        let tag = kal.tageszahl_roh(jahr, 1, 1);
        if let Some(d) = kal.datum(tag).filter(|_| tag >= von - laenge) {
            aus.push(Jahresmarke {
                tag,
                jahr,
                text: kal.jahr_in_worten(&d),
            });
        }
        jahr += schritt;
        if kal.jahr_aus_index(kal.index(jahr)) != jahr {
            // Kalender ohne Jahr 0 (vor und nach der Zeitenwende).
            jahr += 1;
        }
    }
    aus
}

/// Eine neue Kennung für eine Zeile.
fn neue_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static ZAEHLER: AtomicU64 = AtomicU64::new(0);
    let n = ZAEHLER.fetch_add(1, Ordering::Relaxed);
    let zeit = jiff::Timestamp::now().as_nanosecond() as u64;
    format!("zeile-{:x}", zeit ^ (n << 48) ^ n)
}
