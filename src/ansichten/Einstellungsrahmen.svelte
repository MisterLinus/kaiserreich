<script lang="ts">
  // Suchfeld, Wahl der Ansicht und Anordnung der Karten: für die
  // Einstellungen der App und für die eines Arbeitsbereichs gleich.
  import type { Snippet } from "svelte";
  import { Einstellungsansicht, setzeAnsicht } from "../lib/einstellungsansicht.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = {
    titel: string;
    kopf?: Snippet;
    /** Die Kategorien: links als Spalte, in schmalen Fenstern darüber (0.5.6). */
    spalte?: Snippet<[boolean]>;
    /** Dorthin führt gerade ein Knopf. */
    abschnitt?: { ziel: string } | null;
    children: Snippet<[Einstellungsansicht]>;
  };
  let { titel, kopf, spalte, abschnitt = null, children }: Props = $props();
  const z = holeZustand();
  const ansicht = setzeAnsicht(new Einstellungsansicht());
  $effect.pre(() => {
    ansicht.liste = z.einstellungsliste;
    ansicht.klein = z.einstellungenKlein && !z.einstellungsliste;
  });
  $effect.pre(() => {
    ansicht.nurHier = !z.darfVerwalten;
  });
  /** Ob neben den Karten Platz für die Spalte ist. */
  let breit = $state(false);
  let rahmen = $state<HTMLElement>();
  $effect(() => {
    if (!rahmen || typeof ResizeObserver === "undefined") return;
    const miss = () => {
      const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
      if (rahmen && rahmen.clientWidth > 0) breit = rahmen.clientWidth >= 44 * rem;
    };
    const beobachter = new ResizeObserver(miss);
    beobachter.observe(rahmen);
    return () => beobachter.disconnect();
  });
  $effect.pre(() => {
    if (!abschnitt) return;
    // Eine Suche von vorhin könnte die Karte verstecken.
    ansicht.suche = "";
    ansicht.ziel = abschnitt.ziel;
  });
</script>

<div class="oben">
  <h2>{titel}</h2>
  <input
    type="search"
    aria-label="Einstellung suchen"
    placeholder="Einstellung suchen"
    bind:value={ansicht.suche}
    onkeydown={(e) => {
      if (e.key !== "Escape" || !ansicht.suche) return;
      e.stopPropagation();
      ansicht.suche = "";
    }}
  />
  <div class="wahl" role="group" aria-label="Ansicht der Einstellungen">
    <button type="button" aria-pressed={!ansicht.liste && !ansicht.klein} onclick={() => void z.setzeEinstellungsliste(false)}>Fenster</button>
    <button type="button" aria-pressed={ansicht.klein} onclick={() => void z.setzeEinstellungsliste(false, true)}>Kleine Kacheln</button>
    <button type="button" aria-pressed={ansicht.liste} onclick={() => void z.setzeEinstellungsliste(true)}>Liste</button>
  </div>
</div>
{@render kopf?.()}
<div class="rahmen" class:nebeneinander={spalte && breit} bind:this={rahmen}>
{#if spalte}<div class="spalte">{@render spalte(breit)}</div>{/if}
<div class="rechts">
<div class="inhalt" class:liste={ansicht.liste} class:klein={ansicht.klein} data-ansicht={ansicht.liste ? "liste" : ansicht.klein ? "klein" : "fenster"}>
  {@render children(ansicht)}
</div>
{#if ansicht.wort}
  <p class="leise" role="status">
    {ansicht.treffer.size === 0 ? `Keine Einstellung gefunden, die „${ansicht.suche.trim()}“ enthält.` : `${ansicht.treffer.size} Treffer mit „${ansicht.suche.trim()}“.`}
  </p>
{/if}
</div>
</div>

<style>
  .rahmen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
  }
  .rechts {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    min-width: 0;
  }
  .nebeneinander {
    display: grid;
    grid-template-columns: 12.5rem minmax(0, 1fr);
    align-items: start;
    gap: var(--abstand-4);
  }
  .nebeneinander .spalte {
    position: sticky;
    top: var(--abstand-3);
    max-height: calc(100vh - 9rem);
    overflow-y: auto;
  }
  /* Neben der Spalte sollen weiter zwei Karten in ein gewöhnliches Fenster passen. */
  .nebeneinander .inhalt {
    --quadrat: min(100%, 23.25rem);
  }
  .oben {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  h2 {
    flex: 1 1 auto;
    margin: 0;
  }
  input {
    flex: 0 1 18rem;
    min-width: 10rem;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .wahl {
    display: flex;
  }
  .wahl button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .wahl button:first-child {
    border-radius: var(--ecke-1) 0 0 var(--ecke-1);
  }
  .wahl button:not(:first-child) {
    border-left: 0;
  }
  .wahl button:last-child {
    border-radius: 0 var(--ecke-1) var(--ecke-1) 0;
  }
  .wahl button[aria-pressed="true"] {
    background: var(--verlauf-akzent);
    color: var(--auf-akzent);
    font-weight: 600;
  }
  /* Die Einstellungen sind kompakter als der Rest der App, damit mehr auf
     einen Bildschirm passt. Mit dem Finger bleiben die Flächen groß genug. */
  .inhalt {
    --abstand-5: 1rem;
    --abstand-4: 0.75rem;
    --abstand-3: 0.5rem;
    --ziel: 2.25rem;
    --text-titel: 1.2rem;
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--quadrat));
    align-items: start;
    gap: var(--abstand-4);
  }
  @media (pointer: coarse) {
    .inhalt {
      --ziel: 3rem;
    }
  }
  /* Schrift in drei Vierteln, Karten gut halb so breit. Mit dem Finger
     bleiben die Flächen größer. */
  .inhalt.klein {
    --abstand-5: 0.6rem;
    --abstand-4: 0.5rem;
    --abstand-3: 0.35rem;
    --abstand-2: 0.3rem;
    --ziel: 1.5rem;
    --text-normal: 0.75rem;
    --text-klein: calc(0.75rem * var(--erklaerfaktor));
    --text-titel: 0.9rem;
    display: block;
    columns: 14rem;
    column-gap: var(--abstand-4);
    font-size: var(--text-normal);
  }
  .inhalt.klein :global(.gruppe > h2) {
    column-span: all;
    margin-bottom: var(--abstand-3);
  }
  @media (pointer: coarse) {
    .inhalt.klein {
      --ziel: 2.25rem;
    }
  }
  .inhalt.liste {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--abstand-2);
    max-width: 60rem;
  }
  /* Hüllen um Karten sollen die Anordnung nicht stören. */
  .inhalt :global(.abschnitt),
  .inhalt :global(.gruppe) {
    display: contents;
  }
  .inhalt :global(.gruppe > h2) {
    grid-column: 1 / -1;
    margin: var(--abstand-3) 0 0;
    font-size: var(--text-titel);
  }
  .inhalt :global(.gruppe:not(:has(.karte:not([hidden]))) > h2) {
    display: none;
  }
  /* Auswahlfelder und Regler müssen nicht über die ganze Breite reichen. */
  .inhalt :global(.feld),
  .inhalt :global(.regler) {
    max-width: 32rem;
  }
</style>
