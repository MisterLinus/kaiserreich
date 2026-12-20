//! Die Seite hinter dem Einladungslink (Schritt 12b).
//!
//! Der Link sieht so aus: `https://…/einladung#ABCD-EFGH-JKLM-NPQR`. Der
//! Teil hinter `#` geht nie an den Server, der Browser behält ihn für
//! sich. Die Seite zeigt ihn nur an, mit dem Weg zur App. Den Code kennt
//! der Dienst darum nie, nur den Fingerabdruck eines Beweises daraus.

use crate::mail::base64;
use sha2::{Digest, Sha256};

/// Wo es die App gibt.
pub const DOWNLOAD: &str = "https://github.com/MisterLinus/kaiserreich/releases/latest";

const STIL: &str = "body{font-family:Georgia,serif;background:#1d1a16;color:#eee3cf;max-width:38rem;margin:3rem auto;padding:0 1.2rem;line-height:1.55}h1{font-weight:normal;letter-spacing:.04em}a{color:#e0b968}code{display:inline-block;font-size:1.4rem;letter-spacing:.12em;background:#2c2721;border:1px solid #5b4c37;padding:.5rem .8rem;border-radius:6px}button{font:inherit;margin-left:.6rem;padding:.4rem .9rem;background:#5b4c37;color:#eee3cf;border:0;border-radius:6px;cursor:pointer}.leise{color:#a99c86;font-size:.9rem}ol li{margin:.5rem 0}";

const SKRIPT: &str = "(function(){var c=decodeURIComponent(location.hash.slice(1)).toUpperCase().replace(/[^A-Z0-9-]/g,'').slice(0,40);var e=document.getElementById('code');var k=document.getElementById('kopieren');if(!c){e.textContent='(kein Code im Link)';k.hidden=true;return;}e.textContent=c;k.onclick=function(){navigator.clipboard.writeText(c).then(function(){k.textContent='Kopiert';});};})();";

fn hash(text: &str) -> String {
    format!("'sha256-{}'", base64(&Sha256::digest(text.as_bytes())))
}

/// Die Regeln für den Browser: nur dieser Stil und dieses Skript.
pub fn regeln() -> String {
    format!(
        "default-src 'none'; style-src {}; script-src {}; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        hash(STIL),
        hash(SKRIPT)
    )
}

pub fn einladung() -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="de"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="referrer" content="no-referrer"><title>Einladung zu Kaiserreich</title><style>{STIL}</style></head>
<body>
<h1>Willkommen bei Kaiserreich</h1>
<p>Deine Spielleitung lädt dich in ihr Wiki ein. Dein Einladungscode:</p>
<p><code id="code">…</code><button id="kopieren" type="button">Kopieren</button></p>
<ol>
<li>Lade die App herunter: <a href="{DOWNLOAD}" rel="noreferrer">Kaiserreich für Windows</a>. Nimm dort die Datei, die auf „.exe“ endet.</li>
<li>Starte sie und wähle „Ich bin Spieler und habe eine Einladung“.</li>
<li>Gib den Code ein (oder füge diesen ganzen Link ein) und lege dein eigenes Passwort fest.</li>
</ol>
<p class="leise">Der Code gilt 7 Tage und nur einmal. Er steht nur in deinem Link; der Server kennt ihn nicht.</p>
<script>{SKRIPT}</script>
</body></html>
"#
    )
}
