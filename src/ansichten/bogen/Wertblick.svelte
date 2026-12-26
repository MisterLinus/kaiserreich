<script lang="ts">
  // Zeigt neben einer Zahl, woraus sie entsteht (0.6.4). Steht einmal je Seite.
  import { wertblick } from "../../lib/wertblick.svelte";
  import Teiltabelle from "./Teiltabelle.svelte";

  let huelle = $state<HTMLElement>();
  let kasten = $state<HTMLElement>();
  let ort = $state({ links: 0, oben: 0 });
  // In einer geteilten Ansicht gehört der Blick zu der Seite, auf der die Zahl steht.
  const wert = $derived(huelle && wertblick.anker && huelle.parentElement?.contains(wertblick.anker) ? wertblick.wert : null);

  $effect(() => {
    const anker = wertblick.anker;
    if (!wert || !kasten || !anker) return;
    // Über allem, auch über Fenstern. Alte Umgebungen kennen das nicht.
    kasten.showPopover?.();
    const [a, k] = [anker.getBoundingClientRect(), kasten.getBoundingClientRect()];
    const rand = 8;
    const rechts = a.right + rand;
    const links = rechts + k.width + rand <= innerWidth ? rechts : a.left - k.width - rand;
    ort = { links: Math.max(rand, Math.min(links, innerWidth - k.width - rand)), oben: Math.max(rand, Math.min(a.top, innerHeight - k.height - rand)) };
  });
</script>

<svelte:window onscrollcapture={() => (wertblick.anker = wertblick.wert = null)} />

<div bind:this={huelle}>
  {#if wert}
    <div class="blick" role="tooltip" popover="manual" bind:this={kasten} style:left="{ort.links}px" style:top="{ort.oben}px">
      <p><strong>{wert.name}</strong> <strong>{wert.zahl}</strong></p>
      <Teiltabelle teile={wert.teile} zahl={String(wert.zahl)} genau={wert.genau} gedeckelt={wert.gedeckelt} />
    </div>
  {/if}
</div>

<style>
  .blick {
    position: fixed;
    inset: auto;
    box-sizing: border-box;
    width: max-content;
    max-width: min(24rem, 90vw);
    margin: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    box-shadow: var(--schatten-2);
    font-size: var(--text-klein);
    pointer-events: none;
  }
  p {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-4);
    margin: 0 0 var(--abstand-1);
    font-size: 1rem;
  }
</style>
