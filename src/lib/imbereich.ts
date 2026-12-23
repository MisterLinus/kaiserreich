// Hält ein aufgeklapptes Menü in seinem Bereich. Bei großer Schrift läge es
// sonst unter der Seitenleiste.
import { tick } from "svelte";

/** Wie weit es nach rechts (oder negativ nach links) muss. Der linke Rand geht vor. */
export function schubInBereich(menue: { left: number; right: number }, bereich: { left: number; right: number }): number {
  if (menue.left < bereich.left) return bereich.left - menue.left;
  return Math.min(0, Math.max(bereich.right - menue.right, bereich.left - menue.left));
}

/** Svelte-Aktion mit dem Stand des Menüs: Sie misst bei jedem Öffnen neu. */
export function imBereich(menue: HTMLElement, offen: boolean) {
  function lege(ist: boolean) {
    if (!ist) return;
    void tick().then(() => {
      const flaeche = menue.closest<HTMLElement>(".inhalt") ?? document.documentElement;
      const links = flaeche.getBoundingClientRect().left;
      menue.style.translate = "";
      menue.style.maxWidth = `${flaeche.clientWidth}px`;
      menue.style.translate = `${schubInBereich(menue.getBoundingClientRect(), { left: links, right: links + flaeche.clientWidth })}px`;
      // Unten kann es ebenso hinausragen.
      menue.scrollIntoView?.({ block: "nearest" });
    });
  }
  lege(offen);
  return { update: lege };
}
