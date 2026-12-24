<script lang="ts">
  // „In Ordner legen …“ nach dem Rechtsklick auf einen Verweis (0.5.7):
  // dieselbe Wahl wie hinter „Merken“ am Artikel, dort, wo geklickt wurde.
  import { tick } from "svelte";
  import Merkliste from "../ansichten/Merkliste.svelte";

  let { bereich, kennung, x, y, onzu }: { bereich: string; kennung: string; x: number; y: number; onzu: () => void } = $props();
  let feld = $state<HTMLElement | null>(null);
  let platz = $state({ x: 0, y: 0 });
  const vorher = typeof document === "undefined" ? null : (document.activeElement as HTMLElement | null);

  $effect(() => {
    const [links, oben] = [x, y];
    void tick().then(() => {
      if (!feld) return;
      platz = { x: Math.max(4, Math.min(links, innerWidth - feld.offsetWidth - 4)), y: Math.max(4, Math.min(oben, innerHeight - feld.offsetHeight - 4)) };
      feld.querySelector("input")?.focus({ preventScroll: true });
    });
  });
  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopPropagation();
    onzu();
    vorher?.focus?.({ preventScroll: true });
  }
</script>

<svelte:window onpointerdowncapture={(e) => !feld?.contains(e.target as Node) && onzu()} onresize={onzu} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="fenster foliant-farben" role="dialog" aria-label="In Ordner legen" tabindex="-1" bind:this={feld} onkeydown={taste} style:left="{platz.x}px" style:top="{platz.y}px">
  <p class="leise klein">Wo merken?</p>
  <Merkliste {bereich} {kennung} favoriten ordner />
</div>

<style>
  .fenster {
    position: fixed;
    z-index: 60;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    width: 16rem;
    max-height: min(24rem, calc(100vh - 8px));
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
</style>
