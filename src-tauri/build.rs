use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=KAISERREICH_TESTBAU");
    println!("cargo:rerun-if-env-changed=KAISERREICH_VEROEFFENTLICHEN");
    let testversion = env::var_os("CARGO_FEATURE_TESTVERSION").is_some();
    let probe = env::var_os("CARGO_FEATURE_PROBEQUELLE").is_some();
    let fertig = env::var("PROFILE").is_ok_and(|p| p == "release");
    let zwischenstand = env::var("CARGO_PKG_VERSION").is_ok_and(|v| v.contains("-test"));
    // Ein Zwischenstand von 0.5.0 ohne die Sperren öffnete die echte Welt.
    if fertig && zwischenstand && !testversion {
        panic!("Ein Zwischenstand wird nur als Testversion gebaut: npm run testversion");
    }
    // Das Skript prüft vorher, ob jede Korrektur aus 0.4.X enthalten ist.
    if fertig && testversion && env::var_os("KAISERREICH_TESTBAU").is_none() {
        panic!("Die Testversion baut nur das Skript, es prüft vorher die Korrekturen: npm run testversion");
    }
    // Es sucht auch nach Schlüsseln und Eigenem, im Code und in der fertigen Datei.
    if fertig && !testversion && !probe && env::var_os("KAISERREICH_VEROEFFENTLICHEN").is_none() {
        panic!("Die fertige App baut nur das Skript, es prüft sie vorher und nachher: npm run veroeffentlichen");
    }
    tauri_build::build()
}
