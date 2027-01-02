// Aufgeklappte Auswahllisten in Rabenschwarz (0.6.29). Gestalten lässt sich die
// Liste nur mit `appearance: base-select`. Das Feld selbst würde damit aber so
// schmal wie der gewählte Eintrag. Darum gilt es nur, solange die Liste offen
// ist, und das Feld behält dabei seine Maße. Kennt der Browser es nicht, bleibt
// die gewohnte Liste.
const KLASSE = "rabenliste";
const oeffnet = (e: Event) => !(e instanceof KeyboardEvent) || e.key === " " || e.key === "F4" || (e.altKey && (e.key === "ArrowDown" || e.key === "ArrowUp"));

export function rabenlisten(ziel: Window & typeof globalThis = window) {
  if (!ziel.CSS?.supports?.("appearance", "base-select")) return;
  const bereite = (e: Event) => {
    const feld = (e.target as Element | null)?.closest?.("select");
    if (!feld || feld.disabled || feld.multiple || feld.size > 1 || feld.classList.contains(KLASSE)) return;
    if (ziel.document.documentElement.dataset.farbwelt !== "raben" || !oeffnet(e)) return;
    const vorher = [feld.style.width, feld.style.height];
    const r = [feld.offsetWidth, feld.offsetHeight];
    [feld.style.width, feld.style.height] = r.map((n) => `${n}px`);
    feld.classList.add(KLASSE);
    let war = false;
    const seit = Date.now();
    const uhr = ziel.setInterval(() => {
      const offen = feld.isConnected && feld.matches(":open");
      war ||= offen;
      if (offen || (!war && feld.isConnected && Date.now() - seit < 1500)) return;
      ziel.clearInterval(uhr);
      feld.classList.remove(KLASSE);
      [feld.style.width, feld.style.height] = vorher;
    }, 120);
  };
  ziel.addEventListener("pointerdown", bereite, true);
  ziel.addEventListener("keydown", bereite, true);
  // Escape schließt nur die Liste. Die gewohnte verschluckt die Taste, diese
  // reichte sie an das Fenster dahinter weiter.
  ziel.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && (e.target as Element | null)?.closest?.(`select.${KLASSE}`)) e.stopImmediatePropagation();
  }, true);
}
