<script lang="ts">
  // „Die anderen heute“: wer dieses Spiel auch beendet hat und wie weit er kam.
  import type { Spielergebnis } from "../../lib/kern";
  import { profilseite } from "../../lib/seiten";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  let { andere, ohneServer, wort }: { andere: Spielergebnis[] | null; ohneServer: boolean; wort: (m: Spielergebnis) => string } = $props();
  const z = holeZustand();
  $effect(() => (z.darfPenPaper && andere?.length ? welt.oeffne() : undefined));
</script>

<h3>Die anderen heute</h3>
{#if andere?.length}
  <ul aria-label="Ergebnisse der anderen">
    {#each andere as m (m.konto)}
      <li>{#if welt.von(m.konto)}<button type="button" title="Zum Profil" onclick={() => z.flaeche.zeige(profilseite(m.konto))}>{m.name}</button>{:else}<span>{m.name}</span>{/if}<span class:treffer={m.geloest}>{wort(m)}</span></li>
    {/each}
  </ul>
{:else}
  <p class="leise klein">{andere ? "Noch hat es niemand sonst beendet." : ohneServer ? "Die Ergebnisse der anderen kommen, sobald der Server erreichbar ist." : "Lädt …"}</p>
{/if}

<style>
  h3 {
    margin: 0;
    font-size: var(--text-normal);
  }
  p {
    margin: 0;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .treffer {
    color: var(--erfolg);
  }
  button {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
