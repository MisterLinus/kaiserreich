<script lang="ts">
  // Die Teile einer Zahl, Zeile für Zeile in der Reihenfolge der Rechnung.
  import { teilsatz } from "../../lib/bogen";
  import type { Blickwert } from "../../lib/wertblick.svelte";
  let { teile, zahl, genau, gedeckelt }: { teile: Blickwert["teile"]; zahl: string; genau?: string; gedeckelt?: number | null } = $props();
</script>

{#if teile.length}
  <table>
    <tbody>
      {#each teile as t, i (i)}<tr><td>{teilsatz(t) || "fester Wert"}</td><td class="zahl">{t.zahl}</td></tr>{/each}
      {#if genau && genau !== zahl}<tr class="summe"><td>Genau, vor dem Runden</td><td class="zahl">{genau}</td></tr>{/if}
      {#if gedeckelt !== null && gedeckelt !== undefined}<tr class="summe"><td>Mehr als das geht hier nicht</td><td class="zahl">{gedeckelt}</td></tr>{/if}
    </tbody>
  </table>
{:else}
  <p class="leise">Hier kommt noch nichts zusammen.</p>
{/if}

<style>
  p {
    margin: 0;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  td {
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
    vertical-align: top;
  }
  .zahl {
    padding-left: var(--abstand-3);
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .summe {
    color: var(--text-leise);
  }
</style>
