//! Eine Kampagne als eine Datei: hin, her und was dabei zurückbleibt. Alles erfunden.

use super::*;
use crate::bogen::Bogen;
use crate::datenordner::Datenordner;
use crate::kampagne::{Ablage, Block, Fraktion, Nennung, Platz, Quest};
use crate::unterschriften::{Blatt, Gezaehlt, Stimme};

const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "pc1" };

fn n(id: &str) -> Nennung {
    Nennung { id: id.into(), ..Default::default() }
}

fn welt() -> (tempfile::TempDir, Kampagnenordner) {
    let tmp = tempfile::tempdir().unwrap();
    let o = Kampagnenordner::neu(&Datenordner::neu(tmp.path().join("Daten"))).unwrap();
    (tmp, o)
}

fn anlegen(o: &Kampagnenordner) -> Kampagne {
    let mut k = Kampagne::neu("Honigfest");
    k.kennung = "honigfest".into();
    k.stand = "laeuft".into();
    k.eingeladen = vec![n("konto00000001")];
    let bild = o.lege_datei(&k.id, b"\x89PNG\r\n\x1a\nWappen").unwrap();
    let karte = o.lege_ablage(&k.id, "Karte.txt", b"Karte").unwrap();
    k.plaetze = vec![Platz { id: "p1".into(), konto: "konto00000001".into(), bogen: "figur00000001".into(), fraktion: "imker".into(), auftrag: "Hol den Honig.".into(), level_bis: 5, ..Default::default() }];
    k.fraktionen = vec![Fraktion { id: "imker".into(), name: "Imker".into(), wappen: bild.clone(), vertretung: vec![crate::machtapparat::Vertreter { id: "hanne".into(), bild, ..Default::default() }], artikel: "welt/artikelhonig1".into(), charaktere: vec![n("figur00000001")], ..Default::default() }];
    k.ablage = vec![
        Ablage { id: "a1".into(), name: "Karte".into(), datei: karte.clone(), frei: true, fuer: vec![n("figur00000001")], ..Default::default() },
        Ablage { id: "a2".into(), name: "Brief".into(), datei: karte.clone(), frei: true, fuer: vec![n("p1"), n("figur00000001")], ..Default::default() },
        Ablage { id: "a3".into(), name: "Aushang".into(), datei: karte, frei: true, ..Default::default() },
    ];
    k.quests = vec![Quest { id: "q1".into(), charaktere: vec![n("figur00000001")], ..Default::default() }];
    k.blaetter = vec![Blatt { id: "b1".into(), name: "Wabe".into(), antrag: "v1".into(), stimmen: vec![Stimme { id: "imker".into(), stand: "unterschrieben".into(), bogen: "figur00000001".into(), gezaehlt: vec![Gezaehlt { id: "figur00000001".into(), am: 9, ..Default::default() }], ..Default::default() }], ..Default::default() }];
    k.bloecke = vec![Block { id: "x".into(), art: "artikel".into(), ziel: "welt/artikelwabe01".into(), ..Default::default() }];
    o.speichere(None, &k, S).unwrap()
}

#[test]
fn eine_kampagne_zieht_ganz_um_und_laesst_die_menschen_zurueck() {
    let (_a, hier) = welt();
    let (_b, dort) = welt();
    let k = anlegen(&hier);
    let paket = packe(&hier, &k.id, "0.0.0").unwrap();
    for wer in ["konto00000001", "figur00000001"] {
        assert!(!String::from_utf8_lossy(&paket).contains(wer), "{wer} steht noch im Paket");
    }
    let (gelesen, dateien) = lies(&paket).unwrap();
    let schau = schau(&gelesen, &dateien, &|a| a.ends_with("artikelwabe01"), &|_| true, &[]);
    assert_eq!((schau.ohne_artikel, schau.ohne_datei, schau.schon_da.as_str()), (vec!["Imker".to_string()], 0, ""));
    assert!(schau.inhalt.contains(&("Plätze".into(), 1)) && schau.inhalt.contains(&("Porträts".into(), 1)));

    let neu = lege_an(&dort, gelesen, dateien, S).unwrap();
    assert_ne!(neu.id, k.id);
    assert_eq!((neu.stand.as_str(), neu.eingeladen.len(), neu.plaetze[0].auftrag.as_str(), neu.plaetze[0].level_bis), (VORBEREITUNG, 0, "Hol den Honig.", 5));
    assert_eq!(neu.blaetter[0].stimmen[0].stand, "unterschrieben");
    assert_ne!(neu.fraktionen[0].wappen, k.fraktionen[0].wappen);
    let inhalt = |name: &str| ablage_bytes(&dort, &neu.id, name);
    assert_eq!(inhalt(&neu.fraktionen[0].vertretung[0].bild), b"\x89PNG\r\n\x1a\nWappen");
    assert_eq!(inhalt(&neu.ablage[0].datei), b"Karte");
    assert_eq!(dort.lies(&neu.id).unwrap(), neu);
}

fn ablage_bytes(o: &Kampagnenordner, id: &Kennung, name: &str) -> Vec<u8> {
    crate::ablage::lies_bytes(&o.dateipfad(id, name).unwrap()).unwrap()
}

/// Eine leere Liste hieße „für alle“: Was nur einem galt, darf nie dazu werden.
#[test]
fn was_nur_einem_galt_ist_danach_fuer_niemanden_frei() {
    let (_a, o) = welt();
    let mut k = anlegen(&o);
    ohne_menschen(&mut k);
    let frei: Vec<_> = k.ablage.iter().map(|a| (a.name.as_str(), a.frei, a.fuer.len())).collect();
    assert_eq!(frei, [("Karte", false, 0), ("Brief", true, 1), ("Aushang", true, 0)]);
}

#[test]
fn eine_vorhandene_bleibt_unberuehrt_und_wird_genannt() {
    let (_a, o) = welt();
    let k = anlegen(&o);
    let (g, d) = lies(&packe(&o, &k.id, "0.0.0").unwrap()).unwrap();
    assert_eq!(schau(&g, &d, &|_| true, &|_| true, &[k.clone()]).schon_da, "Honigfest");
    lege_an(&o, g, d, S).unwrap();
    assert_eq!(o.lies(&k.id).unwrap(), k);
    assert_eq!(o.alle().len(), 2);
}

/// Auch eine von Hand angelegte ohne Kennung, in einer anderen Welt, auch nach
/// einem Umweg über ein zweites Paket.
#[test]
fn ein_zweites_einlesen_wird_immer_genannt() {
    let (_a, hier) = welt();
    let (_b, dort) = welt();
    let k = Kampagne { kennung: String::new(), ..anlegen(&hier) };
    let k = hier.speichere(None, &Kampagne { id: Kennung::neu(), ..k }, S).unwrap();
    let hol = |o: &Kampagnenordner, id: &Kennung| lies(&packe(o, id, "0.0.0").unwrap()).unwrap();
    let (g, d) = hol(&hier, &k.id);
    let neu = lege_an(&dort, g.clone(), d.clone(), S).unwrap();
    let nennt = |g: &Kampagne, da: &Kampagne| schau(g, &Default::default(), &|_| true, &|_| true, &[da.clone()]).schon_da;
    assert_eq!(nennt(&g, &neu), "Honigfest");
    let (zurueck, _) = hol(&dort, &neu.id);
    assert_eq!(nennt(&zurueck, &k), "Honigfest");
    assert_eq!(nennt(&zurueck, &Kampagne::neu("Anderes")), "");
}

/// Ein Text, der so heißt wie eine Beilage, bleibt, wie er ist, und nichts daran beendet die App.
#[test]
fn umbenannt_wird_nur_wo_eine_datei_steht() {
    let (_a, o) = welt();
    let (mut g, d) = lies(&packe(&o, &anlegen(&o).id, "0.0.0").unwrap()).unwrap();
    g.fraktionen[0].wappen = "Hol den Honig.".into();
    g.regeln = vec![crate::regelwerk::Eintrag { id: "rueben".into(), name: "Rüben".into(), liste: "volk".into(), artikel: "welt/artikelruebe1".into(), ..Default::default() }];
    g.voelker = vec![n("rueben"), n("fremdes")];
    g.seiten = vec![crate::bogen::Seite { id: "s".into(), art: "artikel".into(), ziel: "welt/artikelnotiz1".into(), ..Default::default() }];
    let s = schau(&g, &d, &|_| false, &|_| false, &[]);
    assert_eq!((s.ohne_artikel.len(), s.ohne_regel), (4, 1), "auch in Notizen und Regeln; eigene Völker bringt sie mit");
    richte_artikel(&mut g, &|a| Some(a.replace("welt/", "neu/")));
    assert_eq!((g.seiten[0].ziel.as_str(), g.regeln[0].artikel.as_str()), ("neu/artikelnotiz1", "neu/artikelruebe1"));
    let k = lege_an(&o, g, d, S).unwrap();
    assert_eq!((k.fraktionen[0].wappen.as_str(), k.plaetze[0].auftrag.as_str()), ("", "Hol den Honig."));
}

#[test]
fn fremdes_und_zu_neues_wird_abgelehnt() {
    let (_a, o) = welt();
    let k = anlegen(&o);
    let gut: Value = serde_json::from_slice(&packe(&o, &k.id, "0.0.0").unwrap()).unwrap();
    let mit = |f: &dyn Fn(&mut Value)| {
        let mut w = gut.clone();
        f(&mut w);
        lies(&serde_json::to_vec(&w).unwrap())
    };
    assert!(lies(b"nichts").is_err());
    assert!(lies(&serde_json::to_vec(&Bogen::neu("Tinka")).unwrap()).is_err());
    assert!(mit(&|w| w["formatversion"] = 99.into()).is_err());
    assert!(mit(&|w| w["kampagne"]["formatversion"] = 9999.into()).is_err());
    // Eine Beilage, die niemand nennt oder deren Name aus dem Ordner führt, kommt nicht mit.
    let (_, d) = mit(&|w| w["dateien"]["../../boese.exe"] = "TVo=".into()).unwrap();
    assert_eq!(d.len(), 2);
    let (g, d) = mit(&|w| {
        w["kampagne"]["fraktionen"][0]["wappen"] = "../../boese.exe".into();
        w["dateien"]["../../boese.exe"] = "TVo=".into();
    })
    .unwrap();
    assert!(!d.contains_key("../../boese.exe"));
    assert_eq!(schau(&g, &d, &|_| true, &|_| true, &[]).ohne_datei, 1);
    assert_eq!(lege_an(&o, g, d, S).unwrap().fraktionen[0].wappen, "");
}
