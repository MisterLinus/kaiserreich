// Zurück an dieselbe Stelle (0.5.3): Jeder Tab merkt sich je Seite, wie weit
// man gerollt hat und was die Seite selbst festhalten will. Gelöscht wird das,
// sobald man die Seite von anderswo neu öffnet.
import { getContext, tick } from "svelte";
import { fromStore, writable } from "svelte/store";
import type { Arbeitsflaeche } from "./arbeitsflaeche.svelte";

/** Für Seiten: was sie sich beim letzten Mal gemerkt haben, und das Merken selbst. */
export function seitengedaechtnis<T>(flaeche: Arbeitsflaeche, name: string): { alt: T | undefined; merke: (wert: T) => void } {
  const nr = getContext<number | undefined>("tab");
  const seite = getContext<string | undefined>("seite");
  if (!nr || !seite) return { alt: undefined, merke: () => {} };
  return {
    alt: flaeche.ort(nr, seite)?.teile[name] as T | undefined,
    merke: (wert) => flaeche.merkeTeil(nr, seite, name, wert),
  };
}

/** Für Seiten mit eigenen Reitern: wo man darin ist. Jeder Wechsel zählt im
    Verlauf des Tabs, der Pfeil in der Leiste nimmt ihn zurück (0.6.19).
    Außerhalb eines Tabs bleibt es bei der Seite selbst. */
export function innenort(flaeche: Arbeitsflaeche | undefined): { readonly wert: string; geh: (innen: string) => void } {
  const nr = getContext<number | undefined>("tab");
  const seite = getContext<string | undefined>("seite");
  if (flaeche && nr && seite) return { get wert() { return flaeche.innen(nr); }, geh: (innen) => flaeche.geheInnen(nr, seite, innen) };
  const eigener = writable("");
  const lies = fromStore(eigener);
  return { get wert() { return lies.current; }, geh: (innen) => eigener.set(innen) };
}

/** So lange darf eine Seite nachladen, bis die Stelle erreicht ist. */
const FRIST = 4000;
/** So lange bleibt die Stelle gehalten, nachdem zuletzt etwas dazukam. */
const NACHLAUF = 500;

export interface Platz {
  flaeche: Arbeitsflaeche;
  nr: number;
  seite: string;
  stand: number;
}

/** Hält fest, wie weit in einem Tab gerollt ist, und stellt es wieder her. */
export function platz(feld: HTMLElement, start: Platz) {
  let jetzt = start;
  let ziel = 0;
  let gesetzt = 0;
  let haelt = false;
  let beobachter: ResizeObserver | undefined;
  let frist: ReturnType<typeof setTimeout> | undefined;
  let nachlauf: ReturnType<typeof setTimeout> | undefined;

  function lasse() {
    if (!haelt) return;
    haelt = false;
    beobachter?.disconnect();
    clearTimeout(frist);
    clearTimeout(nachlauf);
    if (!feld.hidden) jetzt.flaeche.merkeOben(jetzt.nr, jetzt.seite, feld.scrollTop);
  }
  function setze() {
    if (!haelt) return;
    feld.scrollTop = ziel;
    gesetzt = feld.scrollTop;
    clearTimeout(nachlauf);
    if (Math.abs(gesetzt - ziel) < 2) nachlauf = setTimeout(lasse, NACHLAUF);
  }
  function zeige() {
    lasse();
    ziel = jetzt.flaeche.ort(jetzt.nr, jetzt.seite)?.oben ?? 0;
    feld.scrollTop = 0;
    if (ziel <= 0) return;
    haelt = true;
    gesetzt = 0;
    frist = setTimeout(lasse, FRIST);
    void tick().then(() => {
      if (!haelt) return;
      if (typeof ResizeObserver !== "undefined") {
        beobachter?.disconnect();
        beobachter = new ResizeObserver(setze);
        for (const kind of feld.children) beobachter.observe(kind);
      }
      setze();
    });
  }
  function rollt() {
    if (feld.hidden) return;
    if (haelt) {
      // Rollt die Seite selbst irgendwohin, etwa zu einem Abschnitt, gilt das.
      const oben = feld.scrollTop;
      const geschrumpft = oben < gesetzt && feld.scrollHeight - feld.clientHeight <= oben + 2;
      if (Math.abs(oben - gesetzt) > 2 && !geschrumpft) lasse();
      return;
    }
    jetzt.flaeche.merkeOben(jetzt.nr, jetzt.seite, feld.scrollTop);
  }
  // Wer selbst rollt oder tippt, wird nicht mehr festgehalten.
  const EIGENES = ["wheel", "pointerdown", "touchstart", "keydown"] as const;
  feld.addEventListener("scroll", rollt, { passive: true });
  for (const e of EIGENES) feld.addEventListener(e, lasse, { passive: true });
  zeige();

  return {
    update(neu: Platz) {
      const gleich = neu.seite === jetzt.seite && neu.stand === jetzt.stand;
      if (!gleich) lasse();
      jetzt = neu;
      if (!gleich) zeige();
    },
    destroy() {
      haelt = false;
      beobachter?.disconnect();
      clearTimeout(frist);
      clearTimeout(nachlauf);
      feld.removeEventListener("scroll", rollt);
      for (const e of EIGENES) feld.removeEventListener(e, lasse);
    },
  };
}
