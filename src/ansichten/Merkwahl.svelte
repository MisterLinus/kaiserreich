<script lang="ts">
  // „Merken“ am Artikel (0.4.2): fragt, wohin. Favoriten, ein oder mehrere
  // Ordner oder gleich ein neuer; dazu eigene Spitznamen (0.5.1). Jeder Haken gilt sofort; Strg+Z nimmt ihn
  // zurück.
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { ladeLeseecke, leseecken } from "../lib/leseecke.svelte";
  import Merkliste from "./Merkliste.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();

  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  const ecke = $derived(leseecken[bereich]);
  const gemerkt = $derived((ecke?.favoriten?.includes(kennung) || ecke?.ordner?.some((o) => o.artikel.includes(kennung))) ?? false);

  let offen = $state(false);
  let rahmen = $state<HTMLElement | null>(null);

  function ausserhalb(e: PointerEvent) {
    if (offen && rahmen && !rahmen.contains(e.target as Node)) offen = false;
  }
  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape" || !offen) return;
    e.preventDefault();
    e.stopPropagation();
    offen = false;
    rahmen?.querySelector("button")?.focus();
  }
</script>

<svelte:window onpointerdown={ausserhalb} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="rahmen" bind:this={rahmen} onkeydown={taste}>
  <Knopf art="still" aria-expanded={offen} title="In der Lese-Ecke merken, Spitznamen festlegen" onclick={() => (offen = !offen)}>
    <span class="stern" class:an={gemerkt}><Zeichen name="stern" /></span> {gemerkt ? "Gemerkt" : "Merken"}
  </Knopf>
  {#if offen}
    <div class="wahl foliant-farben" role="group" aria-label="Wo merken?">
      <p class="leise klein">Wo merken?</p>
      <Merkliste {bereich} {kennung} favoriten ordner spitznamen />
    </div>
  {/if}
</span>

<style>
  .rahmen {
    position: relative;
    display: inline-flex;
  }
  .stern {
    display: inline-flex;
  }
  .stern.an {
    color: var(--akzent);
  }
  .stern.an :global(svg) {
    fill: currentColor;
  }
  .wahl {
    position: absolute;
    z-index: 30;
    top: calc(100% + var(--abstand-1));
    right: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    width: 16rem;
    max-height: 24rem;
    overflow-y: auto;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    color: var(--text);
    box-shadow: var(--schatten-2);
  }
  p {
    margin: 0;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
