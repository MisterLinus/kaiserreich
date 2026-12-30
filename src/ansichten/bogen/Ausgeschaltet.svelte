<script lang="ts">
  // Was seit „Auf Null“ nicht mitzählt, einzeln oder zusammen wieder einzuschalten (0.6.19).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { ausgeschaltete, schalteEin, verwirf } from "../../lib/aufnull";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";
  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  const z = holeZustand();
  const alle = $derived(blatt.bogen ? ausgeschaltete(blatt.bogen, blatt.rechnung, buch.finde) : []);
  const meine = $derived(alle.filter((a) => z.darfRegeln || !a.nurLeitung));
</script>

<Fenster breit titel="Ausgeschaltete Einträge" {onschliessen}>
  <p class="leise">Diese Einträge standen am Bogen, bevor er auf Null gesetzt wurde. Solange sie ausgeschaltet sind, zählen sie nirgends mit.</p>
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  <ul>
    {#each alle as a (a.id)}
      <li>
        <div class="was"><strong>{a.name}</strong> <span>(ausgeschaltet)</span><br /><span>{[a.art, a.satz].filter(Boolean).join(": ")}</span></div>
        {#if meine.includes(a)}
          <Knopf aria-label={`„${a.name}“ einschalten`} onclick={() => blatt.aendere((b) => schalteEin(b, [a.id]), `„${a.name}“ eingeschaltet`)}>Einschalten</Knopf>
          <Knopf art="still" aria-label={`„${a.name}“ löschen`} onclick={() => blatt.aendere((b) => verwirf(b, a.id), `„${a.name}“ gelöscht`)}>Löschen</Knopf>
        {:else}<span class="leise">Schaltet deine Spielleitung ein.</span>{/if}
      </li>
    {:else}<li class="leise">Es ist nichts mehr ausgeschaltet.</li>{/each}
  </ul>
  {#snippet fuss()}
    {#if meine.length}<Knopf art="haupt" onclick={() => blatt.aendere((b) => schalteEin(b, meine.map((a) => a.id)), "Alle Einträge wieder eingeschaltet")}>Alle wieder einschalten</Knopf>{/if}
    <Knopf onclick={onschliessen}>Fertig</Knopf>
  {/snippet}
</Fenster>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .was {
    flex: 1 1 16rem;
    min-width: 0;
    overflow-wrap: anywhere;
    opacity: 0.7;
  }
</style>
