//! Wie Claude gefragt wird und antwortet. Hier entstehen und enden nur Texte;
//! die Verbindung baut die Hülle auf (`src-tauri/src/kiverbindung.rs`).

use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use super::{Antwort, Auftrag, Ende, Kifehler, Verbrauch};

/// Die einzige Adresse, zu der die Testversion eine Verbindung aufbaut.
pub const RECHNER: &str = "api.anthropic.com";
/// Fassung der Schnittstelle, gegen die das hier geschrieben ist.
pub const FASSUNG: &str = "2026-10-21";

/// Der Teil, der beim Zählen und beim Senden gleich ist.
pub fn zaehlanfrage(a: &Auftrag) -> Value {
    json!({ "model": a.modell, "messages": [{ "role": "user", "content": a.text }], "output_config": { "effort": "low" } })
}

pub fn anfrage(a: &Auftrag) -> Value {
    let mut v = zaehlanfrage(a);
    v["max_tokens"] = a.laengste_antwort.into();
    v
}

pub fn lies_zaehlung(text: &str) -> Result<u64, Kifehler> {
    #[derive(Deserialize)]
    struct Z {
        input_tokens: u64,
    }
    serde_json::from_str::<Z>(text).map(|z| z.input_tokens).map_err(|_| Kifehler::Unklar("Die Zählung ist unlesbar.".into()))
}

pub fn lies_modelle(text: &str) -> Result<Vec<String>, Kifehler> {
    #[derive(Deserialize)]
    struct M {
        id: String,
    }
    #[derive(Deserialize)]
    struct L {
        data: Vec<M>,
    }
    serde_json::from_str::<L>(text).map(|l| l.data.into_iter().map(|m| m.id).collect()).map_err(|_| Kifehler::Unklar("Die Liste der Modelle ist unlesbar.".into()))
}

/// Eine unlesbare Antwort ist trotzdem bezahlt, deshalb gilt sie als abgerissen.
pub fn lies_antwort(text: &str) -> Result<Antwort, Kifehler> {
    #[derive(Deserialize)]
    struct Block {
        #[serde(rename = "type")]
        art: String,
        #[serde(default)]
        text: String,
    }
    #[derive(Deserialize)]
    struct Nutzung {
        input_tokens: u64,
        output_tokens: u64,
        #[serde(default)]
        cache_creation_input_tokens: Option<u64>,
        #[serde(default)]
        cache_read_input_tokens: Option<u64>,
    }
    #[derive(Deserialize)]
    struct A {
        content: Vec<Block>,
        stop_reason: Option<String>,
        usage: Nutzung,
    }
    let a: A = serde_json::from_str(text).map_err(|_| Kifehler::Abgerissen)?;
    let ende = match a.stop_reason.as_deref() {
        Some("max_tokens" | "model_context_window_exceeded") => Ende::Abgeschnitten,
        Some("refusal") => Ende::Abgelehnt,
        _ => Ende::Fertig,
    };
    Ok(Antwort {
        text: a.content.iter().filter(|b| b.art == "text").map(|b| b.text.as_str()).collect::<String>().trim().to_owned(),
        ende,
        verbrauch: Verbrauch {
            eingabe: a.usage.input_tokens,
            zwischenspeicher_geschrieben: a.usage.cache_creation_input_tokens.unwrap_or(0),
            zwischenspeicher_gelesen: a.usage.cache_read_input_tokens.unwrap_or(0),
            ausgabe: a.usage.output_tokens,
        },
    })
}

/// Was der Kopf einer Fehlerantwort zum Warten sagt.
#[derive(Debug, Clone, Copy, Default)]
pub struct Kopf {
    pub warten: Option<Duration>,
    /// `x-should-retry`, falls vorhanden.
    pub nochmal: Option<bool>,
}

/// Ordnet eine Fehlerantwort ein. Entschieden wird nach Status und Kennung.
/// Nur bei Guthaben und eigenem Limit gibt es keine Kennung, da zählt der
/// Anfang der Meldung.
pub fn lies_fehler(status: u16, kopf: Kopf, modell: &str, text: &str) -> Kifehler {
    let v: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let fehler = &v["error"];
    let art = fehler["type"].as_str().unwrap_or_default();
    let kennung = fehler["details"]["error_code"].as_str().unwrap_or_default();
    let meldung = fehler["message"].as_str().unwrap_or_default();
    let ueberlastet = || Kifehler::Ueberlastet { warten: kopf.warten, nochmal: kopf.nochmal.unwrap_or(true) };
    match status {
        400..=499 if meldung.starts_with("Your credit balance is too low") => Kifehler::GuthabenLeer,
        400 | 429 if meldung.starts_with("You have reached your specified") || kennung == "enforced_spend_limit_reached" => Kifehler::LimitBeiAnthropic,
        400 if meldung.contains("not scoped to a workspace") => Kifehler::SchluesselOhneBereich,
        401 => Kifehler::SchluesselUngueltig,
        402 => Kifehler::GuthabenLeer,
        403 => Kifehler::KeinZugriff,
        404 => Kifehler::ModellUnbekannt(modell.into()),
        429 | 503 | 529 => ueberlastet(),
        _ if art == "overloaded_error" => ueberlastet(),
        // Hier ist offen, ob schon gerechnet wurde.
        500..=599 => Kifehler::Abgerissen,
        _ => Kifehler::Unklar(if meldung.is_empty() { format!("Antwort {status}") } else { super::schwaerze(meldung).chars().take(300).collect() }),
    }
}
