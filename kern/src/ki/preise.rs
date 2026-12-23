//! Preise je Modell. Gerechnet wird in ganzen Milliardstel Dollar, damit
//! nichts gerundet wird: 2 $ je Million Token sind genau 2000 davon je Token.

use super::Verbrauch;

/// Milliardstel Dollar.
pub type Betrag = u64;
pub const DOLLAR: Betrag = 1_000_000_000;
pub const CENT: Betrag = DOLLAR / 100;

/// Wann die Preise zuletzt mit der Preisliste von Anthropic verglichen wurden.
pub const STAND: &str = "2026-12-22";

/// Preis je Token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preis {
    pub eingabe: Betrag,
    /// Für die gewöhnliche Haltbarkeit von fünf Minuten.
    pub schreiben: Betrag,
    pub lesen: Betrag,
    pub ausgabe: Betrag,
}

/// Die Modelle, die zur Wahl stehen, das voreingestellte zuerst.
pub const MODELLE: &[(&str, &str)] = &[("claude-sonnet-5-6", "Sonnet 5.6"), ("claude-opus-5-6", "Opus 5.6"), ("claude-haiku-5-5", "Haiku 5.5")];

/// Der Preis hängt bei Haiku davon ab, wie lang die ganze Eingabe ist. Ein
/// Modell ohne Preis lässt sich nicht beauftragen.
pub fn preis(modell: &str, eingabe_gesamt: u64) -> Option<Preis> {
    Some(match modell {
        "claude-sonnet-5-6" => Preis { eingabe: 2000, schreiben: 2500, lesen: 100, ausgabe: 10_000 },
        "claude-opus-5-6" => Preis { eingabe: 4000, schreiben: 5000, lesen: 200, ausgabe: 20_000 },
        "claude-haiku-5-5" if eingabe_gesamt <= 100_000 => Preis { eingabe: 100, schreiben: 125, lesen: 10, ausgabe: 500 },
        "claude-haiku-5-5" => Preis { eingabe: 500, schreiben: 625, lesen: 50, ausgabe: 2500 },
        _ => return None,
    })
}

/// Das Zählen ist laut Anthropic eine Schätzung. Deshalb kommt ein Zehntel
/// und ein fester Rest dazu.
pub fn mit_puffer(gezaehlt: u64) -> u64 {
    gezaehlt.saturating_add(gezaehlt / 10).saturating_add(100)
}

/// Mehr kann der Auftrag nicht kosten.
pub fn hoechstpreis(modell: &str, gezaehlt: u64, laengste_antwort: u64) -> Option<Betrag> {
    let eingabe = mit_puffer(gezaehlt);
    let p = preis(modell, eingabe)?;
    Some(eingabe.saturating_mul(p.eingabe.max(p.schreiben)).saturating_add(laengste_antwort.saturating_mul(p.ausgabe)))
}

/// So lang darf die Antwort werden, höchstens `wunsch`, damit der Auftrag
/// unter `deckel` bleibt. `None`, wenn schon die Eingabe nicht darunter passt.
pub fn passende_laenge(modell: &str, gezaehlt: u64, deckel: Betrag, wunsch: u64) -> Option<u64> {
    let rest = deckel.checked_sub(hoechstpreis(modell, gezaehlt, 0)?)?;
    let laenge = (rest / preis(modell, mit_puffer(gezaehlt))?.ausgabe).min(wunsch);
    (laenge > 0).then_some(laenge)
}

/// Was der Auftrag wirklich gekostet hat.
pub fn kosten(modell: &str, v: &Verbrauch) -> Option<Betrag> {
    let p = preis(modell, v.eingabe.saturating_add(v.zwischenspeicher_geschrieben).saturating_add(v.zwischenspeicher_gelesen))?;
    let teil = |anzahl: u64, preis: Betrag| anzahl.saturating_mul(preis);
    Some(teil(v.eingabe, p.eingabe).saturating_add(teil(v.zwischenspeicher_geschrieben, p.schreiben)).saturating_add(teil(v.zwischenspeicher_gelesen, p.lesen)).saturating_add(teil(v.ausgabe, p.ausgabe)))
}

/// „0,0042 $“ oder „12,50 $“: kleine Beträge genauer als große, nie zu niedrig.
pub fn in_dollar(b: Betrag) -> String {
    let (stellen, teiler) = if b != 0 && b < CENT * 10 { (4, DOLLAR / 10_000) } else { (2, CENT) };
    let gerundet = b.div_ceil(teiler);
    let grund = 10u64.pow(stellen);
    format!("{},{:0breite$} $", gerundet / grund, gerundet % grund, breite = stellen as usize)
}
