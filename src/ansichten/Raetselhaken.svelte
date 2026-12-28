<script lang="ts">
  // Der Haken „Nicht als Rätsel verwenden“ im Menü eines Artikels (0.4.6).
  import { fehlertext, ladeRaetselausschluss, schliesseRaetselAus } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung, offen }: { bereich: string; kennung: string; /** Steht das Menü offen? */ offen: boolean } = $props();
  const z = holeZustand();
  let aus = $state<boolean | null>(null);

  $effect(() => {
    if (!offen) return;
    const k = kennung;
    ladeRaetselausschluss(bereich)
      .then((l) => k === kennung && (aus = l.some((a) => a.kennung === k)))
      .catch(() => (aus = null));
  });

  async function schalte(e: Event) {
    const wert = (e.currentTarget as HTMLInputElement).checked;
    try {
      aus = (await schliesseRaetselAus(bereich, kennung, wert)).some((a) => a.kennung === kennung);
      z.melde(wert ? "Dieser Artikel wird keine Lösung in Kaiserle mehr. Ein Rätsel von heute bleibt." : "Dieser Artikel kann wieder Lösung in Kaiserle sein.");
    } catch (f) {
      aus = !wert;
      z.melde(`Das hat nicht geklappt: ${fehlertext(f)}`, null, "fehler");
    }
  }
</script>

<label><input type="checkbox" checked={aus ?? false} disabled={aus === null} onchange={schalte} /> Nicht als Rätsel verwenden</label>

<style>
  label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    cursor: pointer;
  }
</style>
