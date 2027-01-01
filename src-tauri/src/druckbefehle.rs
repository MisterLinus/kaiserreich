//! Ein Charakterbogen als PDF (0.6.26). Das Blatt baut die Oberfläche, hier
//! druckt es die WebView in den Speicher. Auf die Platte kommt erst die fertige
//! Datei: Wer abbricht oder wem der Strom ausfällt, behält keine halbe.

use std::time::Duration;

use kaiserreich_kern::dateiname::dateiname;
use kaiserreich_kern::{Fehler, ablage};
use tauri::{Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: format!("Die PDF ließ sich nicht anlegen ({grund}).") }
}

/// Fragt, wohin, und legt die PDF dort ab. `false`, wenn jemand abbricht.
#[tauri::command]
pub(crate) async fn bogen_als_pdf(fenster: WebviewWindow, name: String) -> Result<bool, Fehler> {
    let lauf = move || {
        let wahl = fenster.app_handle().dialog().file().set_title("Bogen als PDF speichern").set_file_name(format!("{}.pdf", dateiname(&name))).add_filter("PDF", &["pdf"]).blocking_save_file();
        let Some(ziel) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(false) };
        let inhalt = drucke(&fenster)?;
        if !inhalt.starts_with(b"%PDF") {
            return Err(kaputt("sie blieb leer"));
        }
        ablage::schreibe_atomar(&ziel, &inhalt)?;
        Ok(true)
    };
    tauri::async_runtime::spawn_blocking(lauf).await.map_err(|_| kaputt("abgestürzt"))?
}

#[cfg(windows)]
fn drucke(fenster: &WebviewWindow) -> Result<Vec<u8>, Fehler> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_16, ICoreWebView2Environment6};
    use webview2_com::PrintToPdfStreamCompletedHandler;
    use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
    use windows::core::Interface;

    fn lies(s: &IStream) -> windows::core::Result<Vec<u8>> {
        let mut alles = Vec::new();
        let mut puffer = vec![0u8; 1 << 16];
        unsafe {
            s.Seek(0, STREAM_SEEK_SET, None)?;
            loop {
                let mut gelesen = 0u32;
                s.Read(puffer.as_mut_ptr().cast(), puffer.len() as u32, Some(&mut gelesen)).ok()?;
                if gelesen == 0 {
                    return Ok(alles);
                }
                alles.extend_from_slice(&puffer[..gelesen as usize]);
            }
        }
    }

    let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<u8>, String>>();
    fenster
        .with_webview(move |w| {
            let tx_fertig = tx.clone();
            let gestartet = (|| -> windows::core::Result<()> {
                unsafe {
                    let kern: ICoreWebView2_16 = w.controller().CoreWebView2()?.cast()?;
                    let wie = w.environment().cast::<ICoreWebView2Environment6>()?.CreatePrintSettings()?;
                    // DIN A4 in Zoll. Die Ränder nennt das Blatt selbst.
                    wie.SetPageWidth(8.27)?;
                    wie.SetPageHeight(11.69)?;
                    wie.SetShouldPrintBackgrounds(false)?;
                    wie.SetShouldPrintHeaderAndFooter(false)?;
                    let fertig = PrintToPdfStreamCompletedHandler::create(Box::new(move |r, strom| {
                        let bytes = r.and_then(|_| strom.as_ref().map_or(Ok(vec![]), lies)).map_err(|e| e.message());
                        let _ = tx_fertig.send(bytes);
                        Ok(())
                    }));
                    kern.PrintToPdfStream(&wie, &fertig)
                }
            })();
            if let Err(e) = gestartet {
                let _ = tx.send(Err(e.message()));
            }
        })
        .map_err(|e| kaputt(&e.to_string()))?;
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(Ok(b)) => Ok(b),
        Ok(Err(e)) => Err(kaputt(&e)),
        Err(_) => Err(kaputt("sie wurde nicht rechtzeitig fertig")),
    }
}

#[cfg(not(windows))]
fn drucke(_fenster: &WebviewWindow) -> Result<Vec<u8>, Fehler> {
    Err(kaputt("das geht nur unter Windows"))
}
