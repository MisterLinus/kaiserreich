// Woraus eine Zahl entsteht, beim Darüberfahren, mit der Tastatur und beim
// Antippen (0.6.4). Es gibt immer nur einen Blick auf einmal; gezeigt wird er
// von `Wertblick.svelte` auf derselben Seite.
import type { Rechnung } from "./kern";

export type Blickwert = Pick<Rechnung["werte"][number], "name" | "zahl" | "teile" | "genau" | "gedeckelt">;
type Angaben = { wert: Blickwert | undefined; /** Ein Klick zeigt ihn auch. Weglassen, wo ein Klick schon etwas öffnet. */ tippen?: boolean };

class Wertblicke {
  anker = $state.raw<HTMLElement | null>(null);
  wert = $state.raw<Blickwert | null>(null);
}
export const wertblick = new Wertblicke();

const WARTE = 150;

export function blick(knoten: HTMLElement, angaben: Angaben) {
  let jetzt = angaben;
  let uhr: ReturnType<typeof setTimeout> | undefined;
  const zeige = () => jetzt.wert && ([wertblick.anker, wertblick.wert] = [knoten, jetzt.wert]);
  const weg = () => {
    clearTimeout(uhr);
    if (wertblick.anker === knoten) [wertblick.anker, wertblick.wert] = [null, null];
  };
  const hoerer: [string, (e: Event) => void][] = [
    ["pointerenter", (e) => (e as PointerEvent).pointerType !== "touch" && ((clearTimeout(uhr), (uhr = setTimeout(zeige, WARTE))))],
    ["pointerleave", (e) => (e as PointerEvent).pointerType !== "touch" && weg()],
    ["focus", () => knoten.matches(":focus-visible") && zeige()],
    ["blur", weg],
    ["keydown", (e) => (e as KeyboardEvent).key === "Escape" && wertblick.anker === knoten && (e.stopPropagation(), weg())],
    // Wo ein Klick etwas anderes tut, steht der Blick danach nur im Weg.
    ["click", () => (jetzt.tippen && wertblick.anker !== knoten ? zeige() : weg())],
  ];
  for (const [art, tu] of hoerer) knoten.addEventListener(art, tu);
  return {
    update(neu: Angaben) {
      jetzt = neu;
      if (wertblick.anker === knoten) neu.wert ? (wertblick.wert = neu.wert) : weg();
    },
    destroy() {
      weg();
      for (const [art, tu] of hoerer) knoten.removeEventListener(art, tu);
    },
  };
}
