// Auffrischen aus Excel (0.6.22): was je Zeile gewählt ist.
import type { Abgleich, Abgleichpunkt, Abgleichwahl } from "./kern";

export type Auswahl = Record<string, Abgleichwahl>;

/** Womit das Fenster beginnt: Fehlendes kommt dazu, bei allem anderen gilt der Bogen. */
export const vorauswahl = (a: Abgleich): Auswahl => Object.fromEntries(a.bereiche.flatMap((b) => b.punkte).map((p) => [p.id, p.vorschlag]));

/** „Beide“ gibt es nur, wo zwei nebeneinander stehen können. */
export const kannBeide = (p: Abgleichpunkt) => p.lage !== "neu" && /^(ding|faehigkeit|form):/.test(p.id);

export function setzeAlle(wahl: Auswahl, punkte: Abgleichpunkt[], wie: Abgleichwahl): Auswahl {
  return { ...wahl, ...Object.fromEntries(punkte.map((p) => [p.id, wie])) };
}

export const gewaehlt = (wahl: Auswahl, punkte: Abgleichpunkt[]) => punkte.filter((p) => (wahl[p.id] ?? "bisher") !== "bisher").length;

/** Erst, worüber zu entscheiden ist, dann was einfach fehlt. */
export const sortiert = (punkte: Abgleichpunkt[]) => [...punkte].sort((a, b) => Number(a.lage === "neu") - Number(b.lage === "neu"));
