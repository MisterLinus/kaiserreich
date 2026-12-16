// Startet DeckCraft (Web-Fassung 0.20.0, MIT oder Apache-2.0) in Kaiserreich.
// Ersetzt das eingebettete Startskript der Original-index.html, damit die
// Sicherheitsregeln der App keine eingebetteten Skripte erlauben müssen.
import init, * as bindings from "./deckcraft-web-27935687ad1ad1bb.js";

try {
  const wasm = await init({ module_or_path: "./deckcraft-web-27935687ad1ad1bb_bg.wasm" });
  window.wasmBindings = bindings;
  dispatchEvent(new CustomEvent("TrunkApplicationStarted", { detail: { wasm } }));
} catch (fehler) {
  document.getElementById("deckcraft_loading").textContent = "Der Präsentations-Editor ließ sich nicht starten.";
  parent.postMessage({ type: "deckcraft:failed", error: String(fehler) }, location.origin);
}
