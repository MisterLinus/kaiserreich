<script lang="ts">
  // Suchfeld, Wahl der Ansicht und Anordnung der Karten: für die
  // Einstellungen der App und für die eines Arbeitsbereichs gleich.
  import type { Snippet } from "svelte";
  import { Einstellungsansicht, setzeAnsicht } from "../lib/einstellungsansicht.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = {
    titel: string;
    kopf?: Snippet;
    /** Dorthin führt gerade ein Knopf. */
    abschnitt?: { ziel: string } | null;
    children: Snippet<[Einstellungsansicht]>;
  };
  let { titel, kopf, abschnitt = null, children }: Props = $props();
  const z = holeZustand();
  const ansicht = setzeAnsicht(new Einstellungsansicht());
  $effect.pre(() => {
    ansicht.liste = z.einstellungsliste;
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
    <button type="button" aria-pressed={!ansicht.liste} onclick={() => void z.setzeEinstellungsliste(false)}>Fenster</button>
    <button type="button" aria-pressed={ansicht.liste} onclick={() => void z.setzeEinstellungsliste(true)}>Liste</button>
  </div>
</div>
{@render kopf?.()}
<div class="inhalt" class:liste={ansicht.liste} data-ansicht={ansicht.liste ? "liste" : "fenster"}>
  {@render children(ansicht)}
</div>
{#if ansicht.wort}
  <p class="leise" role="status">
    {ansicht.treffer.size === 0 ? `Keine Einstellung gefunden, die „${ansicht.suche.trim()}“ enthält.` : `${ansicht.treffer.size} Treffer mit „${ansicht.suche.trim()}“.`}
  </p>
{/if}

<style>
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
  .wahl button:last-child {
    border-left: 0;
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
