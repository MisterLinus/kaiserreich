import { getContext, untrack } from "svelte";
import { holeZustand } from "../../lib/zustand.svelte";

/** Ruft `tu`, wenn jemand in den Tab dieser Seite zurückkommt. Beim Aufbau einer Seite aufrufen. */
export function beimZurueckkommen(tu: () => void) {
  const z = holeZustand();
  const tab = getContext<number | undefined>("tab");
  const vorn = $derived(tab !== undefined && z.flaeche.aktiverTab()?.nr === tab);
  let warVorn = true;
  $effect(() => {
    if (vorn && !warVorn) untrack(tu);
    warVorn = vorn;
  });
}
