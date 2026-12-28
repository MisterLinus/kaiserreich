<script lang="ts">
  // „Datum wählen“ im Editor: Tag, Monat (mit seinem Namen) und Jahr des
  // Kalenders. Das Ergebnis steht danach wie getippt im Feld, etwa
  // „3. Demes 788“; die App liest es beim Speichern.
  import Knopf from "../design/Knopf.svelte";
  import { imBereich } from "../lib/imbereich";
  import { fehlertext, ladeKalender, type Kalenderregeln } from "../lib/kern";

  let { bereich, kalender, beschriftung, onwahl }: { bereich: string; kalender: string | null; beschriftung: string; onwahl: (text: string) => void } = $props();
  let offen = $state(false);
  let regeln = $state<Kalenderregeln | null>(null);
  let fehler = $state<string | null>(null);
  let tag = $state(1);
  let monat = $state(1);
  let jahr = $state("");
  let feld: HTMLElement | undefined = $state();

  async function oeffne() {
    offen = !offen;
    if (!offen) return;
    fehler = null;
    regeln = null;
    if (!kalender) {
      fehler = "Wähle unten erst einen Kalender, dann stehen hier seine Monate.";
      return;
    }
    try {
      regeln = (await ladeKalender(bereich, kalender)).regeln;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  const tage = $derived(regeln?.monate[monat - 1]?.tage ?? 1);

  function uebernimm() {
    const m = regeln?.monate[monat - 1];
    if (!m || !jahr.trim()) return;
    onwahl(`${Math.min(Math.max(1, tag), tage)}. ${m.name} ${jahr.trim()}`);
    offen = false;
  }

  function draussen(e: PointerEvent) {
    if (offen && feld && !feld.contains(e.target as Node)) offen = false;
  }
  function taste(e: KeyboardEvent) {
    if (offen && e.key === "Escape") {
      e.stopPropagation();
      offen = false;
    }
  }
</script>

<svelte:window onpointerdown={draussen} onkeydown={taste} />

<span class="datumsauswahl" bind:this={feld}>
  <Knopf art="still" aria-expanded={offen} onclick={oeffne}>Datum wählen</Knopf>
  {#if offen}
    <div class="fenster" role="dialog" aria-label={beschriftung} use:imBereich={!!regeln || !!fehler}>
      {#if fehler}
        <p class="leise">{fehler}</p>
      {:else if !regeln}
        <p class="leise">Der Kalender wird geladen …</p>
      {:else}
        <div class="reihe">
          <label class="feld"><span>Tag</span><input type="number" min="1" max={tage} bind:value={tag} /></label>
          <label class="feld">
            <span>Monat</span>
            <select bind:value={monat}>
              {#each regeln.monate as m, i (i)}<option value={i + 1}>{m.name || `Monat ${i + 1}`}</option>{/each}
            </select>
          </label>
          <label class="feld"><span>Jahr</span><input bind:value={jahr} placeholder="etwa 788 oder 425 3E" /></label>
        </div>
        <div class="reihe">
          <Knopf art="haupt" onclick={uebernimm} disabled={!jahr.trim()}>Übernehmen</Knopf>
          <Knopf art="still" onclick={() => (offen = false)}>Abbrechen</Knopf>
        </div>
      {/if}
    </div>
  {/if}
</span>

<style>
  .datumsauswahl {
    position: relative;
    display: inline-block;
  }
  .fenster {
    position: absolute;
    right: 0;
    top: calc(100% + var(--abstand-1));
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    box-sizing: border-box;
    width: max-content;
    max-width: 24rem;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .feld input,
  .feld select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  input[type="number"] {
    width: 5rem;
  }
</style>
