<script lang="ts">
  // Der Stand einer Quest als vier Knöpfe: ein Klick genügt.
  import { QUESTSTAENDE } from "../../lib/sitzungen";
  let { quest, onwahl }: { quest: { titel?: string; stand?: string }; onwahl: (stand: string) => unknown } = $props();
</script>

<div role="group" aria-label={`Stand: ${quest.titel || "Quest"}`}>
  {#each QUESTSTAENDE as s (s.wert)}<button type="button" aria-pressed={(quest.stand || "offen") === s.wert} onclick={() => void onwahl(s.wert)}>{s.anzeige}</button>{/each}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
  }
  button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie, var(--rand));
    margin-left: -1px;
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button[aria-pressed="true"] {
    background: color-mix(in oklab, var(--k-ton, var(--akzent)) 26%, var(--flaeche-1));
    font-weight: 600;
    box-shadow: inset 0 -3px 0 var(--k-ton, var(--akzent));
  }
</style>
