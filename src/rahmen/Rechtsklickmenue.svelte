<script lang="ts">
  // Das kleine Menü beim Rechtsklick auf Verweise, Kacheln und Tabs (0.5.3).
  import { tick } from "svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import type { Rechtsklick } from "../lib/rechtsklick";

  let { menue, onzu }: { menue: Rechtsklick; onzu: () => void } = $props();
  let feld = $state<HTMLElement | null>(null);
  let platz = $state({ x: 0, y: 0 });
  /** Wohin der Fokus zurückgeht. */
  const vorher = typeof document === "undefined" ? null : (document.activeElement as HTMLElement | null);

  $effect(() => {
    const { x, y } = menue;
    void tick().then(() => {
      if (!feld) return;
      platz = { x: Math.max(4, Math.min(x, innerWidth - feld.offsetWidth - 4)), y: Math.max(4, Math.min(y, innerHeight - feld.offsetHeight - 4)) };
      feld.querySelector("button")?.focus({ preventScroll: true });
    });
  });

  function schliesse() {
    onzu();
    vorher?.focus?.({ preventScroll: true });
  }
  function taste(e: KeyboardEvent) {
    const knoepfe = [...(feld?.querySelectorAll("button") ?? [])];
    const stelle = knoepfe.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === "Escape" || e.key === "Tab") schliesse();
    else if (e.key === "ArrowDown") knoepfe[(stelle + 1) % knoepfe.length]?.focus();
    else if (e.key === "ArrowUp") knoepfe[(stelle - 1 + knoepfe.length) % knoepfe.length]?.focus();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
  const draussen = (e: Event) => !feld?.contains(e.target as Node) && onzu();
</script>

<svelte:window onpointerdowncapture={draussen} onscrollcapture={draussen} onresize={onzu} onblur={onzu} />

<div class="menue" role="menu" tabindex="-1" aria-label={menue.name} bind:this={feld} onkeydown={taste} style:left="{platz.x}px" style:top="{platz.y}px">
  {#each menue.punkte as p (p.text)}
    <button
      type="button"
      role="menuitem"
      onclick={() => {
        onzu();
        p.tu();
      }}
    >
      <Zeichen name={p.zeichen} />
      {p.text}
    </button>
  {/each}
</div>

<style>
  .menue {
    position: fixed;
    z-index: 60;
    min-width: 13rem;
    max-width: calc(100vw - 8px);
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    color: var(--text);
    font-size: var(--text-normal);
    box-shadow: var(--schatten-2);
  }
  button {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover,
  button:focus-visible {
    background: var(--flaeche-2);
  }
</style>
