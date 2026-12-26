<script lang="ts">
  // Die Fähigkeiten einer Form, einer Stufe oder eines Begleiters (0.6.7), mit
  // derselben Eingabe wie eigene Kampfkünste.
  import Knopf from "../../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenfaehigkeit } from "../../../lib/kern";
  import { aktionsart, begrenzt, zahl } from "../../../lib/regelwerk";
  import Faehigkeitsfenster from "../Faehigkeitsfenster.svelte";

  let { blatt, alle = $bindable(), punkte = false }: { blatt: Bogenblatt; alle: Bogenfaehigkeit[]; punkte?: boolean } = $props();
  let offen = $state<{ zeile: Bogenfaehigkeit | null } | null>(null);
  const satz = (f: Bogenfaehigkeit) => [f.aktionsarten?.map(aktionsart).join(", ") || "wirkt immer", f.begrenzungen?.map(begrenzt).join(", "), f.kosten?.[0] && punkte ? `${zahl(f.kosten[0].menge)} Fähigkeitspunkte` : ""].filter(Boolean).join(" · ");
  const setze = (f: Bogenfaehigkeit) => (alle = alle.some((x) => x.id === f.id) ? alle.map((x) => (x.id === f.id ? f : x)) : [...alle, f]);
</script>

<div class="teil">
  <h3>Fähigkeiten</h3>
  {#if alle.length}
    <ul>{#each alle as f (f.id)}<li><button type="button" aria-label={`Fähigkeit „${f.name}“ ändern`} onclick={() => (offen = { zeile: $state.snapshot(f) as Bogenfaehigkeit })}><strong>{f.name}</strong> <span class="leise">{satz(f)}</span></button></li>{/each}</ul>
  {/if}
  <div><Knopf onclick={() => (offen = { zeile: null })}>Fähigkeit eintragen</Knopf></div>
</div>
{#if offen}<Faehigkeitsfenster {blatt} art="eigen" zeile={offen.zeile} woanders={{ setze, nimm: (id) => (alle = alle.filter((x) => x.id !== id)), punkte }} onschliessen={() => (offen = null)} />{/if}

<style>
  .teil {
    display: grid;
    gap: var(--abstand-1);
  }
  h3 {
    margin: 0;
    font-size: 1em;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    border-top: var(--rahmen) solid var(--rand);
  }
  button {
    width: 100%;
    min-height: var(--ziel);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: var(--flaeche-2);
  }
</style>
