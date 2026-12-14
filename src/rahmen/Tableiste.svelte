<script lang="ts">
  // Die Tabs eines Bereichs und rechts daneben die Knöpfe für neuen Tab,
  // geteilte Ansicht und eigenes Fenster.
  import Zeichen from "../design/Zeichen.svelte";
  import { seitentitel } from "../lib/seiten";
  import { BEFEHLE, tasteFuer } from "../lib/tasten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { index }: { index: number } = $props();
  const z = holeZustand();
  const f = $derived(z.flaeche);
  const bereich = $derived(f.bereiche[index]);
  const seite = $derived(index === 0 ? "links" : "rechts");

  /** Beschriftung eines Knopfs samt Tastenkürzel, falls eines gilt. */
  function tipp(befehl: string, text: string): string {
    const b = BEFEHLE.find((x) => x.id === befehl);
    const taste = b ? tasteFuer(b, z.kuerzel) : "";
    return taste ? `${text} (${taste})` : text;
  }
</script>

<div class="leiste" class:fokus={f.geteilt && f.fokus === index}>
  <div class="tabs" role="tablist" aria-label={f.geteilt ? `Tabs ${seite}` : "Tabs"}>
    {#each bereich.tabs as tab (tab.nr)}
      {@const titel = seitentitel(tab.seite, z.bereiche)}
      <div class="tab" class:aktiv={tab.nr === bereich.aktiv} role="presentation">
        <button
          type="button"
          role="tab"
          class="name"
          aria-selected={tab.nr === bereich.aktiv}
          title={titel}
          onclick={() => f.waehle(index, tab.nr)}
          onauxclick={(e) => e.button === 1 && f.schliesse(index, tab.nr)}
        >
          {titel}
        </button>
        <button type="button" class="zu" aria-label={`Tab „${titel}“ schließen`} title={tipp("tab.schliessen", "Tab schließen")} onclick={() => f.schliesse(index, tab.nr)}>
          <Zeichen name="schliessen" />
        </button>
      </div>
    {/each}
  </div>

  <div class="knoepfe">
    <button type="button" aria-label="Neuer Tab" title={tipp("tab.neu", "Neuer Tab")} onclick={() => f.oeffne("start", index)}>
      <Zeichen name="plus" />
    </button>
    {#if f.geteilt}
      <button
        type="button"
        aria-label="Tab in die andere Hälfte schieben"
        title={tipp("tab.hinueber", "Tab in die andere Hälfte schieben")}
        onclick={() => f.hinueber(index)}
      >
        <Zeichen name="hinueber" />
      </button>
      <button type="button" aria-label="Ansicht zusammenführen" title={tipp("ansicht.teilen", "Ansicht zusammenführen")} onclick={() => f.vereine()}>
        <Zeichen name="vereinen" />
      </button>
    {:else}
      <button
        type="button"
        aria-label="Ansicht teilen"
        title={tipp("ansicht.teilen", "Ansicht teilen: zwei Seiten nebeneinander")}
        onclick={() => {
          f.fokus = index;
          f.teile();
        }}
      >
        <Zeichen name="teilen" />
      </button>
    {/if}
    <button type="button" aria-label="Tab in ein eigenes Fenster lösen" title={tipp("tab.loesen", "Tab in ein eigenes Fenster lösen")} onclick={() => z.loese(index)}>
      <Zeichen name="loesen" />
    </button>
  </div>
</div>

<style>
  .leiste {
    display: flex;
    align-items: stretch;
    flex: none;
    min-height: var(--ziel);
    background: color-mix(in oklab, var(--flaeche-2) 85%, transparent);
    border-bottom: var(--rahmen) solid var(--rand);
    border-top: 2px solid transparent;
  }
  .leiste.fokus {
    border-top-color: var(--akzent);
  }
  .tabs {
    display: flex;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }
  .tab {
    display: flex;
    align-items: stretch;
    flex: 0 1 14rem;
    min-width: 4.5rem;
    border-right: var(--rahmen) solid var(--rand);
    color: var(--text-leise);
  }
  .tab.aktiv {
    background: var(--flaeche-0);
    color: var(--text);
    box-shadow: inset 0 -2px 0 var(--akzent);
  }
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition: background var(--tempo);
  }
  button:hover {
    background: color-mix(in oklab, var(--text) 10%, transparent);
  }
  button:focus-visible {
    outline-offset: -3px;
  }
  .name {
    display: block;
    flex: 1;
    min-width: 0;
    padding: 0 var(--abstand-1) 0 var(--abstand-3);
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    text-align: left;
  }
  .zu {
    flex: none;
    width: 2rem;
    opacity: 0.7;
  }
  .zu:hover {
    opacity: 1;
  }
  .knoepfe {
    display: flex;
    flex: none;
    color: var(--text);
  }
  .knoepfe button {
    min-width: var(--ziel);
  }
  @media (pointer: coarse) {
    .zu {
      width: var(--ziel);
    }
  }
</style>
