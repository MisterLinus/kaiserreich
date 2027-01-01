<script lang="ts">
  // Zeichen und Wachsfarbe aussuchen (0.6.26). Was jemand anderes trägt, ist gesperrt.
  import Hinweis from "../../design/Hinweis.svelte";
  import { WACHS, wachs, ZEICHEN } from "../../lib/siegel";
  import Siegel from "./Siegel.svelte";
  let { wert, vergeben, streit, laeuft, onwahl }: { wert: string; vergeben: string[]; /** Ein anderer hatte dasselbe zuerst. */ streit: boolean; laeuft: boolean; onwahl: (wert: string) => void } = $props();
  const jetzt = $derived(wert.split(":"));
  let gewaehlteFarbe = $state<string | null>(null);
  const farbe = $derived(gewaehlteFarbe ?? jetzt[1] ?? "rot");
  function nimmFarbe(f: string) {
    gewaehlteFarbe = f;
    const neu = `${jetzt[0]}:${f}`;
    if (jetzt[0] && neu !== wert && !vergeben.includes(neu)) onwahl(neu);
  }
</script>

{#if streit}<Hinweis art="warnung">Dieses Siegel trägt schon jemand anderes, er hatte es zuerst. Solange du kein anderes wählst, sehen die anderen bei dir keins.</Hinweis>{/if}
<fieldset disabled={laeuft}>
  <legend>Wachsfarbe</legend>
  <div class="reihe">
    {#each WACHS as [id, name] (id)}<button type="button" class="farbe" aria-pressed={farbe === id} aria-label={name} title={name} style:background={wachs(id)} onclick={() => nimmFarbe(id)}></button>{/each}
  </div>
</fieldset>
<fieldset disabled={laeuft}>
  <legend>Zeichen</legend>
  <div class="reihe">
    <button type="button" class="zeichen" aria-pressed={!wert} onclick={() => onwahl("")}>Keins</button>
    {#each ZEICHEN as [id, name] (id)}
      {@const w = `${id}:${farbe}`}
      {@const weg = vergeben.includes(w) && w !== wert}
      <button type="button" class="zeichen" aria-pressed={wert === w} disabled={weg} title={weg ? `${name}: in dieser Farbe schon vergeben` : name} onclick={() => onwahl(w)}><Siegel wert={w} gross /><span>{weg ? "vergeben" : name}</span></button>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    padding-block: var(--abstand-2);
  }
  button {
    min-width: var(--ziel);
    min-height: var(--ziel);
    border: 2px solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button[aria-pressed="true"] {
    border-color: var(--akzent);
    outline: 2px solid var(--akzent);
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .farbe {
    border-radius: 50%;
  }
  .zeichen {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: var(--abstand-1);
    padding: var(--abstand-2);
    min-width: 6rem;
  }
</style>
