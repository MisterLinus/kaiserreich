// Tasten in einem Fenster, das über der Seite liegt: Der Fokus kommt hinein,
// Tab bleibt darin, und Esc schließt es, auch nach einem Klick daneben.
import { tick } from "svelte";

const ERREICHBAR = "a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), summary, [tabindex]:not([tabindex='-1'])";
/** Was Esc selbst nimmt, solange es aufgeklappt ist. */
const SELBST = "[role=combobox][aria-expanded=true], [data-esc-selbst]";
/** Alle offenen, das vorderste zuletzt, und wo der Fokus davor war. */
const offen: { fenster: HTMLElement; vorher: HTMLElement | null }[] = [];

/** Ein Fenster in einem verdeckten Tab bleibt eingehängt, ist aber nicht zu sehen. */
export const sichtbar = (e: Element): boolean => !e.closest("[hidden]") && (e.checkVisibility?.() ?? true);

/** Liegen mehrere übereinander, gehören die Tasten dem obersten, das zu sehen
    ist. Ein `dialog` liegt über allem, was nicht in ihm steht. Was
    `data-obenauf` trägt, liegt über dem Übrigen, auch wenn das erst später
    aufgeht: Eine Rückfrage kann auf die Zwischenablage gewartet haben. */
function vorderstes() {
  const da = offen.filter((o) => sichtbar(o.fenster));
  const dialog = da.filter((o) => o.fenster.tagName === "DIALOG").at(-1)?.fenster;
  const hier = da.filter((o) => !dialog || dialog.contains(o.fenster));
  return hier.filter((o) => o.fenster.hasAttribute("data-obenauf")).at(-1) ?? hier.at(-1);
}

function erreichbare(fenster: HTMLElement): HTMLElement[] {
  const gewaehlt = [...fenster.querySelectorAll<HTMLInputElement>("input[type=radio]:checked")];
  return [...fenster.querySelectorAll<HTMLElement>(ERREICHBAR)].filter((e) => {
    if (e.closest("[inert]") || !sichtbar(e)) return false;
    // Von einer Gruppe runder Schalter erreicht Tab nur den gewählten.
    if (e instanceof HTMLInputElement && e.type === "radio" && gewaehlt.some((g) => g !== e && g.name === e.name)) return false;
    const zu = e.closest("details:not([open])");
    return !zu || (e.tagName === "SUMMARY" && e.parentElement === zu);
  });
}

function hinein(fenster: HTMLElement) {
  if (fenster.contains(document.activeElement)) return;
  const ziel = fenster.querySelector<HTMLElement>("[data-zuerst] :is(button, input, textarea):not(:disabled)") ?? fenster.querySelector<HTMLElement>("button:not(:disabled)");
  if (ziel) return ziel.focus();
  // Ohne Knopf bekommt das Fenster selbst den Fokus, etwa ein großes Bild.
  fenster.tabIndex = -1;
  fenster.focus();
}

/** Svelte-Aktion. Den ersten Fokus bekommt, was `data-zuerst` umschließt (Knopf oder Feld), sonst der erste Knopf.
    `data-obenauf` am Fenster hält es über allen, die es nicht tragen.
    `data-tasten-ruhen` lässt alle Tasten durch, solange es am Fenster steht:
    Dann nimmt gerade jemand eine Tastenkombination auf. */
export function dialogfokus(fenster: HTMLElement, schliesse: () => void) {
  const ich = { fenster, vorher: document.activeElement as HTMLElement | null };
  // Was in einem verdeckten Tab aufgeht, liegt unter dem, was schon zu sehen ist.
  if (sichtbar(fenster)) offen.push(ich);
  else offen.unshift(ich);
  // Geht es unter einem anderen auf, ist der Fokus noch in jenem. Bis dieses
  // schließt, ist es weg.
  const darueber = vorderstes();
  if (darueber && darueber !== ich && darueber.fenster.contains(ich.vorher)) ich.vorher = darueber.vorher;
  void tick().then(() => {
    if (vorderstes() === ich) hinein(fenster);
  });
  function taste(e: KeyboardEvent) {
    // Was schon jemand genommen hat, etwa Strg+Tab die App, gilt hier nicht mehr.
    if (e.defaultPrevented || vorderstes() !== ich || fenster.hasAttribute("data-tasten-ruhen")) return;
    if (e.key === "Escape") {
      // Eine aufgeklappte Liste im Fenster schließt sich zuerst selbst.
      const liste = e.target instanceof Element ? e.target.closest(SELBST) : null;
      if (liste && fenster.contains(liste)) return;
      e.preventDefault();
      e.stopPropagation();
      schliesse();
    } else if (e.key === "Tab") {
      const alle = erreichbare(fenster);
      const da = document.activeElement as HTMLElement | null;
      const [rand, ziel] = e.shiftKey ? [alle[0], alle.at(-1)] : [alle.at(-1), alle[0]];
      // Ein `dialog`, der rollt, nimmt nach einem Klick daneben selbst den Fokus.
      if (!fenster.contains(da) || da === fenster || da === rand) {
        e.preventDefault();
        ziel?.focus();
      }
    }
  }
  window.addEventListener("keydown", taste, true);
  return {
    update(neu: () => void) {
      schliesse = neu;
    },
    destroy() {
      window.removeEventListener("keydown", taste, true);
      offen.splice(offen.indexOf(ich), 1);
      // Ein Menü ist inzwischen zugeklappt. Dann nimmt sein Griff den Fokus.
      const zurueck = ich.vorher?.closest("details:not([open])")?.querySelector<HTMLElement>("summary") ?? ich.vorher;
      const darunter = vorderstes()?.fenster;
      if (darunter && !darunter.contains(zurueck)) hinein(darunter);
      // Steht der Fokus schon woanders, etwa im Fenster darüber, bleibt er dort.
      else if (document.activeElement === document.body) zurueck?.focus();
    },
  };
}
