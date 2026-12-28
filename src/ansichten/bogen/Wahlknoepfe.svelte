<script module lang="ts">
  import type { Snippet } from "svelte";
  import type { Regeleintrag } from "../../lib/kern";
  export type Listenteile = {
    titel: string;
    eintraege: Regeleintrag[];
    gewaehlt: string[];
    onwahl: (e: Regeleintrag) => void;
    kurz?: (e: Regeleintrag) => string;
    /** Eine Zahl rechts am Rand, bei Waffen die Attacke (0.6.4). */
    rand?: (e: Regeleintrag) => number | null;
    /** Was diese Zahl ist. */
    randname?: string;
    /** Was man gerade nur ansieht, `null` sobald man weiterzieht (0.6.4). */
    onblick?: (e: Regeleintrag | null) => void;
    /** Alle, auch die gerade weggefilterten: Gewähltes bleibt rechts stehen (0.6.3). */
    auch?: Regeleintrag[];
    filter?: Snippet;
    /** Warum gerade nichts Weiteres geht. Dann bleibt nur, Gewähltes zurückzunehmen (0.6.4). */
    voll?: string;
    /** Was dasteht, wenn es nichts auszusuchen gibt. */
    nichts?: string;
    /** Warum sich ein Eintrag gerade nicht wählen lässt (0.6.11). Gewähltes lässt sich immer zurücknehmen. */
    gesperrt?: (e: Regeleintrag) => string | null;
  };
</script>

<script lang="ts">
  // Die Liste zum Aussuchen: suchen, ansehen, wählen (0.6.2, seit 0.6.4 für sich).
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { gruppenname, passt, ton } from "../../lib/regelwerk";
  import Fenster from "./Fenster.svelte";

  let { titel, eintraege, gewaehlt, onwahl, kurz = (e) => e.text ?? "", rand, randname = "Attacke", onblick, auch, filter, voll = "", nichts = "Dazu steht noch nichts im Regelwerk.", gesperrt, angesehen = $bindable(null) }: Listenteile & { angesehen?: string | null } = $props();
  let suche = $state("");
  /** Dieselbe Liste groß in einem Fenster, zum Überblicken und Wählen. */
  let offen = $state(false);
  // Im großen Fenster ist das, was daneben steht, verdeckt.
  function sieh(e: Regeleintrag, imFenster: boolean) {
    if (imFenster) return;
    angesehen = e.id;
    onblick?.(e);
  }
  $effect(() => () => onblick?.(null));
  const gruppen = $derived.by(() => {
    const aus = new Map<string, Regeleintrag[]>();
    for (const e of eintraege.filter((e) => !suche.trim() || passt(e, suche.trim()))) {
      const g = gruppenname(e.gruppe, buch.finde);
      aus.set(g, [...(aus.get(g) ?? []), e]);
    }
    return [...aus];
  });
</script>

{#snippet kopf(imFenster: boolean)}
  <div class="filter">
    {#if (auch ?? eintraege).length > 12}<Textfeld beschriftung={`${titel} suchen`} type="search" bind:wert={suche} placeholder="Name oder Wort im Text" />{/if}
    {@render filter?.()}
    {#if !imFenster && (auch ?? eintraege).length > 8}<Knopf art="still" aria-haspopup="dialog" aria-label={`Alle anzeigen: ${titel}`} onclick={() => ((angesehen = null), (offen = true))}>Alle anzeigen</Knopf>{/if}
  </div>
{/snippet}

{#snippet moeglichkeiten(imFenster: boolean)}
  {#each gruppen as [g, liste] (g)}
    {#if g}<h4>{g}</h4>{/if}
    <div class="gruppe">
      {#each liste as e (e.id)}
        {@const n = rand?.(e) ?? null}
        {@const grund = gewaehlt.includes(e.id) ? null : (gesperrt?.(e) ?? null)}
        {@const zu = (!!voll && !gewaehlt.includes(e.id)) || !!grund}
        <button type="button" data-ton={ton(e)} disabled={zu} title={grund ?? (zu ? voll : undefined)} aria-pressed={gewaehlt.includes(e.id)} onclick={() => ((angesehen = null), onwahl(e))} onmouseenter={() => sieh(e, imFenster)} onfocus={() => sieh(e, imFenster)} onmouseleave={() => onblick?.(null)} onblur={() => onblick?.(null)}>
          <span class="name">{e.name}</span>
          {#if kurz(e)}<span class="kurz">{kurz(e)}</span>{/if}
          {#if grund}<span class="kurz grund">Nicht wählbar. {grund}</span>{/if}
          {#if n !== null}<span class="rand"><strong>{n}</strong> {randname}</span>{/if}
        </button>
      {/each}
    </div>
  {:else}
    <p class="leise">{suche.trim() || (auch && auch.length > eintraege.length) ? "Hier passt nichts dazu." : nichts}</p>
  {/each}
{/snippet}

<div class="liste">
  {@render kopf(false)}
  <div class="rolle">{@render moeglichkeiten(false)}</div>
</div>

{#if offen}
  <Fenster ganz {titel} onschliessen={() => (offen = false)}>
    {@render kopf(true)}
    {#if voll}<p class="leise" aria-live="polite">{voll}</p>{/if}
    <div class="alle">{@render moeglichkeiten(true)}</div>
    {#snippet fuss()}<Knopf art="haupt" onclick={() => (offen = false)}>Fertig</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  .liste {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  h4,
  p {
    margin: 0;
  }
  .filter {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  .filter > :global(:first-child) {
    flex: 1 1 10em;
  }
  .rolle {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 26em;
    margin-top: var(--abstand-2);
    padding: 2px;
    overflow-y: auto;
  }
  .gruppe {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .alle .gruppe {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: var(--abstand-2);
  }
  .alle .kurz {
    -webkit-line-clamp: none;
    line-clamp: none;
  }
  .alle h4 {
    margin: var(--abstand-3) 0 var(--abstand-1);
    color: var(--akzent-text);
  }
  .rolle h4 {
    margin: var(--abstand-2) 0 0;
    color: var(--akzent-text);
    font-size: var(--text-klein);
  }
  button {
    flex: none;
    display: flex;
    flex-direction: column;
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3);
    justify-content: center;
    border: var(--rahmen) solid transparent;
    border-left: 4px solid transparent;
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .grund {
    font-style: italic;
  }
  button:disabled {
    opacity: 0.55;
    cursor: default;
  }
  button:hover:not(:disabled) {
    border-color: var(--bogen-linie);
  }
  /* Mit Aktionsart gilt deren Farbe, siehe design.css. */
  button[data-ton] {
    border-left-color: var(--ton);
    background: color-mix(in oklab, var(--ton) 15%, var(--bogen-feld));
  }
  button[aria-pressed="true"] {
    border-color: var(--bogen-linie);
    border-left-color: var(--bogen-siegel);
    background: color-mix(in oklab, var(--bogen-messing-hell) 26%, var(--flaeche-1));
  }
  button[aria-pressed="true"] .name::before {
    content: "✓ ";
  }
  /* Rechts am Rand, über beide Zeilen. */
  button:has(> .rand) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-content: center;
    column-gap: var(--abstand-3);
  }
  .rand {
    grid-column: 2;
    grid-row: 1 / span 2;
    align-self: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    color: var(--text-leise);
    font-size: var(--text-klein);
    line-height: 1.1;
  }
  .rand strong {
    color: var(--text);
    font-size: 1.5rem;
  }
  .name {
    font-weight: 600;
  }
  .kurz {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
</style>
