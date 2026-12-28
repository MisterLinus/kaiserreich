// Mehrere Artikel auf einmal in den Papierkorb, mit Rückgängig. Genutzt von
// der Mehrfachauswahl einer Kategorie und von den Suchergebnissen.
import { fehlertext, holeAusPapierkorb, loescheViele, type Kurz } from "./kern";
import { ladeUebersicht, stosseLesenAn } from "./wiki.svelte";
import type { Zustand } from "./zustand.svelte";

/** So viele Titel nennt die Rückfrage, der Rest steht als Zahl da. */
export const GENANNT = 10;

/** Text der Rückfrage für eine Auswahl. */
export function rueckfrage(artikel: Kurz[]) {
  const n = artikel.length;
  return {
    titel: n === 1 ? "Einen Artikel in den Papierkorb legen?" : `${n} Artikel in den Papierkorb legen?`,
    text: `${n === 1 ? "Dieser Artikel wandert" : `Diese ${n} Artikel wandern`} in den Papierkorb. Strg+Z holt alle zurück, einzeln geht es auch später auf der Seite „Papierkorb“. Verweise auf sie bleiben stehen.`,
    namen: artikel.slice(0, GENANNT).map((a) => a.titel),
    weitere: Math.max(0, n - GENANNT),
  };
}

/** Legt die Artikel in den Papierkorb. `nach` läuft nach jedem Schritt,
    auch beim Rückgängig. Liefert, ob es geklappt hat. */
export async function wirfWeg(z: Zustand, bereich: string, artikel: Kurz[], nach: () => void | Promise<void> = () => {}): Promise<boolean> {
  if (artikel.length === 0) return false;
  const kennungen = artikel.map((a) => a.kennung);
  const name = artikel.length === 1 ? `„${artikel[0].titel}“ in den Papierkorb gelegt` : `${artikel.length} Artikel in den Papierkorb gelegt`;
  const danach = async () => {
    stosseLesenAn(bereich);
    await ladeUebersicht(bereich).catch(() => {});
    await nach();
  };
  try {
    let eintraege = await loescheViele(bereich, kennungen);
    z.verlauf.merke({
      name,
      zurueck: async () => {
        for (const e of eintraege) await holeAusPapierkorb(e);
        await danach();
      },
      wieder: async () => {
        eintraege = await loescheViele(bereich, kennungen);
        await danach();
      },
    });
    z.melde(`${artikel.length === 1 ? `„${artikel[0].titel}“ liegt` : `${artikel.length} Artikel liegen`} im Papierkorb. Strg+Z holt ${artikel.length === 1 ? "ihn" : "alle"} zurück.`);
    await danach();
    return true;
  } catch (f) {
    z.melde(`Das Löschen ging nicht ganz: ${fehlertext(f)}`, null, "fehler");
    await danach();
    return false;
  }
}
