<script lang="ts">
  // Klein, Mittel, Groß (0.6.18): derselbe Regler wie am Bogen unter
  // „Darstellung“, hier gleich zur Hand. Er gilt für Bögen und Regeln zusammen.
  import { bogenansicht as wie, setzeBogenansicht, type Groesse } from "../../lib/bogenansicht.svelte";
  const GROESSEN: [Groesse, string][] = [["klein", "Klein"], ["mittel", "Mittel"], ["gross", "Groß"]];
</script>

<div role="group" aria-label="Größe" title="Gilt auch für die Charakterbögen an diesem PC">
  {#each GROESSEN as [g, name] (g)}<button type="button" aria-pressed={wie.groesse === g} onclick={() => setzeBogenansicht({ groesse: g })}>{name}</button>{/each}
</div>

<style>
  div {
    display: inline-flex;
    margin-left: auto;
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-1);
    overflow: hidden;
  }
  /* Der Regler selbst bleibt gleich groß, sonst wandert er unter dem Zeiger weg. */
  button {
    min-height: 2rem;
    padding: 0 0.75rem;
    border: 0;
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
    font-size: 0.875rem;
    cursor: pointer;
  }
  button + button {
    border-left: var(--rahmen) solid var(--rand);
  }
  button[aria-pressed="true"] {
    background: var(--akzent-stark, var(--akzent));
    color: var(--auf-akzent);
    font-weight: 700;
  }
</style>
