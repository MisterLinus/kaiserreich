<script lang="ts">
  // Die Karte zum Ansehen (0.6.20): beim Spieler und in der Vorschau der
  // Spielleitung. Ändern lässt sich hier nichts.
  import Knopf from "../../design/Knopf.svelte";
  import type { Landkartensicht } from "../../lib/kern";
  import { einwohner, ORTSARTEN, stichpunkte } from "../../lib/landkarte";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import Landkarte, { type Gewaehlt } from "./Landkarte.svelte";

  let { kampagne, karte }: { kampagne: string; karte: Landkartensicht } = $props();
  let gewaehlt = $state<Gewaehlt | null>(null);
  const ort = $derived(gewaehlt?.teil === "ort" ? karte.orte.find((o) => o.id === gewaehlt!.id) : undefined);
  const provinz = $derived(gewaehlt?.teil === "provinz" ? karte.provinzen.find((p) => p.id === gewaehlt!.id) : undefined);
  const pin = $derived(gewaehlt?.teil === "pin" ? karte.pins.find((p) => p.id === gewaehlt!.id) : undefined);
  const besitzer = $derived(karte.kartenbesitzer.find((b) => b.id === provinz?.besitzer)?.name);
</script>

{#if karte.name}<h3>{karte.name}</h3>{/if}
<Landkarte {kampagne} {karte} bind:gewaehlt />
<div class="kaertchen" aria-live="polite">
  {#if ort}
    <h4>{ort.name || "Ohne Namen"}</h4>
    <p class="leise">{ORTSARTEN.find((a) => a.wert === ort.art)?.anzeige ?? "Ort"} · {einwohner(ort.einwohner)}</p>
    {#if stichpunkte(ort.stichpunkte).length}<ul>{#each stichpunkte(ort.stichpunkte) as s, i (i)}<li>{s}</li>{/each}</ul>{/if}
    {#if ort.artikel}<div><Knopf onclick={() => seitenblick.zeige(ort.artikel!)}>Im Wiki lesen</Knopf></div>{/if}
  {:else if provinz}
    <h4>{provinz.name || "Ohne Namen"}</h4>
    <p>{!besitzer ? "Ohne Besitzer" : besitzer === "?" ? "Wer hier herrscht, ist nicht bekannt." : `Besitzer: ${besitzer}`}</p>
  {:else if pin}<h4>{pin.name || "Ohne Namen"}</h4>
  {:else}<p class="leise">Wähle eine Provinz, einen Ort oder eine Figur. Ziehen verschiebt die Karte, das Mausrad oder zwei Finger vergrößern sie.</p>{/if}
</div>

<style>
  h3,
  h4,
  p,
  ul {
    margin: 0;
  }
  .kaertchen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-height: 6rem;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
</style>
