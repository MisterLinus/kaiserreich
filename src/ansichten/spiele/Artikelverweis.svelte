<script lang="ts">
  // Der Name eines Artikels, der zu ihm führt. Nur nach dem Ende eines Spiels.
  import { artikelseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  let { bereich, kennung, titel }: { bereich: string; kennung: string; titel: string } = $props();
  const z = holeZustand();
  function oeffne(e: MouseEvent) {
    const seite = artikelseite(bereich, kennung);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
</script>

<button type="button" onclick={oeffne} onauxclick={(e) => e.button === 1 && oeffne(e)}>{titel}</button>

<style>
  button {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    font-weight: 600;
    text-align: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
