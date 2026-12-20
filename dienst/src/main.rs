//! `kaiserreich-dienst <Einstellungsdatei>`: startet den Vermittlungsdienst.
//! Auf dem Server startet ihn systemd und nach jedem Neustart wieder.
//! Er braucht keine Rechte: systemd gibt ihm nur seinen Datenordner.

use kaiserreich_dienst::{Einstellungen, server};

fn main() {
    let laufzeit = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Laufzeit");
    laufzeit.block_on(starte());
}

async fn starte() {
    let pfad = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/etc/kaiserreich/dienst.toml".into());
    let einstellungen = match Einstellungen::lies(std::path::Path::new(&pfad)) {
        Ok(e) => e,
        Err(f) => {
            eprintln!("Einstellungen nicht lesbar: {f}");
            std::process::exit(2);
        }
    };
    let listener = match tokio::net::TcpListener::bind(&einstellungen.adresse).await {
        Ok(l) => l,
        Err(f) => {
            eprintln!("{} lässt sich nicht öffnen: {f}", einstellungen.adresse);
            std::process::exit(3);
        }
    };
    eprintln!(
        "Kaiserreich-Dienst {} hört auf {}",
        kaiserreich_dienst::VERSION,
        einstellungen.adresse
    );
    // Beendet wird der Dienst von systemd (SIGTERM); bis dahin läuft er.
    server::laufe(listener, einstellungen, std::future::pending()).await;
}
