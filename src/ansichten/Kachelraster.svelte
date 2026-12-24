<script lang="ts">
  // Kacheln in einem Baustein, klein oder groß (0.5.7).
  import type { Kurz } from "../lib/kern";
  import { kategoriename } from "../lib/wiki.svelte";
  import Kachel from "./Kachel.svelte";
  let { bereich, artikel, gross = false }: { bereich: string; artikel: Kurz[]; gross?: boolean } = $props();
</script>

<div class="kacheln" class:gross>
  {#each artikel as a (a.kennung)}<Kachel {bereich} artikel={a} kategorie={kategoriename(bereich, a.typ)} klein={!gross} />{/each}
</div>

<style>
  .kacheln {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(6.5rem, 1fr));
    gap: var(--abstand-2);
  }
  .gross {
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--abstand-3);
  }
</style>
