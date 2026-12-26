<script lang="ts">
  // Klasse und Unterklasse aussuchen (0.6.4). In der Mitte stehen drei feste
  // Felder: oben die gewählte Klasse, darunter die Vorschau, unten die
  // gewählte Unterklasse. So springt nichts, wenn man eine auswählt.
  import type { Regeleintrag } from "../../lib/kern";
  import Regelkurz from "./Regelkurz.svelte";
  import Wahlknoepfe from "./Wahlknoepfe.svelte";

  type Props = { klassen: Regeleintrag[]; unterklassen: Regeleintrag[]; klasse?: Regeleintrag; unterklasse?: Regeleintrag; onklasse: (e: Regeleintrag) => void; onunterklasse: (e: Regeleintrag) => void };
  let { klassen, unterklassen, klasse, unterklasse, onklasse, onunterklasse }: Props = $props();
  let blickK = $state<string | null>(null);
  let blickU = $state<string | null>(null);
  const blick = $derived(unterklassen.find((e) => e.id === blickU && e.id !== unterklasse?.id) ?? klassen.find((e) => e.id === blickK && e.id !== klasse?.id));
</script>

{#snippet feld(titel: string, e: Regeleintrag | undefined, leer: string, art = "")}
  <article class={art} aria-label={titel}>
    <h4>{e?.name ?? titel}{#if e}<span class="leise">{titel}</span>{/if}</h4>
    {#if e}<Regelkurz eintrag={e} />{:else}<p class="leise">{leer}</p>{/if}
  </article>
{/snippet}

<div class="klassenwahl">
  <section aria-label="Klassen">
    <h3>Klassen</h3>
    <Wahlknoepfe titel="Klassen" eintraege={klassen} gewaehlt={klasse ? [klasse.id] : []} onwahl={(e) => ((blickU = null), onklasse(e))} bind:angesehen={() => blickK, (x) => ((blickK = x), (blickU = null))} />
  </section>
  <div class="mitte">
    {@render feld("Deine Klasse", klasse, "Wähle links eine Klasse.")}
    {@render feld("Vorschau", blick, "Fahr mit der Maus über eine Klasse oder Unterklasse.", "vorschau")}
    {@render feld("Deine Unterklasse", unterklasse, klasse ? "Und jetzt rechts eine Unterklasse." : "Kommt nach der Klasse.")}
  </div>
  <section aria-label="Unterklassen">
    <h3>Unterklassen</h3>
    <Wahlknoepfe titel="Unterklassen" eintraege={unterklassen} gewaehlt={unterklasse ? [unterklasse.id] : []} onwahl={(e) => ((blickK = null), onunterklasse(e))} nichts={klasse ? undefined : "Erscheinen, sobald eine Klasse gewählt ist."} bind:angesehen={() => blickU, (x) => ((blickU = x), (blickK = null))} />
  </section>
</div>

<style>
  .klassenwahl {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.25fr) minmax(0, 1fr);
    gap: var(--abstand-4);
    height: max(34em, 62vh);
  }
  section {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  /* Hier füllen die Listen ihre Spalte, statt für sich zu enden. */
  section > :global(.liste) {
    flex: 1;
  }
  section > :global(.liste .rolle) {
    max-height: none;
  }
  .mitte {
    display: grid;
    grid-template-rows: 1fr 1.3fr 1fr;
    gap: var(--abstand-3);
    min-height: 0;
  }
  article {
    min-height: 0;
    padding: var(--abstand-3);
    overflow-y: auto;
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .vorschau {
    border-style: dashed;
  }
  h3,
  h4,
  p {
    margin: 0;
  }
  h3 {
    margin-bottom: var(--abstand-2);
    font-size: var(--text-gross);
  }
  h4 {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
    margin-bottom: var(--abstand-2);
    font-size: var(--text-gross);
  }
  h4 span {
    font-size: var(--text-klein);
    font-weight: 400;
  }
  @container blatt (max-width: 52rem) {
    .klassenwahl {
      grid-template-columns: minmax(0, 1fr);
      height: auto;
    }
    section > :global(.liste .rolle) {
      max-height: 20em;
    }
    .mitte {
      grid-template-rows: repeat(3, 12em);
      order: 1;
    }
  }
</style>
