<script lang="ts">
  // Ein Bild groß über der Seite, etwa dreimal so groß wie im Steckbrief.
  // Kommt es aus dem Steckbrief, zeigt es denselben Ausschnitt; „Ganzes Bild“
  // zeigt alles, ein Klick darauf die volle Größe zum Verschieben. „Speichern unter …“ legt eine
  // Kopie an einem Ort nach Wahl ab. Esc oder ein Klick daneben schließt.
  import Knopf from "../design/Knopf.svelte";
  import { dateiUrl, fehlertext, sichereBild } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = { bereich: string; pfad: string; titel: string; ausschnitt?: { x: number; y: number } | null; onschliessen: () => void };
  let { bereich, pfad, titel, ausschnitt = null, onschliessen }: Props = $props();
  const z = holeZustand();

  let voll = $state(false);
  // svelte-ignore state_referenced_locally
  let ganz = $state(!ausschnitt);
  let fenster = $state<HTMLElement | null>(null);

  $effect(() => {
    fenster?.focus();
  });

  async function speichere() {
    try {
      const ziel = await sichereBild(bereich, pfad);
      if (ziel) z.melde(`Das Bild liegt jetzt unter ${ziel}.`);
    } catch (f) {
      z.melde(`Das Bild ließ sich nicht speichern: ${fehlertext(f)}`);
    }
  }

  function taste(ereignis: KeyboardEvent) {
    if (ereignis.key === "Escape") {
      ereignis.preventDefault();
      ereignis.stopPropagation();
      onschliessen();
    }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="hintergrund" onclick={(e) => e.target === e.currentTarget && onschliessen()} onkeydown={taste}>
  <div class="fenster" role="dialog" aria-modal="true" aria-label={`Bild: ${titel}`} tabindex="-1" bind:this={fenster}>
    <div class="leiste">
      <span class="titel">{titel}</span>
      {#if ausschnitt}
        <Knopf art="still" aria-pressed={ganz} onclick={() => ((ganz = !ganz), (voll = false))}>{ganz ? "Ausschnitt" : "Ganzes Bild"}</Knopf>
      {/if}
      {#if ganz}
        <Knopf art="still" aria-pressed={voll} onclick={() => (voll = !voll)}>{voll ? "Einpassen" : "Volle Größe"}</Knopf>
      {/if}
      <Knopf onclick={speichere}>Speichern unter …</Knopf>
      <Knopf art="still" onclick={onschliessen}>Schließen</Knopf>
    </div>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
    <div class="buehne" class:voll onclick={(e) => e.target === e.currentTarget && onschliessen()}>
      {#if ganz}
        <img src={dateiUrl(pfad)} alt={titel} onclick={() => (voll = !voll)} />
      {:else}
        <img class="ausschnitt" src={dateiUrl(pfad)} alt={titel} style:object-position="{ausschnitt!.x}% {ausschnitt!.y}%" />
      {/if}
    </div>
  </div>
</div>

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 70;
    display: flex;
    padding: var(--abstand-4);
    background: var(--bildschleier);
  }
  .fenster {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: 100%;
    min-height: 0;
    outline: none;
  }
  .leiste {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    color: var(--bildschleier-text);
  }
  .titel {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--schrift-titel);
    font-size: var(--text-titel);
  }
  .buehne {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  /* Etwa dreimal so groß wie das Bild im Steckbrief, nie größer als das Fenster. */
  .buehne img {
    max-width: min(100%, 48rem);
    max-height: min(100%, 60rem);
    object-fit: contain;
    cursor: zoom-in;
    box-shadow: var(--bildschleier-schatten);
  }
  .buehne img.ausschnitt {
    width: min(48rem, 100%, (100svh - 9rem) * 0.8);
    height: auto;
    aspect-ratio: 4 / 5;
    object-fit: cover;
    cursor: default;
  }
  .buehne.voll {
    place-items: start center;
    overflow: auto;
  }
  .buehne.voll img {
    max-width: none;
    max-height: none;
    cursor: zoom-out;
  }
</style>
