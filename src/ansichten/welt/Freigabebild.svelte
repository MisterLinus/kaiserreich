<script lang="ts">
  // Das Bild zu einer Freigabe (0.6.15): ein Artikelbild oder eine Datei der
  // Spielerwelt, je nach Art in ihrem Seitenverhältnis.
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  let { art, artikel = "", bild = "" }: { art: string; artikel?: string; bild?: string } = $props();
  $effect(() => {
    if (bild) welt.holeBild("", bild);
    else if (artikel) welt.holeArtikel(artikel);
  });
  const src = $derived(bild ? welt.bild("", bild) : (welt.artikel[artikel]?.bild ?? null));
</script>

<span class="rahmen {art}">{#if src}<img {src} alt="" draggable="false" />{/if}</span>

<style>
  .rahmen {
    display: block;
    width: 100%;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .banner {
    aspect-ratio: 3;
  }
  .hintergrund {
    aspect-ratio: 16 / 9;
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .profilbild img {
    object-position: 50% 20%;
  }
</style>
