<script lang="ts">
  // Der Text einer Notiz mit seinen Verweisen auf Artikel (0.5.7). Kennt die
  // Ansicht die Artikel (`artikel`), steht der heutige Titel da; was es nicht
  // mehr gibt oder nicht sichtbar ist, bleibt gewöhnlicher Text.
  import type { Kurz } from "../lib/kern";
  import { teile } from "../lib/notiztext";
  import { artikelseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, text, artikel }: { bereich: string; text: string; artikel?: Record<string, Kurz> } = $props();
  const z = holeZustand();
  function gehe(k: string, e: MouseEvent) {
    e.preventDefault();
    const seite = artikelseite(bereich, k);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
</script>

{#each teile(text) as t, i (i)}{#if t.kennung && (!artikel || artikel[t.kennung])}{@const k = t.kennung}<a href="#{artikelseite(bereich, k)}" onclick={(e) => gehe(k, e)} onauxclick={(e) => e.button === 1 && gehe(k, e)}>{artikel?.[k].titel ?? t.text}</a>{:else}{t.text}{/if}{/each}
