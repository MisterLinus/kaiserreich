<script lang="ts" generics="M extends { konto?: string; name: string; geloest: boolean }">
  // „Die anderen heute“: wer dieses Spiel auch beendet hat und wie weit er
  // kam, seit 0.6.27 mit Profilbild und auch bei Kaiserle.
  import { profilseite } from "../../lib/seiten";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Profilbild from "../welt/Profilbild.svelte";
  let { andere, ohneServer, wort }: { andere: M[] | null; ohneServer: boolean; wort: (m: M) => string } = $props();
  const z = holeZustand();
  $effect(() => (z.darfPenPaper && andere?.length ? welt.oeffne() : undefined));
</script>

<div class="andere">
<h3>Die anderen heute</h3>
{#if andere?.length}
  <ul aria-label="Ergebnisse der anderen">
    {#each andere as m, i (i)}
      {@const s = m.konto ? welt.von(m.konto) : null}
      {#snippet wer()}<Profilbild {s} name={m.name} groesse={48} /><strong>{m.name}</strong>{/snippet}
      <li>{#if s}<button type="button" class="wer" title="Zum Profil" onclick={() => z.flaeche.zeige(profilseite(m.konto!))}>{@render wer()}</button>{:else}<span class="wer">{@render wer()}</span>{/if}<span class:treffer={m.geloest}>{wort(m)}</span></li>
    {/each}
  </ul>
{:else}
  <p class="leise klein">{andere ? "Noch hat es niemand sonst beendet." : ohneServer ? "Die Ergebnisse der anderen kommen, sobald der Server erreichbar ist." : "Lädt …"}</p>
{/if}
</div>

<style>
  /* Mittig unter dem Ergebnis, auch auf breiten Bildschirmen (0.6.26). */
  .andere {
    display: grid;
    gap: var(--abstand-2);
    width: min(100%, 30rem);
    margin-inline: auto;
    text-align: center;
  }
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
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-1) var(--abstand-3);
    padding: var(--abstand-3) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
  }
  /* Der Abstand lässt einem Rahmen Platz, der über das Bild hinaussteht. */
  .wer {
    display: flex;
    flex: 1 1 12rem;
    align-items: center;
    gap: var(--abstand-4);
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .wer strong {
    min-width: 0;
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
    text-align: left;
    cursor: pointer;
  }
  button:hover strong {
    text-decoration: underline;
  }
</style>
