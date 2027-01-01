// Ein Bonus, der jeden Tag neu auf einen ausgewürfelten Grundwert fällt
// (0.6.26). Er steht als zeitweiliger freier Eintrag am Bogen, immer unter
// derselben Kennung: So gilt stets nur ein Wurf, und alles rechnet mit.
import { merkeWurf } from "./bogen";
import type { Bogenabweichung, Bogen, Tageswurf } from "./kern";

/** Dieselbe Kennung wie `TAEGLICH` in `rechner.rs`. */
export const TAEGLICH = "taeglich";
const HAKEN = `${TAEGLICH}@tag`;

export const tageseintrag = (b: Bogen): Bogenabweichung | undefined => b.abweichungen?.find((a) => a.id === TAEGLICH);
/** Ob seit dem letzten Schlaf schon gewürfelt wurde. „Geschlafen“ nimmt den Haken mit. */
export const heuteGewuerfelt = (b: Bogen): boolean => !!b.verbraucht?.some((v) => v.id === HAKEN);

/** Trägt den Wurf ein. Der vorige gilt ab jetzt nicht mehr. */
export function setzeTageswurf(b: Bogen, t: Tageswurf, zahl: number, am = Date.now()): Bogen {
  const ziel = t.ziele[zahl - 1];
  if (!ziel) return b;
  const neu: Bogenabweichung = { id: TAEGLICH, ziel, art: "plus", wert: t.wert, grund: t.name, zeitweilig: true, obendrauf: true, am };
  return {
    ...merkeWurf(b, `${TAEGLICH}:${t.von}`, t.ziele.length, zahl, false),
    abweichungen: [...(b.abweichungen ?? []).filter((a) => a.id !== TAEGLICH), neu],
    verbraucht: [...(b.verbraucht ?? []).filter((v) => v.id !== HAKEN), { id: HAKEN, faehigkeit: TAEGLICH, je: "tag", anzahl: 1 }],
  };
}
