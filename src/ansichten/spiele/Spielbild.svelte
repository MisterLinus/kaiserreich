<script lang="ts">
  // Ein Bild in einem Spiel. Es kommt als Bytes ohne Namen aus dem Kern.
  import Zeichen from "../../design/Zeichen.svelte";
  import { kartenbild } from "../../lib/spiele.svelte";
  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  let adresse = $state<string | null>(null);
  $effect(() => {
    let gilt = true;
    adresse = null;
    kartenbild(bereich, kennung).then((a) => gilt && (adresse = a));
    return () => (gilt = false);
  });
</script>

<span class="bild">
  {#if adresse}<img src={adresse} alt="" draggable="false" onerror={() => (adresse = null)} />{:else}<Zeichen name="bild" />{/if}
</span>

<style>
  .bild {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-3);
    color: var(--text-leise);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 20%;
  }
</style>
