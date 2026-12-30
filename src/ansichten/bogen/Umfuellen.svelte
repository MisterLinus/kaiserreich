<script lang="ts">
  // Verschiebt einen Betrag zwischen zwei Vorräten (0.6.21).
  import Knopf from "../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { fuelleUm, umfuellbar } from "../../lib/faehigkeit";
  import type { Kampf } from "../../lib/kern";
  type Stand = Kampf["staende"][number];
  let { blatt, quelle, ziel }: { blatt: Bogenblatt; quelle: Stand; ziel: Stand } = $props();
  let betrag = $state("");
  const n = $derived(/^\d{1,5}$/.test(betrag.trim()) ? Number(betrag) : 0);
  async function schiebe(von: Stand, nach: Stand) {
    if (await blatt.aendere((b) => fuelleUm(b, von, nach, n), `${n} ${quelle.name} von ${von.name} nach ${nach.name}`)) betrag = "";
  }
</script>

<span class="umfuellen" role="group" aria-label={`${quelle.name} und ${ziel.name} verschieben`}>
  <label>Betrag <input type="text" inputmode="numeric" maxlength="5" bind:value={betrag} /></label>
  <Knopf disabled={!n || n > umfuellbar(quelle, ziel)} title={`Höchstens ${umfuellbar(quelle, ziel)}`} onclick={() => schiebe(quelle, ziel)}>Von {quelle.name} in {ziel.name}</Knopf>
  <Knopf disabled={!n || n > umfuellbar(ziel, quelle)} title={`Höchstens ${umfuellbar(ziel, quelle)}`} onclick={() => schiebe(ziel, quelle)}>Von {ziel.name} in {quelle.name}</Knopf>
  {#if n > 0 && n > umfuellbar(quelle, ziel) && n > umfuellbar(ziel, quelle)}<span class="leise" role="status">Hinein gehen höchstens {umfuellbar(quelle, ziel)}, zurück höchstens {umfuellbar(ziel, quelle)}.</span>{/if}
</span>

<style>
  .umfuellen {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  input {
    box-sizing: border-box;
    width: 4.5em;
    min-height: var(--ziel);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    text-align: center;
  }
</style>
