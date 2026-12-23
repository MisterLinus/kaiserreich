//! Die erfundene Welt der Messung steckt nur in der Testversion. Eigene Datei,
//! weil der Kern in seinen eigenen Tests sie immer dabeihat. Ohne sie läuft
//! dieser Test mit `cargo test -p kaiserreich-kern --test messwelt`.

use kaiserreich_kern::ki::kosten::Kostenbuch;
use kaiserreich_kern::ki::{messung, profile};

#[test]
fn ohne_den_schalter_fehlt_die_messwelt() {
    let tmp = tempfile::tempdir().unwrap();
    let lektor = profile::finde(None, "wiki-lektor").unwrap();
    let ergebnis = messung::vorschau(&Kostenbuch::neu(tmp.path()), tmp.path(), &lektor);
    if cfg!(feature = "messwelt") {
        assert_eq!(ergebnis.unwrap().auftraege, 5);
    } else {
        assert!(ergebnis.unwrap_err().to_string().contains("nur in der Testversion"));
        assert!(!tmp.path().join("KI-Messwelt").exists());
    }
}
