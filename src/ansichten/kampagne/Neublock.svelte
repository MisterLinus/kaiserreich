<script lang="ts">
  // „Neu in deiner Kampagne“ auf der Startseite (0.6.23). Ohne Neues steht hier nichts.
  import Knopf from "../../design/Knopf.svelte";
  import { neues, type Neues, type Teil } from "../../lib/neues.svelte";

  let { kampagne, liste, onoeffne }: { kampagne: string; liste: Neues[]; onoeffne: (teil: Teil) => void } = $props();
  const MEHR = 8;
  let ganz = $state(false);
</script>

{#if liste.length}
  <section aria-label="Neu in deiner Kampagne">
    <div class="kopf"><h3>Neu in deiner Kampagne</h3><Knopf art="still" onclick={() => neues.gesehen(kampagne, liste)}>Alles gesehen</Knopf></div>
    <ul>
      {#each ganz ? liste : liste.slice(0, MEHR) as n (n.schluessel)}
        <li><button type="button" onclick={() => onoeffne(n.teil)}><strong>{n.titel}</strong> <span class="leise">{n.was}</span></button></li>
      {/each}
    </ul>
    {#if liste.length > MEHR && !ganz}<Knopf art="still" onclick={() => (ganz = true)}>{liste.length - MEHR} weitere zeigen</Knopf>{/if}
  </section>
{/if}

<style>
  section {
    padding: var(--abstand-3) var(--abstand-4);
    border: var(--rahmen) solid var(--k-linie, var(--rand));
    border-left: 4px solid var(--k-ton, var(--akzent));
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  h3 {
    margin: 0;
  }
  ul {
    margin: var(--abstand-2) 0 0;
    padding: 0;
    list-style: none;
  }
  li button {
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  li button:hover {
    background: color-mix(in oklab, var(--k-ton, var(--akzent)) 14%, transparent);
  }
</style>
