// Bilder im Text eines Artikels stehen als <img data-pfad="…"> im HTML,
// das der Kern liefert. Diese Aktion gibt ihnen ihre Adresse, sobald sie
// auf der Seite sind, und wieder, wenn sich das HTML ändert.
import { dateiUrl } from "./kern";

export function medienbilder(knoten: HTMLElement, _html?: unknown) {
  const setze = () => {
    for (const bild of knoten.querySelectorAll<HTMLImageElement>("img[data-pfad]")) {
      const url = dateiUrl(bild.dataset.pfad ?? "");
      if (bild.getAttribute("src") !== url) bild.setAttribute("src", url);
    }
  };
  setze();
  return { update: () => queueMicrotask(setze) };
}
