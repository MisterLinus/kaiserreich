<script lang="ts">
  // Der Kopf jeder Spielseite: zurück zu „Spiele“, die Rangliste und das
  // Bild 3:1 mit dem Titel auf der dunklen Fläche links (0.6.24).
  import type { Snippet } from "svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Zeichen from "../../design/Zeichen.svelte";
  import type { Ranglistenart } from "../../lib/kern";
  import { spieleseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Rangliste from "./Rangliste.svelte";

  let { bereich, bild, titel, liste, start = false, children }: {
    bereich: string;
    bild: string;
    titel: string;
    /** Ohne Angabe hat das Spiel keine Rangliste. */
    liste?: Ranglistenart;
    /** Die Seite „Spiele“ selbst: kein Weg zurück. */
    start?: boolean;
    children?: Snippet;
  } = $props();
  const z = holeZustand();
  let offen = $state(false);
  function zurueck(e: MouseEvent) {
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(spieleseite(bereich));
    else z.flaeche.zeige(spieleseite(bereich));
  }
</script>

<div class="spielkopf">
  {#if !start}
    <div class="leiste">
      <Knopf art="still" onclick={zurueck} onauxclick={(e: MouseEvent) => e.button === 1 && zurueck(e)}><Zeichen name="links" /> Alle Spiele</Knopf>
      {#if liste}<Knopf aria-haspopup="dialog" onclick={() => (offen = true)}><Zeichen name="balken" /> Rangliste</Knopf>{/if}
    </div>
  {/if}
  <header style:--kopf={`url("${bild}")`}>
    <div>
      <h1>{titel}</h1>
      {@render children?.()}
    </div>
  </header>
</div>
{#if offen && liste}<Rangliste {bereich} {liste} {titel} onschliessen={() => (offen = false)} />{/if}

<style>
  .spielkopf {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    container-type: inline-size;
  }
  .leiste {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .leiste > :global(:only-child) {
    margin-right: auto;
  }
  /* Das Bild ist 3:1 und oben randvoll: Beschnitten wird nur unten. Der Verlauf hält die Schrift links lesbar. */
  header {
    display: flex;
    align-items: center;
    aspect-ratio: 3 / 1;
    /* In breiten Fenstern bleibt das Spiel darunter im Blick: Das Bild steht rechts, links läuft es in seine Grundfarbe aus. */
    max-height: 20rem;
    border-radius: var(--ecke-2);
    /* Der zweite Verlauf liegt genau auf dem 60rem breiten Bild und deckt seine linke Kante zu. */
    background: var(--verlauf-banner) right top / auto 100% no-repeat, linear-gradient(to right, var(--banner-grund), transparent 20%) right top / 60rem 100% no-repeat, var(--kopf) right top / auto 100% no-repeat var(--banner-grund);
    color: var(--holz-text);
    box-shadow: var(--schatten-1);
  }
  header > div {
    width: 29%;
    padding: var(--abstand-4) var(--abstand-5);
    text-shadow: var(--holz-schatten);
  }
  h1 {
    margin: 0 0 var(--abstand-2);
    color: inherit;
    font-size: clamp(1.4rem, 4cqi, 2.6rem);
    /* Ein langer Name ragt lieber etwas ins Bild, als mitten im Wort umzubrechen. */
    overflow-wrap: normal;
  }
  header :global(p) {
    margin: 0 0 var(--abstand-1);
  }
  @container (max-width: 46rem) {
    header {
      flex-direction: column;
      align-items: stretch;
      aspect-ratio: auto;
      background: none;
      color: var(--text);
      box-shadow: none;
    }
    header::before {
      content: "";
      aspect-ratio: 3 / 1;
      border-radius: var(--ecke-2);
      background: var(--kopf) right top / cover;
    }
    header > div {
      width: auto;
      padding: var(--abstand-4) 0 0;
      text-shadow: none;
    }
  }
</style>
