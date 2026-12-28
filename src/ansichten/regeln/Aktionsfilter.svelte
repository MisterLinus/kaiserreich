<script lang="ts">
  // Filter nach Aktionsart (0.6.11): Haupt-, Neben-, Schnell- und Reaktivaktion
  // in ihren Farben. Mehrere zugleich zeigen alles, was eine davon ist.
  import { AKTIONSARTEN } from "../../lib/regelwerk";

  let { gewaehlt = $bindable() }: { gewaehlt: string[] } = $props();
  const schalte = (a: string) => (gewaehlt = gewaehlt.includes(a) ? gewaehlt.filter((x) => x !== a) : [...gewaehlt, a]);
</script>

<div class="arten" role="group" aria-label="Nach Aktionsart filtern">
  {#each AKTIONSARTEN as a (a.wert)}
    <button type="button" data-ton={a.wert} aria-pressed={gewaehlt.includes(a.wert)} onclick={() => schalte(a.wert)}>{a.anzeige}</button>
  {/each}
</div>

<style>
  .arten {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: end;
  }
  button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-left: 4px solid var(--ton, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--bogen-feld, var(--flaeche-0));
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button[aria-pressed="true"] {
    background: color-mix(in oklab, var(--ton, var(--akzent)) 35%, var(--bogen-feld, var(--flaeche-0)));
    border-color: var(--ton, var(--akzent));
    font-weight: 700;
  }
</style>
