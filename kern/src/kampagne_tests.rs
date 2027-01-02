//! Kampagnen: Plätze, Sicht der Spieler, Vereinen. Alles ist erfunden.

use super::*;
use crate::bogen::Wahl;

const A: &str = "konto00000001";
const B: &str = "konto00000002";
const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "pc1" };

fn n(id: &str) -> Nennung {
    Nennung { id: id.into(), ..Default::default() }
}

fn bogen(id: &str, konto: &str, bittet: &str, am: i64) -> Bogen {
    let mut b = Bogen::neu(&format!("Figur {id}"));
    b.id = Kennung::parse(id).unwrap();
    b.besitzer = konto.into();
    b.art = "charakter".into();
    if !bittet.is_empty() {
        b.kampagnen = vec![bittet.into()];
        b.buch.insert("kampagnen".into(), Vermerk { am, ..Default::default() });
    }
    b
}

fn kampagne() -> Kampagne {
    let mut k = Kampagne::neu("Glockenjagd");
    k.id = Kennung::parse("kampagne00001").unwrap();
    k.stand = "laeuft".into();
    k.eingeladen = vec![n(A), n(B)];
    k.plaetze = ["p1", "p2"].map(|id| Platz { id: id.into(), ..Default::default() }).into();
    k
}

fn alle(l: Vec<Bogen>) -> BTreeMap<String, Bogen> {
    l.into_iter().map(|b| (b.id.to_string(), b)).collect()
}

const X: &str = "figur00000001";
const Y: &str = "figur00000002";
const Z: &str = "figur00000003";

#[test]
fn einen_platz_bekommt_genau_einer_und_der_andere_erfaehrt_es() {
    let mut k = [kampagne()];
    let mut b = alle(vec![bogen(X, A, "kampagne00001/p1", 20), bogen(Y, B, "kampagne00001/p1", 10)]);
    ordne(&mut k, &mut b, &BTreeSet::new(), 99);
    // Wer zuerst bat, bekommt ihn.
    assert_eq!(k[0].plaetze[0].bogen, Y);
    assert!(b[X].kampagnen.is_empty());
    assert_eq!((k[0].absagen[0].konto.as_str(), k[0].absagen[0].grund.as_str()), (A, "vergeben"));
    let vorher = (k.clone(), b.clone());
    ordne(&mut k, &mut b, &BTreeSet::new(), 100);
    assert_eq!((k.clone(), b.clone()), vorher, "ein zweiter Lauf ändert nichts");
    // Mit dem anderen Platz klappt es, und die Absage ist vergessen.
    b.get_mut(X).unwrap().kampagnen = vec!["kampagne00001/p2".into()];
    ordne(&mut k, &mut b, &BTreeSet::new(), 101);
    assert_eq!(k[0].plaetze[1].bogen, X);
    assert!(k[0].absagen.is_empty());
}

#[test]
fn hoechstens_ein_platz_je_spieler_nur_eingeladen_und_nie_der_baukasten() {
    let mut k = [kampagne()];
    let mut kasten = bogen(Z, A, "kampagne00001/p2", 3);
    kasten.art = "baukasten".into();
    let mut b = alle(vec![bogen(X, A, "kampagne00001/p1", 1), bogen(Y, A, "kampagne00001/p2", 2)]);
    ordne(&mut k, &mut b, &BTreeSet::new(), 9);
    assert_eq!((k[0].plaetze[0].bogen.as_str(), k[0].plaetze[1].bogen.as_str()), (X, ""));
    assert_eq!(k[0].absagen[0].grund, "schon_dabei");
    let mut b = alle(vec![kasten, bogen(Y, "konto00000009", "kampagne00001/p1", 2)]);
    ordne(&mut k, &mut b, &BTreeSet::new(), 9);
    assert!(k[0].plaetze.iter().all(|p| p.bogen.is_empty()));
    // Ein freigehaltener Platz ist für andere vergeben.
    k[0].plaetze[0].konto = B.into();
    let mut b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    ordne(&mut k, &mut b, &BTreeSet::new(), 9);
    assert_eq!(k[0].absagen.last().unwrap().grund, "vergeben");
}

#[test]
fn gehen_macht_frei_und_eine_kampagne_im_papierkorb_aendert_keinen_charakter() {
    let mut k = [kampagne()];
    let mut b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    ordne(&mut k, &mut b, &BTreeSet::new(), 9);
    let vorher = b.clone();
    ordne(&mut [], &mut b, &BTreeSet::new(), 10);
    assert_eq!(b, vorher);
    b.get_mut(X).unwrap().kampagnen.clear();
    ordne(&mut k, &mut b, &BTreeSet::new(), 11);
    assert_eq!(k[0].plaetze[0].bogen, "");
}

#[test]
fn was_nicht_freigegeben_ist_steht_nirgends() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.plaetze[1].bogen = Y.into();
    k.seiten = vec![Seite { id: "s1".into(), titel: "GEHEIMNOTIZ".into(), text: "GEHEIMNOTIZ".into(), ..Default::default() }];
    k.mappen = vec![Mappe { id: "m1".into(), titel: "GEHEIMORDNER".into(), ..Default::default() }];
    k.mit_fraktionen = true;
    let ziel = |id: &str, text: &str, sicht: &str| Ziel { id: id.into(), text: text.into(), sicht: sicht.into(), erreicht_wenn: "GEHEIMWENN".into(), ..Default::default() };
    let zu = |id: &str, sicht: &str, grund: &str| Sympathie { id: id.into(), wert: 2, grund: grund.into(), sicht: sicht.into(), spruenge: vec![Sprung { id: "g".into(), grund: "GEHEIMSPRUNG".into(), ..Default::default() }], ..Default::default() };
    k.fraktionen = vec![
        Fraktion {
            id: "imker".into(),
            name: "Imker".into(),
            sicht: "alle".into(),
            text: "GEHEIMTEXT".into(),
            notiz: "GEHEIMZETTEL".into(),
            artikel: "welt/GEHEIMARTIKEL".into(),
            artikel_sicht: "alle".into(),
            charaktere: vec![n(X)],
            ziele: vec![ziel("z1", "Honig ernten", "alle"), ziel("z2", "Nur für Imker", "zugeordnet"), ziel("z3", "GEHEIMZIEL", "")],
            sympathien: vec![zu("geheimbund", "alle", "GEHEIMGRUND"), zu("fischer", "alle", "Handel")],
            ..Default::default()
        },
        Fraktion { id: "geheimbund".into(), name: "GEHEIMBUND".into(), text_sicht: "alle".into(), text: "GEHEIMBUND".into(), ..Default::default() },
        Fraktion { id: "fischer".into(), name: "Fischer".into(), sicht: "alle".into(), ..Default::default() },
    ];
    k.bloecke = vec![
        Block { id: "b1".into(), art: "text".into(), text: "Willkommen".into(), ziel: "welt/GEHEIMZIEL".into(), ..Default::default() },
        Block { id: "b2".into(), art: "artikel".into(), titel: "GEHEIMTITEL".into(), ziel: "welt/GEHEIMARTIKEL".into(), ..Default::default() },
        Block { id: "b3".into(), art: "artikel".into(), ziel: "welt/offen".into(), ..Default::default() },
        Block { id: "b4".into(), art: "neuartig".into(), text: "GEHEIMNEU".into(), ..Default::default() },
    ];
    k.absagen = vec![Absage { id: "a".into(), konto: B.into(), grund: "vergeben".into(), am: 1, ..Default::default() }];
    // Sitzungen, Ereignisse, Quests und Dateien (0.6.9)
    let g = || "GEHEIM".to_string();
    k.kapitel = vec![Kapitel { id: "k1".into(), titel: "GEHEIMKAPITEL".into(), ..Default::default() }, Kapitel { id: "k2".into(), titel: "Am Fluss".into(), ..Default::default() }];
    let abend = |id: &str, frei: bool, text: &str| Sitzung { id: id.into(), titel: if frei { "Der Markt".into() } else { g() }, kapitel: if frei { "k2" } else { "k1" }.into(), plan: g(), protokoll: g(), zusammenfassung: text.into(), frei, charaktere: vec![n("GEHEIMGAST")], ..Default::default() };
    k.sitzungen = vec![abend("a1", true, "Ihr kamt an."), abend("a2", false, "GEHEIM")];
    k.ereignisse = vec![Ereignis { id: "e1".into(), text: g(), ..Default::default() }];
    let quest = |id: &str, titel: &str, sicht: &str| Quest {
        id: id.into(),
        titel: titel.into(),
        sicht: sicht.into(),
        charaktere: vec![n(X)],
        notiz: g(),
        belohnung: g(),
        artikel: "welt/GEHEIMARTIKEL".into(),
        schritte: vec![Schritt { id: "s1".into(), text: "Suchen".into(), ..Default::default() }, Schritt { id: "s2".into(), text: g(), geheim: true, ..Default::default() }],
        ..Default::default()
    };
    k.quests = vec![quest("q1", "Den Imker finden", "alle"), quest("q2", "Nur für X", "zugeordnet"), quest("q3", "GEHEIMQUEST", "")];
    k.ablage = vec![Ablage { id: "d1".into(), name: "Karte.pdf".into(), datei: "datei-karte0000001.pdf".into(), frei: true, ..Default::default() }, Ablage { id: "d2".into(), name: g(), datei: "datei-GEHEIM.pdf".into(), ..Default::default() }];
    let mut x = bogen(X, A, "kampagne00001/p1", 1);
    x.wahl = vec![Wahl { id: "w".into(), art: "volk".into(), name: "GEHEIMVOLK".into(), verdeckt: true, ..Default::default() }];
    let b = alle(vec![x, bogen(Y, B, "kampagne00001/p2", 1)]);
    let sieht = |a: &str| a == "welt/offen";
    let fuer = |konto: &str| sicht(&k, konto, &b, &r, &sieht);
    let (a, zweiter) = (fuer(A).unwrap(), fuer(B).unwrap());
    let text = |s: &Sicht| serde_json::to_string(s).unwrap();
    for s in [&a, &zweiter] {
        assert!(!text(s).contains("GEHEIM") && !text(s).contains("geheimbund"), "{}", text(s));
        assert!(!text(s).contains("konto0"), "kein Konto eines anderen: {}", text(s));
    }
    assert!(text(&a).contains("Nur für Imker") && !text(&zweiter).contains("Nur für Imker"));
    assert_eq!((a.absage.as_str(), zweiter.absage.as_str()), ("", "vergeben"));
    assert_eq!((a.plaetze[0].mein, a.plaetze[1].mein), (true, false));
    assert_eq!(a.bloecke.len(), 2);
    assert_eq!(a.fraktionen[0].sympathien.len(), 1);
    assert_eq!((a.quests.len(), zweiter.quests.len(), a.quests[0].schritte.len()), (2, 1, 1));
    assert_eq!((a.sitzungen.len(), a.sitzungen[0].kapitel.as_str(), a.ablage.len()), (1, "Am Fluss", 1));
    // Eingeladen, aber noch ohne Platz: davon noch nichts.
    let mut leer = k.clone();
    leer.plaetze[1].bogen.clear();
    let ohne = sicht(&leer, B, &b, &r, &sieht).unwrap();
    assert!(ohne.quests.is_empty() && ohne.sitzungen.is_empty() && ohne.ablage.is_empty() && ohne.blogs.is_empty());
    // Ausgeschaltet gibt es keine, und nicht Eingeladene sehen gar nichts.
    k.mit_fraktionen = false;
    assert!(sicht(&k, A, &b, &r, &sieht).unwrap().fraktionen.is_empty());
    assert!(sicht(&k, "konto00000009", &b, &r, &sieht).is_none());
    k.stand = VORBEREITUNG.into();
    assert!(sicht(&k, A, &b, &r, &sieht).is_none());
}

#[test]
fn zwei_geraete_pflegen_dieselbe_kampagne() {
    let tmp = tempfile::tempdir().unwrap();
    let o = Kampagnenordner::neu(&Datenordner::neu(tmp.path().join("Daten"))).unwrap();
    let start = o.speichere(None, &kampagne(), S).unwrap();
    let mut eins = start.clone();
    eins.fraktionen.push(Fraktion { id: "f1".into(), name: "Imker".into(), ..Default::default() });
    let mut zwei = start.clone();
    zwei.plaetze[1].name = "Der Bote".into();
    let am = 9_999_999_999_999;
    vermerke(Some(&start), &mut eins, S, am);
    vermerke(Some(&start), &mut zwei, Schreiber { geraet: "pc2", ..S }, am);
    let v = vereine_kampagnen(&eins, &zwei).unwrap();
    assert_eq!((v.fraktionen.len(), v.plaetze[1].name.as_str()), (1, "Der Bote"));
    assert_eq!(v.text(), vereine_kampagnen(&zwei, &eins).unwrap().text());
}

#[test]
fn platz_setzen_freigeben_und_papierkorb() {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let (o, boegen) = (Kampagnenordner::neu(&daten).unwrap(), Bogenordner::neu(&daten).unwrap());
    let mut k = kampagne();
    k.eingeladen.clear();
    k.freigaben = vec![n("krumm")];
    o.speichere(None, &k, S).unwrap();
    for (id, konto) in [(X, A), (Y, A), (Z, B)] {
        let mut b = bogen(id, konto, "", 0);
        b.faehigkeiten = vec![crate::bogen::Faehigkeit { id: "f".into(), vorlage: "krumm".into(), ..Default::default() }];
        boegen.speichere(None, &b, S).unwrap();
    }
    let id = |t: &str| Kennung::parse(t).unwrap();
    daten.setze_platz(&k.id, "p1", Some(&id(X)), false, &|_, _| true, S).unwrap();
    assert_eq!(boegen.lies(&id(X)).unwrap().kampagnen, ["kampagne00001/p1"]);
    assert!(daten.setze_platz(&k.id, "p2", Some(&id(Y)), false, &|_, _| true, S).is_err(), "kein zweiter Platz für denselben Spieler");
    assert!(!daten.ordne_plaetze(&|_, _| true, S).unwrap().kampagnen.contains("kampagne00001"));
    // Was die Kampagne freigibt, bleibt beim Charakter vermerkt.
    assert_eq!(boegen.lies(&id(X)).unwrap().freigaben[0].id, "krumm");
    // Umsetzen: Der Platz bekommt einen anderen, der erste ist wieder frei.
    daten.setze_platz(&k.id, "p1", Some(&id(Z)), false, &|_, _| true, S).unwrap();
    assert!(boegen.lies(&id(X)).unwrap().kampagnen.is_empty());
    let da = o.lies(&k.id).unwrap();
    assert!(da.eingeladen.iter().any(|e| e.id == A) && da.eingeladen.iter().any(|e| e.id == B));
    daten.setze_platz(&k.id, "p1", None, false, &|_, _| true, S).unwrap();
    assert!(boegen.lies(&id(Z)).unwrap().kampagnen.is_empty());
    assert!(!daten.ordne_plaetze(&|_, _| true, S).unwrap().etwas());
    let bild = o.lege_datei(&k.id, &[0x89, b'P', b'N', b'G', 1]).unwrap();
    assert!(o.dateipfad(&k.id, &bild).is_some() && o.dateipfad(&k.id, "../kampagne.json").is_none());
    assert!(o.lege_datei(&k.id, b"MZ").is_err());
    o.wirf_weg(&k.id).unwrap();
    assert!(o.alle().is_empty());
    assert_eq!(Papierkorb::neu(&daten.wurzel).eintraege()[0].art, Art::Kampagne);
}

#[test]
fn ein_volk_das_nicht_passt_wird_gemeldet_und_nicht_gesperrt() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    let mut b = bogen(X, A, "kampagne00001/p1", 1);
    b.wahl = vec![Wahl { id: "w".into(), art: "volk".into(), vorlage: "zwergvolk".into(), name: "Zwerg".into(), ..Default::default() }];
    assert_eq!(passt_nicht(&k, &b, &r), None);
    k.nur_voelker = true;
    k.voelker = vec![n("mensch")];
    assert!(passt_nicht(&k, &b, &r).unwrap().contains("Zwerg"));
    k.voelker.push(n("zwergvolk"));
    assert_eq!(passt_nicht(&k, &b, &r), None);
}

/// Sicherung machen, alles verlieren oder ändern, zurückspielen (0.6.8).
#[test]
fn eine_sicherung_bringt_kampagne_bilder_und_plaetze_zurueck() {
    use crate::sicherung::{Anlass, Sicherungseinstellung};
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let basis = tmp.path().join("Sicherungen");
    let regeln = Sicherungseinstellung { behalten: 30, ..Default::default() };
    let (o, boegen) = (Kampagnenordner::neu(&daten).unwrap(), Bogenordner::neu(&daten).unwrap());
    let mut k = kampagne();
    let brief = o.lege_ablage(&k.id, "brief.txt", b"Kommt an den Bach.").unwrap();
    k.sitzungen = vec![Sitzung { id: "s1".into(), nummer: 1, plan: "Der Plan".into(), ..Default::default() }];
    k.ereignisse = vec![Ereignis { id: "e1".into(), text: "Eine Spur".into(), sitzung: "s1".into(), ..Default::default() }];
    k.quests = vec![Quest { id: "q1".into(), titel: "Wache".into(), ..Default::default() }];
    k.ablage = vec![Ablage { id: "a1".into(), datei: brief.clone(), name: "Brief".into(), ..Default::default() }];
    let k = o.speichere(None, &k, S).unwrap();
    boegen.speichere(None, &bogen(X, A, "", 0), S).unwrap();
    daten.setze_platz(&k.id, "p1", Some(&Kennung::parse(X).unwrap()), false, &|_, _| true, S).unwrap();
    let bild = o.lege_datei(&k.id, &[0x89, b'P', b'N', b'G', 7]).unwrap();
    let vorher = o.lies(&k.id).unwrap().text();
    let alt = daten.sichere(&basis, Anlass::Hand, &regeln).unwrap().neu.unwrap();
    let probe = daten.probiere_sicherung(&basis, &alt.datei).unwrap();
    assert!(probe.vollstaendig && probe.medien >= 1, "{:?}", probe.abweichungen);

    // Danach kam eine zweite Kampagne, die erste ist ganz weg.
    let mut spaeter = Kampagne::neu("Kam später");
    spaeter.id = Kennung::parse("kampagne00002").unwrap();
    o.speichere(None, &spaeter, S).unwrap();
    std::fs::remove_dir_all(daten.wurzel.join(ORDNER).join(k.id.als_str())).unwrap();
    daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln).unwrap();
    assert_eq!(o.lies(&k.id).unwrap().text(), vorher);
    assert!(["Der Plan", "Eine Spur", "Wache", "Brief"].iter().all(|t| vorher.contains(t)));
    assert_eq!(std::fs::read(o.dateipfad(&k.id, &brief).unwrap()).unwrap(), b"Kommt an den Bach.");
    assert_eq!(std::fs::read(o.dateipfad(&k.id, &bild).unwrap()).unwrap(), [0x89, b'P', b'N', b'G', 7]);
    assert_eq!(boegen.lies(&Kennung::parse(X).unwrap()).unwrap().kampagnen, ["kampagne00001/p1"]);
    assert_eq!(o.alle().len(), 1, "es gilt genau der Stand der Sicherung");
}

#[test]
fn blogs_zeigen_nur_veroeffentlichtes_von_leuten_aus_der_kampagne() {
    use crate::bogen::{Beitrag, Beitragsbild};
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.plaetze[1].bogen = Y.into();
    let beitrag = |id: &str, wo: &str, am: i64| Beitrag { id: id.into(), kampagne: wo.into(), titel: format!("Titel {id}"), am, bilder: vec![Beitragsbild { id: "bild-garten000001.jpg".into(), ..Default::default() }, Beitragsbild { id: "../kampagne.json".into(), ..Default::default() }], ..Default::default() };
    let mut x = bogen(X, A, "kampagne00001/p1", 1);
    x.blog = vec![beitrag("neu", "kampagne00001", 5), beitrag("fremd", "kampagne00002", 6)];
    // Ein früherer Charakter desselben Spielers zählt zu demselben Blog.
    let mut z = bogen(Z, A, "", 1);
    z.blog = vec![beitrag("alt", "kampagne00001", 2)];
    let mut fremd = bogen("figur00000009", "konto00000009", "", 1);
    fremd.blog = vec![beitrag("eindringling", "kampagne00001", 9)];
    let mut b = alle(vec![x, z, fremd, bogen(Y, B, "kampagne00001/p2", 1)]);
    let sieht = |_: &str| true;
    let (a, c) = (sicht(&k, A, &b, &r, &sieht).unwrap(), sicht(&k, B, &b, &r, &sieht).unwrap());
    assert_eq!((a.blogs.len(), c.blogs.len()), (1, 1), "der leere Blog von B fehlt bei beiden");
    assert!(a.blogs[0].mein && !c.blogs[0].mein);
    assert_eq!(c.blogs[0].beitraege.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["neu", "alt"]);
    assert_eq!(c.blogs[0].beitraege[0].bilder, ["bild-garten000001.jpg"]);
    let text = serde_json::to_string(&c).unwrap();
    assert!(!text.contains("konto0") && !text.contains("fremd") && !text.contains("eindringling"), "{text}");
    // Ohne Platz bleiben die Beiträge und werden weiter gelesen.
    k.plaetze[0].bogen.clear();
    b.get_mut(X).unwrap().kampagnen.clear();
    assert_eq!(sicht(&k, B, &b, &r, &sieht).unwrap().blogs[0].beitraege.len(), 2);
    k.eingeladen.retain(|e| e.id != A);
    assert!(sicht(&k, B, &b, &r, &sieht).unwrap().blogs.is_empty(), "ausgeladen gehört er nicht mehr dazu");
}

#[test]
fn der_kampagnenordner_nimmt_nur_was_er_kennt() {
    assert_eq!(ablageart("a.exe", b"MZ\x90\0"), None);
    assert_eq!(ablageart("a.txt", b"MZ\x90\0"), None, "die Endung allein genügt nicht");
    assert_eq!(ablageart("a.html", b"<script>"), None);
    assert_eq!((ablageart("Notiz.MD", "Grüße".as_bytes()), ablageart("egal", b"%PDF-1.7")), (Some("md"), Some("pdf")));
    let tmp = tempfile::tempdir().unwrap();
    let o = Kampagnenordner::neu(&Datenordner::neu(tmp.path().join("Daten"))).unwrap();
    let k = o.speichere(None, &kampagne(), S).unwrap();
    assert!(o.lege_ablage(&k.id, "gross.txt", &vec![b'a'; GROESSTE_ABLAGE + 1]).is_err());
    let name = o.lege_ablage(&k.id, "Brief.txt", b"Hallo").unwrap();
    assert!(o.dateipfad(&k.id, &name).is_some() && o.unbenutzt(&k.id).unwrap() == [name.clone()]);
    assert!(o.schreibe_datei(&k.id, &name.replace(".txt", ".pdf"), b"Hallo").is_err());
    assert_eq!((stuecke(0), stuecke(1), stuecke(STUECK as i64), stuecke(STUECK as i64 + 1), stuecke(-5)), (0, 1, 1, 2, 0));
}

#[test]
fn geloeschte_ereignisse_verschwinden_nach_dreissig_tagen() {
    let tmp = tempfile::tempdir().unwrap();
    let o = Kampagnenordner::neu(&Datenordner::neu(tmp.path().join("Daten"))).unwrap();
    let mut k = kampagne();
    let jetzt = Timestamp::now().as_millisecond();
    let e = |id: &str, weg: i64| Ereignis { id: id.into(), text: id.into(), weg, ..Default::default() };
    k.ereignisse = vec![e("bleibt", 0), e("frisch", jetzt - 1000), e("lange", jetzt - 31 * 24 * 3600 * 1000)];
    let k = o.speichere(None, &k, S).unwrap();
    assert_eq!(k.ereignisse.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["bleibt", "frisch"]);
}

/// 0.6.12: Die eigenen Regeln einer Kampagne reisen nur zu denen, die einen
/// Platz haben. Verdecktes und Zeilen der Leveltabelle hinter der Grenze
/// bleiben bei der Spielleitung.
#[test]
fn eigene_regeln_reisen_nur_soweit_freigegeben() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    let zeile = |level: u32, text: &str| -> Eintrag { serde_json::from_value(serde_json::json!({ "id": format!("hb-{level}"), "liste": "stufe", "name": format!("Level {level}"), "text": text })).unwrap() };
    let mut geheim = zeile(2, "GEHEIMZEILE");
    geheim.verdeckt = true;
    geheim.id = "hb-geheim".into();
    k.regeln = vec![zeile(3, "Früh"), zeile(26, "SPÄTERESEREIGNIS"), geheim, serde_json::from_value(serde_json::json!({ "id": "zuwachs_fest", "liste": "zahl", "name": "Fest", "formel": [{ "faktor": 1 }] })).unwrap()];
    k.level_bis = 25;
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1), bogen(Y, B, "", 1)]);
    let sieht = |_: &str| true;
    k.eingeladen.push(n(B));
    let mit = sicht(&k, A, &b, &r, &sieht).unwrap();
    assert_eq!(mit.regeln.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["hb-3", "zuwachs_fest"]);
    assert_eq!(mit.level_bis, 25);
    let text = serde_json::to_string(&mit).unwrap();
    assert!(!text.contains("SPÄTERESEREIGNIS") && !text.contains("GEHEIMZEILE"));
    assert!(sicht(&k, B, &b, &r, &sieht).unwrap().regeln.is_empty(), "ohne Platz kommt nichts mit");
    // Will die Spielleitung es zeigen, kommt das Spätere mit, Verdecktes nie.
    k.spaeter_zeigen = true;
    assert_eq!(sicht(&k, A, &b, &r, &sieht).unwrap().regeln.len(), 3);
    // 0.6.13: Ohne erkennbares Level, mit einer frühen Wirkung an einer späten
    // Zeile oder einer späten an einer frühen bleibt die Zeile da.
    let vorige = k.regeln.clone();
    k.spaeter_zeigen = false;
    let ohne: Eintrag = serde_json::from_value(serde_json::json!({ "id": "hb-ende", "liste": "stufe", "name": "OHNELEVEL" })).unwrap();
    let mit_wirkung = |id: &str, ab: u32| -> Eintrag { serde_json::from_value(serde_json::json!({ "id": id, "liste": "stufe", "name": "SPÄTERESEREIGNIS", "wirkungen": [{ "ab_level": ab, "ziel": "g1", "art": "plus", "wert": 1 }] })).unwrap() };
    k.regeln = vec![zeile(3, "Früh"), ohne, mit_wirkung("hb-40", 2), mit_wirkung("hb-4", 40), mit_wirkung("hb-5", 5)];
    assert_eq!(sicht(&k, A, &b, &r, &sieht).unwrap().regeln.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), ["hb-3", "hb-5"]);
    k.regeln = vorige;

    // Ein Charakter der Kampagne rechnet mit ihren Regeln, jeder andere nach den Grundregeln.
    let mut drin = Bogen::neu("Drin");
    drin.kampagnen = vec![format!("{}/p1", k.id.als_str())];
    let schicht = |id: &str| (id == k.id.als_str()).then(|| k.regeln.clone());
    assert!(regeln_fuer(&r, &drin, &schicht).eintrag("zuwachs_fest").is_some());
    assert_eq!(regeln_fuer(&r, &Bogen::neu("Draußen"), &schicht), r);
}

/// 0.6.12: Werkzeuge reisen nur freigegeben. Verdeckte Zeilen, fremde
/// Werkzeuge und was erst später gilt, stehen beim Spieler nirgends.
#[test]
fn werkzeuge_zeigen_nur_freigegebenes() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.plaetze[1].bogen = Y.into();
    let zeile = |id: &str, name: &str, status: &str, verdeckt: bool| Werkzeugzeile {
        id: id.into(),
        name: name.into(),
        status: status.into(),
        spaeter: "GEHEIMBESCHREIBUNG".into(),
        bild: format!("datei-{id}00000000.png"),
        felder: vec![Feld { id: "Herkunft".into(), wert: "Vom Markt".into(), ..Default::default() }, Feld { id: "Notiz".into(), wert: "GEHEIMFELD".into(), verdeckt: true, ..Default::default() }],
        verdeckt,
        ..Default::default()
    };
    let werkzeug = |id: &str, art: &str, bogen: &str, sicht: &str| Werkzeug { id: id.into(), art: art.into(), name: format!("Werkzeug {id}"), bogen: bogen.into(), sicht: sicht.into(), ..Default::default() };
    k.werkzeuge = vec![
        Werkzeug { anzahl: 4, zeilen: vec![zeile("z1", "Gießkanne", "", false), zeile("z2", "GEHEIMGEGENSTAND", "", true)], ..werkzeug("w1", "faecher", X, "zugeordnet") },
        Werkzeug { zeilen: vec![zeile("s1", "Siegel der Harke", "offen", false), zeile("s2", "Siegel des Spatens", "angemeldet", false)], ..werkzeug("w2", "siegel", "", "alle") },
        werkzeug("GEHEIMWERKZEUG", "tabelle", "", ""),
        Werkzeug { verdeckt: true, ..werkzeug("GEHEIMVERDECKT", "buch", "", "alle") },
    ];
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1), bogen(Y, B, "kampagne00001/p2", 1)]);
    let sieht = |_: &str| true;
    let (a, zweiter) = (sicht(&k, A, &b, &r, &sieht).unwrap(), sicht(&k, B, &b, &r, &sieht).unwrap());
    assert_eq!(a.werkzeuge.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(), ["w1", "w2"]);
    assert_eq!(zweiter.werkzeuge.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(), ["w2"], "ein zugeordnetes Werkzeug sieht nur sein Charakter");
    assert_eq!(a.werkzeuge[0].zeilen.iter().map(|z| z.name.as_str()).collect::<Vec<_>>(), ["Gießkanne"]);
    assert_eq!(a.werkzeuge[0].zeilen[0].felder.len(), 1);
    let siegel = &a.werkzeuge[1].zeilen;
    assert_eq!((siegel[0].spaeter.as_str(), siegel[1].spaeter.as_str()), ("", "GEHEIMBESCHREIBUNG"), "die Beschreibung kommt erst mit der Anmeldung");
    let text = serde_json::to_string(&a).unwrap();
    for wort in ["GEHEIMGEGENSTAND", "GEHEIMFELD", "GEHEIMWERKZEUG", "GEHEIMVERDECKT", "datei-z200000000.png"] {
        assert!(!text.contains(wort), "{wort}");
    }
    assert_eq!(text.matches("GEHEIMBESCHREIBUNG").count(), 2, "nur beim angemeldeten Siegel und beim Gegenstand ohne Status");
    // Die Bilder der sichtbaren Zeilen reisen mit, die der verdeckten nicht.
    let dateien = a.dateien();
    assert!(dateien.contains("datei-z100000000.png") && !dateien.contains("datei-z200000000.png"), "{dateien:?}");
    // Ohne Platz kommt kein Werkzeug mit.
    k.eingeladen.push(n("konto00000009"));
    assert!(sicht(&k, "konto00000009", &b, &r, &sieht).unwrap().werkzeuge.is_empty());
}

/// 0.6.12: Auf einer Sternkarte sieht ein Spieler lesbare Sterne, stumme
/// Schemen dahinter und sonst nichts: keine Linie, kein Text und kein Bild
/// verrät, wie viele Sterne noch kommen und wo sie liegen.
#[test]
fn die_sternkarte_verraet_nichts_verborgenes() {
    let stern = |id: &str, status: &str, voraus: &[&str]| Werkzeugzeile { id: id.into(), name: format!("Stern {id}"), gruppe: format!("Ast {id}"), text: format!("Bedingung {id}"), x: 500, y: 400, status: status.into(), spaeter: format!("Weisheit {id}"), mit: voraus.iter().map(|m| m.to_string()).collect(), ..Default::default() };
    let bild = |id: &str, art: &str, gruppe: &str| Kartenbild { id: id.into(), art: art.into(), bild: format!("bild-{id}.webp"), hell: if art == "sternbild" { format!("bild-{id}-hell.webp") } else { String::new() }, gruppe: gruppe.into(), ..Default::default() };
    let mut k = Kampagne::neu("Das Honigfest");
    // a ist entfacht, b setzt a voraus (lesbar), c setzt b voraus (Schemen),
    // d setzt c voraus (unsichtbar), e ist nur für die Spielleitung.
    let mut e = stern("e", "", &[]);
    e.verdeckt = true;
    k.werkzeuge = vec![Werkzeug {
        id: "karte".into(),
        art: "sternkarte".into(),
        sicht: "alle".into(),
        bilder: vec![bild("himmel", "himmel", ""), bild("ast-b", "sternbild", "Ast b"), bild("ast-c", "sternbild", "Ast c"), bild("ast-d", "sternbild", "Ast d")],
        zeilen: vec![stern("a", "erfuellt", &[]), stern("b", "", &["a"]), stern("c", "", &["b", "e"]), stern("d", "", &["c"]), e],
        ..Default::default()
    }];
    assert_eq!(sternsicht(&k.werkzeuge[0]), BTreeMap::from([("a", "lesbar"), ("b", "lesbar"), ("c", "schemen")]));
    let w = &werkzeuge_fuer_spieler(&k, &BTreeSet::new())[0];
    assert_eq!(w.zeilen.iter().map(|z| z.id.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!((w.zeilen[0].spaeter.as_str(), w.zeilen[1].spaeter.as_str()), ("Weisheit a", ""), "erst der entfachte Stern zeigt seine Weisheit");
    assert_eq!(w.zeilen[1].text, "Bedingung b");
    // Der Schemen ist stumm, und seine Linie ins Unsichtbare fehlt.
    assert_eq!(w.zeilen[2], Werkzeugzeile { id: "c".into(), x: 500, y: 400, status: "schemen".into(), mit: vec!["b".into()], ..Default::default() });
    assert_eq!(w.bilder.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["himmel", "ast-b"], "ein Sternbild reist erst mit einem lesbaren Stern");
    let alles = serde_json::to_string(w).unwrap();
    for wort in ["Stern c", "Bedingung c", "Weisheit c", "Ast c", "Stern d", "\"d\"", "Stern e", "\"e\"", "ast-c", "ast-d"] {
        assert!(!alles.contains(wort), "{wort} steht in {alles}");
    }
    assert!(k.dateien().contains("bild-ast-d-hell.webp"), "bei der Spielleitung gehören alle Bilder zur Kampagne");
}

/// 0.6.15: Satz und Wahlwert reisen nur, wenn zu ihnen auch etwas zu sehen ist.
#[test]
fn saetze_wahlwerte_und_spalten_von_verdecktem_bleiben_hier() {
    let mut k = kampagne();
    let zeile = |id: &str, gruppe: &str, verdeckt: bool| Werkzeugzeile { id: id.into(), gruppe: gruppe.into(), verdeckt, ..Default::default() };
    let satz = |id: &str, wert: &str, verdeckt: bool| Feld { id: id.into(), wert: wert.into(), verdeckt, ..Default::default() };
    let mut angaben = zeile("a", "Offen", false);
    angaben.felder = vec![satz("Preis", "drei Äpfel", false), satz("Gift", "GEHEIM Tollkirsche", false), satz("Notiz", "GEHEIM Notiz", true)];
    let wahl = |id: &str, verdeckt: bool| Nennung { id: id.into(), verdeckt, ..Default::default() };
    k.werkzeuge = vec![Werkzeug {
        id: "w".into(),
        sicht: "alle".into(),
        zeilen: vec![angaben, zeile("b", "Zu", true)],
        gruppen: vec![satz("Offen", "Ein offener Satz", false), satz("Zu", "GEHEIM Satz", false), satz("Nirgends", "GEHEIM verwaist", false)],
        spalten: vec![wahl("Preis", false), wahl("Gift", true)],
        register: vec![Register { id: "Fälle".into(), felder: vec![Felddef { id: "Ausgang".into(), art: "auswahl".into(), wahl: vec![wahl("gut", false), wahl("GEHEIM verflucht", true)], ..Default::default() }], ..Default::default() }],
        ..Default::default()
    }];
    let w = &werkzeuge_fuer_spieler(&k, &BTreeSet::new())[0];
    let alles = serde_json::to_string(w).unwrap();
    assert!(!alles.contains("GEHEIM"), "{alles}");
    assert_eq!((w.gruppen.len(), w.gruppen[0].wert.as_str()), (1, "Ein offener Satz"));
    assert_eq!(w.zeilen[0].felder.len(), 1);
    assert_eq!(w.register[0].felder[0].wahl.len(), 1);
}

/// 0.6.12: Eine Datei der Ablage lässt sich für einzelne Charaktere freigeben.
/// Wer nicht gemeint ist, bekommt weder den Namen noch die Datei.
#[test]
fn dateien_nur_fuer_bestimmte_spieler() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.plaetze[1].bogen = Y.into();
    k.ablage = vec![
        Ablage { id: "d1".into(), name: "Tafel für eine".into(), datei: "datei-eins.png".into(), frei: true, fuer: vec![n(X)], ..Default::default() },
        Ablage { id: "d2".into(), name: "Tafel für alle".into(), datei: "datei-zwei.png".into(), frei: true, ..Default::default() },
    ];
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1), bogen(Y, B, "kampagne00001/p2", 1)]);
    let namen = |konto: &str| sicht(&k, konto, &b, &r, &|_| true).map(|s| s.ablage.iter().map(|d| d.name.clone()).collect::<Vec<_>>()).unwrap_or_default();
    assert_eq!(namen(A), ["Tafel für eine", "Tafel für alle"]);
    assert_eq!(namen(B), ["Tafel für alle"]);
    assert!(!sicht(&k, B, &b, &r, &|_| true).unwrap().dateien().contains("datei-eins.png"), "auch die Datei reist nicht");
}

/// 0.6.12, nach dem Gegenlesen: Eigene Regeln reisen so gefiltert wie die
/// Grundregeln, und ein Siegel ohne Stand hält seine Beschreibung zurück.
#[test]
fn eigene_regeln_und_siegel_verraten_nichts_im_inneren() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.regeln = serde_json::from_str(
        r#"[
      { "id": "hb-2", "liste": "stufe", "name": "Level 2", "gegenlesen": true, "offen": ["PFLEGENOTIZ"], "artikel": "welt/GEHEIMARTIKEL", "pruefmarke": "RESTFELD",
        "wirkungen": [{ "ab_level": 2, "ziel": "g1", "art": "plus", "wert": 1 }, { "ab_level": 2, "ziel": "g2", "art": "plus", "wert": 7, "verdeckt": true }] },
      { "id": "hb-geheim", "liste": "stufe", "name": "GEHEIMZEILE", "verdeckt": true }
    ]"#,
    )
    .unwrap();
    k.werkzeuge = vec![Werkzeug { id: "brief".into(), art: "siegel".into(), sicht: "alle".into(), zeilen: vec![Werkzeugzeile { id: "s1".into(), name: "Erstes Siegel".into(), spaeter: "GEHEIMBESCHREIBUNG".into(), ..Default::default() }, Werkzeugzeile { id: "s2".into(), name: "Zweites".into(), status: "angemeldet".into(), spaeter: "Darf man lesen".into(), ..Default::default() }], ..Default::default() }];
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    let s = sicht(&k, A, &b, &r, &|_| false).unwrap();
    let alles = serde_json::to_string(&s).unwrap();
    for wort in ["PFLEGENOTIZ", "GEHEIMARTIKEL", "RESTFELD", "GEHEIMZEILE", "GEHEIMBESCHREIBUNG", "gegenlesen"] {
        assert!(!alles.contains(wort), "{wort} reist mit: {alles}");
    }
    assert_eq!(s.regeln.len(), 1);
    assert_eq!(s.regeln[0].wirkungen.len(), 1, "die verdeckte Wirkung bleibt bei der Spielleitung");
    assert!(alles.contains("Darf man lesen"));
}

/// 0.6.18, nach dem Gegenlesen: Auch die Kennung einer Grundregel, die ein
/// Spieler nicht kennt, reist nicht, weder als Ausschluss noch weil die
/// Kampagne sie herausnimmt. Ein Zugang ohne Inhalt nennt auch keinen Titel.
#[test]
fn unbekannte_grundregeln_und_leere_zugaenge_bleiben_ungenannt() {
    let mut r = crate::regelwerk::tests::garten();
    r.eintraege.extend(
        serde_json::from_str::<Vec<Eintrag>>(r#"[{ "id": "kampfkunst-geheimgriff", "liste": "kampfkunst", "name": "X", "verdeckt": true }, { "id": "zauber-geheimlicht", "liste": "zauber", "name": "Y" }, { "id": "kampfkunst-offen", "liste": "kampfkunst", "name": "Z" }]"#).unwrap(),
    );
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.regeln = serde_json::from_str(
        r#"[
      { "id": "eigene", "liste": "kampfkunst", "name": "Eigene", "schliesst_aus": ["kampfkunst-geheimgriff", "zauber-geheimlicht", "kampfkunst-offen", "liste:schild"] },
      { "id": "kampfkunst-geheimgriff", "liste": "entfaellt", "name": "GEHEIMGRUND" },
      { "id": "probe_hoechstens", "liste": "entfaellt", "name": "Kein Höchstwert" }
    ]"#,
    )
    .unwrap();
    let tor = |art: &str| Tor { id: art.into(), art: art.into(), titel: format!("TITEL {art}"), ..Default::default() };
    k.start = Startseite { an: true, tore: vec![tor("tage"), tor("auftrag"), tor("unterschriften")], ..Default::default() };
    k.eingeladen.push(n(B));
    let mut b = alle(vec![bogen(X, A, "kampagne00001/p1", 1), bogen(Y, B, "", 1)]);
    let s = sicht(&k, A, &b, &r, &|_| true).unwrap();
    assert_eq!(s.regeln.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["eigene", "probe_hoechstens"]);
    assert_eq!(s.regeln[0].schliesst_aus, ["kampfkunst-offen", "liste:schild"]);
    assert!(!serde_json::to_string(&s).unwrap().contains("geheim"));
    assert_eq!(s.start.tore.iter().map(|t| t.art.as_str()).collect::<Vec<_>>(), ["auftrag", "unterschriften"], "ohne Tage kein Zugang dorthin");
    assert!(sicht(&k, B, &b, &r, &|_| true).unwrap().start.tore.is_empty(), "ohne Platz führt keiner irgendwohin");
    // Hat sein Charakter den Zauber, kennt er ihn.
    b.get_mut(X).unwrap().wahl.push(serde_json::from_str(r#"{ "id": "w", "art": "zauber", "vorlage": "zauber-geheimlicht" }"#).unwrap());
    assert_eq!(sicht(&k, A, &b, &r, &|_| true).unwrap().regeln[0].schliesst_aus.len(), 3);
}

/// 0.6.14: Grenzen, Blatt und Fraktion eines Platzes. Das Blatt sieht nur, wer
/// dort sitzt, und wer dort sitzt, gehört zur Fraktion.
#[test]
fn ein_platz_bringt_sein_blatt_seine_fraktion_und_seine_grenzen_mit() {
    let mut k = kampagne();
    k.mit_fraktionen = true;
    k.eingeladen.push(n("konto00000003"));
    k.fraktionen = vec![
        Fraktion { id: "imker".into(), name: "Imker".into(), sicht: "zugeordnet".into(), vertreter: "Hanne".into(), portraet: "bild-portraet00001.png".into(), portraet_sicht: "alle".into(), ..Default::default() },
        Fraktion { id: "maulwurf".into(), name: "GEHEIMBUND".into(), ..Default::default() },
    ];
    k.plaetze[0] = Platz { id: "p1".into(), bogen: X.into(), fraktion: "imker".into(), auftrag: "BLATT FUER P1".into(), level_bis: 3, ..Default::default() };
    k.plaetze[1] = Platz { id: "p2".into(), fraktion: "maulwurf".into(), auftrag: "BLATT FUER P2".into(), level_bis: 7, ..Default::default() };
    k.ablage = vec![Ablage { id: "d1".into(), name: "Brief an P1".into(), datei: "datei-brief0000001.pdf".into(), frei: true, fuer: vec![n("p1")], ..Default::default() }];
    k.start = Startseite { an: true, tage: vec![Tag { id: "t1".into(), name: "Morgen".into(), verdeckt: true, ..Default::default() }, Tag { id: "t2".into(), name: "Mittag".into(), ..Default::default() }], ..Default::default() };
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    let r = crate::regelwerk::tests::garten();
    let text = |k: &Kampagne, konto: &str| serde_json::to_string(&sicht(k, konto, &b, &r, &|_| true).unwrap()).unwrap();
    let (a, c) = (text(&k, A), text(&k, "konto00000003"));
    assert!(a.contains("BLATT FUER P1") && a.contains("Imker") && a.contains("Brief an P1") && a.contains("bild-portraet00001.png") && a.contains("Mittag"));
    assert!(!a.contains("Hanne"), "der Name ist einzeln freigegeben");
    for wort in ["BLATT", "Imker", "GEHEIMBUND", "maulwurf", "Brief an P1", "bild-portraet00001.png"] {
        assert!(!c.contains(wort), "{wort} steht beim Fremden");
    }
    assert!(!a.contains("BLATT FUER P2") && !a.contains("GEHEIMBUND") && !a.contains("Morgen"));
    // Wechselt der Charakter den Platz, wechselt der Brief mit.
    k.plaetze[0].bogen.clear();
    k.plaetze[1].bogen = X.into();
    assert!(!text(&k, A).contains("Brief an P1"));
}

#[test]
fn die_grenzen_eines_platzes_werden_gemeldet_und_sperren_nicht() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    let mut b = bogen(X, A, "kampagne00001/p1", 1);
    b.aufstiege = (1..=4).map(|l| serde_json::from_value(serde_json::json!({ "id": format!("stufe-{l}"), "level": l })).unwrap()).collect();
    b.wahl = vec![Wahl { id: "w".into(), art: "volk".into(), vorlage: "volk-gnom".into(), name: "Gnom".into(), ..Default::default() }];
    assert_eq!(passt_nicht(&k, &b, &r), None);
    k.plaetze[0].level_bis = 4;
    assert_eq!(passt_nicht(&k, &b, &r), None, "genau erreicht ist erlaubt");
    k.plaetze[0].level_bis = 3;
    let satz = passt_nicht(&k, &b, &r).unwrap();
    assert!(satz.contains("Level 4") && satz.contains("Level 3"), "{satz}");
    // Die Auswahl des Platzes geht vor der der Kampagne.
    k.plaetze[0] = Platz { id: "p1".into(), bogen: X.into(), eigene_voelker: true, voelker: vec![n("volk-gnom")], ..Default::default() };
    k.nur_voelker = true;
    k.voelker = vec![n("volk-anderes")];
    assert_eq!(passt_nicht(&k, &b, &r), None);
    k.plaetze[0].voelker = vec![n("volk-anderes")];
    assert!(passt_nicht(&k, &b, &r).unwrap().contains("auf diesem Platz"));
    // Und sie hindert niemanden am Platz.
    let mut l = [k];
    let mut boegen = alle(vec![b]);
    ordne(&mut l, &mut boegen, &BTreeSet::new(), 9);
    assert_eq!(l[0].plaetze[0].bogen, X);
}

/// 0.6.17: Ein Zugang reist nur, wenn der Spieler sehen darf, wohin er führt.
#[test]
fn ein_zugang_reist_nur_mit_seinem_ziel() {
    let mut k = kampagne();
    k.eingeladen.push(n("konto00000003"));
    k.plaetze[0] = Platz { id: "p1".into(), bogen: X.into(), ..Default::default() };
    let werkzeug = |id: &str, sicht: &str| Werkzeug { id: id.into(), art: "siegel".into(), name: id.into(), sicht: sicht.into(), ..Default::default() };
    k.werkzeuge = vec![werkzeug("offenes", "alle"), werkzeug("heimliches", "")];
    let tor = |art: &str, ziel: &str, titel: &str| Tor { id: titel.to_lowercase(), art: art.into(), ziel: ziel.into(), titel: titel.into(), x: 300, y: 400, bild: format!("bild-{}00000001.png", titel.to_lowercase()), ..Default::default() };
    k.start = Startseite {
        an: true,
        bild: "bild-szene0000001.png".into(),
        tore: vec![tor("werkzeug", "offenes", "LEHRE"), tor("werkzeug", "heimliches", "SCHATTEN"), tor("werkzeug", "fort", "FORT"), tor("bogen", "", "BLATT"), tor("sitzungen", "", "RUECKBLICK"), tor("dateien", "", "KISTE"), tor("quests", "", "AUFGABE")],
        ..Default::default()
    };
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    let r = crate::regelwerk::tests::garten();
    let s = sicht(&k, A, &b, &r, &|_| true).unwrap();
    assert_eq!(s.start.tore.iter().map(|t| t.titel.as_str()).collect::<Vec<_>>(), ["LEHRE", "BLATT"]);
    assert_eq!((s.start.tore[0].x, s.start.tore[0].y), (300, 400));
    assert!(s.dateien().contains("bild-szene0000001.png") && !s.dateien().contains("bild-schatten00000001.png"));
    assert!(k.dateien().contains("bild-szene0000001.png"));
    let fremd = serde_json::to_string(&sicht(&k, "konto00000003", &b, &r, &|_| true).unwrap()).unwrap();
    for wort in ["LEHRE", "SCHATTEN", "BLATT", "RUECKBLICK", "KISTE", "AUFGABE"] {
        assert!(!fremd.contains(wort), "{wort} steht bei jemandem ohne Platz");
    }
}

/// Füllt alles, was seit 0.6.19 nur die Spielleitung sieht, mit `GEHEIM`.
fn mit_machtapparat() -> Kampagne {
    let mut k = kampagne();
    k.mit_fraktionen = true;
    k.heute = "GEHEIM Tag".into();
    k.termine = vec![Termin { id: "geheimtermin".into(), datum: "GEHEIM".into(), titel: "GEHEIM".into(), ..Default::default() }];
    k.figuren = vec![Vertreter { id: "wanderer".into(), kennung: "geheim-w".into(), name: "GEHEIMER Wanderer".into(), rolle: "GEHEIM".into(), volk: "GEHEIM".into(), notiz: "GEHEIM".into(), bild: "bild-geheim000001.png".into(), artikel: "welt/geheim".into(), name_sicht: "zugeordnet".into(), ..Default::default() }];
    k.gegner = vec![serde_json::from_value(serde_json::json!({ "id": "geheimgegner", "name": "GEHEIM", "bild": "bild-geheim000002.png", "vertreter": "wanderer", "leben": 4711, "passiv": "GEHEIM",
        "passivwerte": [{ "id": "a", "name": "GEHEIM", "zahl": 3 }], "aktionen": [{ "id": "b", "slot": 1, "name": "GEHEIM", "text": "GEHEIM", "schaden": "GEHEIM" }], "stuecke": [{ "id": "c", "name": "GEHEIM", "leben": 3 }] })).unwrap()];
    let zeile = |f: &str| serde_json::json!([{ "id": format!("geheim-{f}"), "text": "GEHEIM", "name": "GEHEIM", "titel": "GEHEIM", "woher": "GEHEIM", "notiz": "GEHEIM", "folge": "GEHEIM", "beginn": "GEHEIM", "schritte": [{ "id": "geheim-s", "text": "GEHEIM" }] }]);
    k.fraktionen = vec![serde_json::from_value(serde_json::json!({ "id": "imker", "name": "Imker", "sicht": "alle", "kurzlage": "GEHEIM", "wissen": zeile("w"), "ressourcen": zeile("r"), "plaene": zeile("p"),
        "vertretung": [{ "id": "hanne", "kennung": "geheim-h", "name": "GEHEIME Hanne", "rolle": "GEHEIM", "volk": "GEHEIM", "notiz": "GEHEIM", "bild": "bild-geheim000003.png", "artikel": "welt/geheim" }] })).unwrap()];
    k.plaetze[0].bogen = X.into();
    k
}

/// Kriterien 6, 7, 11 und 18.
#[test]
fn vom_machtapparat_und_verdeckten_figuren_erfaehrt_ein_spieler_nichts() {
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    let r = crate::regelwerk::tests::garten();
    let schau = |k: &Kampagne| {
        let s = sicht(k, A, &b, &r, &|_| true).unwrap();
        (serde_json::to_string(&s).unwrap(), s)
    };
    let mut k = mit_machtapparat();
    let (text, s) = schau(&k);
    assert!(!text.to_lowercase().contains("geheim") && !text.contains("4711") && !text.contains("hanne") && !text.contains("wanderer"), "{text}");
    assert!(s.dateien().is_empty() && s.figuren.is_empty() && s.fraktionen[0].vertretung.is_empty());
    // Nur das Gesicht: Name, Rolle und Artikel fehlen, auch wenn die Rolle schon frei ist.
    let h = &mut k.fraktionen[0].vertretung[0];
    (h.bild, h.bild_sicht, h.rolle_sicht) = ("bild-gesicht00001.png".into(), "alle".into(), "alle".into());
    let (text, s) = schau(&k);
    assert!(!text.to_lowercase().contains("geheim") && s.dateien().len() == 1, "{text}");
    assert_eq!((s.fraktionen[0].portraet.as_str(), s.fraktionen[0].vertreter.as_str()), ("bild-gesicht00001.png", ""));
    // Nur der Name: Das Bild kommt nicht einmal als Datei.
    let h = &mut k.fraktionen[0].vertretung[0];
    (h.name, h.name_sicht, h.bild_sicht, h.rolle_sicht) = ("Hanne".into(), "alle".into(), String::new(), String::new());
    h.artikel.clear();
    let (text, s) = schau(&k);
    assert!(!text.to_lowercase().contains("geheim") && !text.contains("bild-gesicht") && s.dateien().is_empty(), "{text}");
    assert_eq!(s.fraktionen[0].vertretung, [Figurensicht { id: "hanne".into(), name: "Hanne".into(), ..Default::default() }]);
    // Eine Figur ohne Fraktion erst, wenn alle sie sehen dürfen.
    let w = &mut k.figuren[0];
    (w.name, w.name_sicht) = ("Wanderer".into(), "alle".into());
    w.artikel.clear();
    let (text, s) = schau(&k);
    assert_eq!(s.figuren.len(), 1);
    assert!(!text.to_lowercase().contains("geheim"), "{text}");
}

/// Kriterium 8: Aus dem einen Vertreter wird der erste einer Liste, mit
/// derselben Sichtbarkeit, und auf jedem Gerät derselbe.
#[test]
fn der_fruehere_vertreter_bleibt_mit_seiner_freigabe() {
    let mut alt = kampagne();
    alt.mit_fraktionen = true;
    alt.plaetze[0].bogen = X.into();
    alt.fraktionen = vec![Fraktion { id: "imker".into(), sicht: "alle".into(), vertreter: "Hanne".into(), vertreter_sicht: "zugeordnet".into(), portraet: "bild-portraet00001.png".into(), portraet_sicht: "alle".into(), ..Default::default() }];
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    let r = crate::regelwerk::tests::garten();
    let vorher = sicht(&alt, A, &b, &r, &|_| true);
    let neu = Kampagne::aus_bytes(alt.text().as_bytes(), std::path::Path::new("x")).unwrap();
    let f = &neu.fraktionen[0];
    assert!(f.vertreter.is_empty() && f.portraet.is_empty() && f.vertretung.len() == 1);
    let v = &f.vertretung[0];
    assert_eq!((v.name.as_str(), v.name_sicht.as_str(), v.bild.as_str(), v.bild_sicht.as_str()), ("Hanne", "zugeordnet", "bild-portraet00001.png", "alle"));
    assert_eq!(sicht(&neu, A, &b, &r, &|_| true), vorher);
    assert!(neu.dateien().contains("bild-portraet00001.png"));
    // Noch einmal gelesen ändert sich nichts, und wer ihn löscht, bekommt ihn nicht zurück.
    assert_eq!(Kampagne::aus_bytes(neu.text().as_bytes(), std::path::Path::new("x")).unwrap(), neu);
    let mut ohne = neu.clone();
    ohne.fraktionen[0].vertretung.clear();
    vermerke(Some(&neu), &mut ohne, S, 50);
    let vereint = vereine(&ohne, &neu).unwrap();
    assert!(vereint.fraktionen[0].vertretung.is_empty());
}

/// Kriterium 14: Die Sicherung einer Kampagne nimmt auch das Neue mit.
#[test]
fn das_neue_reist_im_paket_und_zwischen_geraeten() {
    let k = mit_machtapparat();
    let wieder = Kampagne::aus_bytes(k.text().as_bytes(), std::path::Path::new("x")).unwrap();
    assert_eq!(wieder, k);
    assert_eq!(k.dateien().len(), 3);
    // Zwei Geräte haken im selben Plan Verschiedenes ab.
    let mut grund = k.clone();
    grund.fraktionen[0].plaene[0].schritte = ["s1", "s2"].map(|id| crate::machtapparat::Planschritt { id: id.into(), ..Default::default() }).into();
    let (mut eins, mut zwei) = (grund.clone(), grund.clone());
    eins.fraktionen[0].plaene[0].schritte[0].fertig = true;
    zwei.fraktionen[0].plaene[0].schritte[1].fertig = true;
    vermerke(Some(&grund), &mut eins, S, 10);
    vermerke(Some(&grund), &mut zwei, Schreiber { geraet: "pc2", ..S }, 11);
    let beide = vereine(&eins, &zwei).unwrap();
    assert!(beide.fraktionen[0].plaene[0].schritte.iter().all(|s| s.fertig));
}

/// 0.6.19, nach dem Gegenlesen: Ein Volk, das niemand frei wählen kann, steht
/// weder bei den erlaubten Völkern noch an einem freien Platz.
#[test]
fn ein_nicht_waehlbares_volk_bleibt_unerwaehnt() {
    let mut r = crate::regelwerk::tests::garten();
    r.eintraege.push(Eintrag { id: "volk-x".into(), liste: "volk".into(), name: "Schatten".into(), nicht_waehlbar: true, ..Default::default() });
    let mut k = kampagne();
    k.nur_voelker = true;
    k.voelker = vec![n("volk-x"), n("v1")];
    for p in &mut k.plaetze {
        (p.eigene_voelker, p.voelker) = (true, vec![n("volk-x")]);
    }
    let da = |konto: &str| serde_json::to_string(&sicht(&k, konto, &BTreeMap::new(), &r, &|_| true)).unwrap();
    assert!(da(A).contains("\"v1\"") && !da(A).contains("volk-x"), "LECK");
}

/// 0.6.20, nach dem Gegenlesen: Was in den eigenen Regeln einer Kampagne nur
/// zu einem Volk gehört, das niemand wählen kann, reist nicht. Gehört es auch
/// zu einem anderen, reist es ohne diese Kennung.
#[test]
fn eigene_regeln_nennen_kein_unbekanntes_volk() {
    let mut r = crate::regelwerk::tests::garten();
    r.eintraege.extend(serde_json::from_str::<Vec<Eintrag>>(r#"[{ "id": "volk-x", "liste": "volk", "name": "Schatten", "nicht_waehlbar": true }, { "id": "schattenkunst", "liste": "kampfkunst", "name": "Kunst", "bezug": ["volk-x"] }]"#).unwrap());
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.regeln = serde_json::from_str(
        r#"[
      { "id": "nur-x", "liste": "kampfkunst", "name": "GEHEIMKUNST", "bezug": ["volk-x"] },
      { "id": "beide", "liste": "kampfkunst", "name": "Beide", "bezug": ["volk-x", "v1"], "schliesst_aus": ["schattenkunst"] },
      { "id": "schattenkunst", "liste": "entfaellt", "name": "Weg" }
    ]"#,
    )
    .unwrap();
    let mut b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    let s = sicht(&k, A, &b, &r, &|_| true).unwrap();
    assert_eq!(s.regeln.iter().map(|e| (e.id.as_str(), e.bezug.len(), e.schliesst_aus.len())).collect::<Vec<_>>(), [("beide", 1, 0)]);
    let alles = serde_json::to_string(&s).unwrap();
    assert!(!alles.contains("volk-x") && !alles.contains("GEHEIMKUNST") && !alles.contains("schattenkunst"), "LECK: {alles}");
    // Wer zu dem Volk gehört, kennt es.
    b.get_mut(X).unwrap().wahl.push(serde_json::from_str(r#"{ "id": "w", "art": "volk", "vorlage": "volk-x" }"#).unwrap());
    assert_eq!(sicht(&k, A, &b, &r, &|_| true).unwrap().regeln.len(), 3);
}

/// 0.6.21, nach dem Gegenlesen: Was ein verdecktes Volk mitbringt, reist nicht
/// mit. Bringt ein Volk der Kampagne etwas aus den Grundregeln, kommt es an.
#[test]
fn mitgebrachtes_reist_nur_mit_einem_bekannten_volk() {
    let mut r = crate::regelwerk::tests::garten();
    r.eintraege.push(serde_json::from_str(r#"{ "id": "weg-grund", "liste": "eigenschaft", "name": "Grundweg", "nicht_waehlbar": true }"#).unwrap());
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    let volk = |weg: &str, verdeckt: bool| serde_json::from_value::<Eintrag>(serde_json::json!({ "id": "v1", "liste": "volk", "name": "Wurzelvolk", "verdeckt": verdeckt, "bedingt": [{ "bei": "immer", "wirkungen": [{ "ziel": format!("bringt:{weg}"), "art": "hat" }] }] })).unwrap();
    let weg: Eintrag = serde_json::from_str(r#"{ "id": "weg-x", "liste": "eigenschaft", "name": "GEHEIMWEG", "nicht_waehlbar": true }"#).unwrap();
    let mut b = alle(vec![bogen(X, A, "kampagne00001/p1", 1)]);
    b.get_mut(X).unwrap().wahl = serde_json::from_str(r#"[{ "id": "w", "art": "volk", "vorlage": "v1" }]"#).unwrap();
    let da = |k: &Kampagne| sicht(k, A, &b, &r, &|_| true).unwrap();
    k.regeln = vec![volk("weg-x", true), weg.clone()];
    assert!(!serde_json::to_string(&da(&k)).unwrap().contains("GEHEIMWEG"), "LECK");
    k.regeln = vec![volk("weg-x", false), weg];
    assert_eq!(da(&k).regeln.len(), 2);
    k.regeln = vec![volk("weg-grund", false)];
    let seine: Vec<Bogen> = b.values().cloned().collect();
    assert_eq!(bringt_mit(&da(&k), &r, &seine), ["weg-grund"]);
}

/// 0.6.23: Ein freigegebener Ordner zeigt alles darin, nur nicht
/// Zurückgehaltenes. Namen, die nicht frei sind, reisen nirgends mit.
#[test]
fn ein_ordner_gibt_alles_darin_frei_und_verraet_sonst_nichts() {
    let r = crate::regelwerk::tests::garten();
    let mut k = kampagne();
    k.plaetze[0].bogen = X.into();
    k.plaetze[1].bogen = Y.into();
    let ordner = |id: &str, im: &str, name: &str, frei: bool| Dateiordner { id: id.into(), im: im.into(), name: name.into(), frei, fuer: if frei { vec![n(X)] } else { vec![] }, ..Default::default() };
    k.dateiordner = vec![ordner("o1", "", "GEHEIMFACH", false), ordner("o2", "o1", "Post", true), ordner("o3", "o2", "Alte Post", false)];
    let datei = |id: &str, im: &str, name: &str| Ablage { id: id.into(), im: im.into(), name: name.into(), datei: format!("datei-{id}.png"), ..Default::default() };
    k.ablage = vec![datei("d1", "o3", "Brief"), Ablage { zurueck: true, frei: true, ..datei("d2", "o2", "GEHEIMBRIEF") }, Ablage { frei: true, ..datei("d3", "o1", "Aushang") }];
    let b = alle(vec![bogen(X, A, "kampagne00001/p1", 1), bogen(Y, B, "kampagne00001/p2", 1)]);
    let s = |k: &Kampagne, konto: &str| sicht(k, konto, &b, &r, &|_| true).unwrap();
    let a = s(&k, A);
    assert_eq!(a.ablage.iter().map(|d| (d.name.as_str(), d.im.as_str(), d.ordner.as_str(), d.nur_hier)).collect::<Vec<_>>(), [("Brief", "o3", "Post / Alte Post", true), ("Aushang", "", "", false)]);
    assert_eq!(a.dateiordner.iter().map(|o| (o.name.as_str(), o.im.as_str())).collect::<Vec<_>>(), [("Alte Post", "o2"), ("Post", "")]);
    assert!(!serde_json::to_string(&a).unwrap().contains("GEHEIM"));
    let y = s(&k, B);
    assert_eq!((y.ablage.len(), y.dateiordner.len()), (1, 0));
    // Später Dazugelegtes ist gleich dabei, nach dem Zurücknehmen ist alles weg.
    k.ablage.push(datei("d4", "o2", "Zweiter Brief"));
    assert_eq!(s(&k, A).ablage.len(), 3);
    k.dateiordner[1].frei = false;
    assert_eq!((s(&k, A).ablage.len(), s(&k, A).dateiordner.len()), (1, 0));
}

/// 0.6.28: Ein Tagebuch reist nur zu dem, dem es gehört, auch wenn „Alle
/// in der Kampagne“ gewählt ist. Ohne Besitzer führt jeder sein eigenes.
#[test]
fn ein_tagebuch_bekommt_nur_sein_besitzer() {
    let w = |id: &str, bogen: &str, aussehen: &str| Werkzeug { id: id.into(), art: "buch".into(), sicht: "alle".into(), bogen: bogen.into(), aussehen: aussehen.into(), ..Default::default() };
    let k = Kampagne { werkzeuge: vec![w("eigen", "b1", "tagebuch"), w("jeder", "", "tagebuch"), w("schlicht", "b1", "")], ..Kampagne::neu("Gartenfest") };
    let ids = |b: &str| werkzeuge_fuer_spieler(&k, &BTreeSet::from([b])).into_iter().map(|w| w.id).collect::<Vec<_>>();
    assert_eq!(ids("b1"), ["eigen", "jeder", "schlicht"]);
    assert_eq!(ids("b2"), ["jeder", "schlicht"]);
}
