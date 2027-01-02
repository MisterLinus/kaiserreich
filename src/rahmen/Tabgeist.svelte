<script lang="ts">
  // Der gezogene Tab unter Maus oder Finger (0.6.28). Er steht neben der
  // Arbeitsfläche, damit er auch über die andere Hälfte hinausreicht.
  import { holeZustand } from "../lib/zustand.svelte";
  const z = holeZustand();
  const t = $derived(z.tabzug);
</script>

{#if t}
  <div class="tabgeist" class:gleitet={t.gleitet} aria-hidden="true" style:width="{t.breite}px" style:height="{t.hoehe}px" style:transform="translate({t.links}px, {t.oben}px)">{t.titel}</div>
{/if}

<style>
  .tabgeist {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    padding: 0 var(--abstand-3);
    overflow: hidden;
    white-space: nowrap;
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    box-shadow: var(--schatten-2);
    pointer-events: none;
    cursor: grabbing;
  }
  .gleitet {
    transition: transform var(--tempo) ease-out;
  }
</style>
