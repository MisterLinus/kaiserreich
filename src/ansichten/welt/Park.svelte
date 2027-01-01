<script lang="ts">
  // Der Park mit den Grabsteinen (0.6.13), zehn je Seite. Seit 0.6.26 steht er
  // am Friedhof eines Spielers und an dem einer abgeschlossenen Kampagne.
  import type { Snippet } from "svelte";
  import Figur from "./Figur.svelte";
  import Sonderstein from "./Sonderstein.svelte";
  import type { Grabsicht } from "../../lib/kern";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { festseite, gedenkseite } from "../../lib/seiten";
  import { aufSeite, platzVon, seitenzahl } from "../../lib/spielerwelt.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";

  type Props = { name: string; graeber: Grabsicht[]; /** Wessen Friedhof die Gedenkseite eines Steins zeigt. */ konto: (g: Grabsicht) => string; /** Ein eigenes Bild statt des gemalten Parks. */ bild?: string | null; /** Steht auf der ersten Seite links unten. */ tafel?: Snippet; rechts?: (e: MouseEvent, g: Grabsicht) => void; onseite?: (steine: Grabsicht[]) => void };
  let { name, graeber, konto, bild = null, tafel, rechts, onseite }: Props = $props();
  const z = holeZustand();
  let gewaehlt = $state(1);
  const seiten = $derived(seitenzahl({ graeber }));
  const seite = $derived(Math.min(gewaehlt, seiten));
  const steine = $derived(aufSeite({ graeber }, seite));
  $effect(() => onseite?.(steine));
</script>

<div class="rollt">
  <section class="park" style:background-image={bild ? `url("${bild}")` : undefined} aria-label={`${name}, Seite ${seite} von ${seiten}`}>
    {#if seite === 1}{@render tafel?.()}{/if}
    {#each steine as g (g.id)}
      {@const p = platzVon(g.nr)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="grab" oncontextmenu={(e) => rechts?.(e, g)} class:besonders={g.besonders} class:eigen={!!g.gedenken} style:left={`${p.x}%`} style:top={`${p.y}%`} style:--gross={p.gross} style:--licht={1.75 - p.gross} style:z-index={Math.round(p.y)}>
        {#snippet stein()}
          <span class="oval"><Figur rund wer={g.bogen || g.id} name={g.name} bild={g.bild} artikel={g.artikel} /></span>
          <span class="name" class:lang={g.name.length > 16}>{g.name}</span>
          {#if g.todestag}<span class="tag">† {g.todestag}</span>{/if}
        {/snippet}
        {#if g.gedenken}<button type="button" class="sonder" aria-label={`${g.name}: Gedenkseite öffnen`} title={g.gedenken.frei ? undefined : "Noch nicht freigegeben, nur du siehst diesen Stein"} onclick={() => z.flaeche.zeige(gedenkseite(konto(g), g.id))}><Sonderstein {g} d={g.gedenken} /></button>
        {:else if g.artikel}<button type="button" class="stein" aria-label={`${g.name}: Artikel öffnen`} onclick={() => seitenblick.zeige(g.artikel)}>{@render stein()}</button>{:else}<div class="stein">{@render stein()}</div>{/if}
        <span class="gras" aria-hidden="true"></span>
        {#if g.blume && (g.datei || g.fassung)}
          <button type="button" class="blume" aria-label={`Den Bogen von ${g.name} ansehen`} title="Den Bogen ansehen" onclick={() => z.flaeche.zeige(festseite(g.bogen, g.fassung, g.datei))}></button>
        {/if}
      </div>
    {/each}
    {#if !graeber.length}<p class="leer">Hier liegt noch niemand.</p>{/if}
    {#if seite > 1}<button type="button" class="pfeil links" aria-label="Vorige Seite" onclick={() => (gewaehlt = seite - 1)}>‹</button>{/if}
    {#if seite < seiten}<button type="button" class="pfeil rechts" aria-label="Nächste Seite" onclick={() => (gewaehlt = seite + 1)}>›</button>{/if}
  </section>
</div>
{#if seiten > 1}<p class="leise mitte">Seite {seite} von {seiten}</p>{/if}

<style>
  .rollt {
    overflow-x: auto;
  }
  .park {
    position: relative;
    /* Die Reihenfolge der Steine gilt nur im Park, nicht für Fenster darüber. */
    isolation: isolate;
    /* Der ganze Park passt ins Fenster, ohne dass unten Steine fehlen. */
    width: min(100%, (100vh - 19rem) * 16 / 9);
    min-width: 46rem;
    margin-inline: auto;
    aspect-ratio: 16 / 9;
    border-radius: var(--ecke-1);
    overflow: hidden;
    box-shadow: var(--schatten-2);
    container-type: inline-size;
    background: var(--friedhof-park) center / cover;
  }
  .grab {
    position: absolute;
    transform: translate(-50%, -100%) scale(var(--gross));
    transform-origin: 50% 100%;
    width: 11.5cqw;
  }
  /* Ein weicher Schatten, sonst schwebt der Stein über der Wiese. */
  .grab::before {
    content: "";
    position: absolute;
    left: 0;
    bottom: -0.7cqw;
    width: 116%;
    height: 1.8cqw;
    background: radial-gradient(closest-side, var(--park-schatten), transparent);
  }
  /* Gemaltes Gras vor dem Fuß (0.6.17): Kein Stein endet mit gerader Kante. */
  .gras {
    position: absolute;
    left: -14%;
    bottom: -0.6cqw;
    width: 128%;
    aspect-ratio: 1000 / 190;
    /* Hinten liegt mehr Licht auf der Wiese als vorn. */
    filter: brightness(var(--licht, 0.8));
    background: var(--friedhof-gras) center / 100% 100% no-repeat;
    pointer-events: none;
  }
  .grab:nth-child(even) .gras {
    transform: scaleX(-1);
  }
  .eigen {
    width: 15cqw;
  }
  .sonder {
    position: relative;
    display: block;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .sonder:hover,
  .sonder:focus-visible {
    outline: none;
    filter: brightness(1.08) drop-shadow(0 0 0.5cqw var(--rolle-gold));
  }
  .stein {
    position: relative;
    box-sizing: border-box;
    width: 100%;
    aspect-ratio: 993 / 1517;
    display: grid;
    justify-items: center;
    align-content: start;
    gap: 0.3cqw;
    padding: 1.2cqw 0.9cqw 0;
    border: 0;
    background: var(--friedhof-stein) center / 100% 100% no-repeat;
    color: var(--park-schrift);
    font-family: var(--schrift-titel);
    text-align: center;
  }
  button.stein {
    cursor: pointer;
  }
  button.stein:hover,
  button.stein:focus-visible {
    outline: none;
    filter: brightness(1.08) drop-shadow(0 0 0.4cqw var(--park-glanz));
  }
  .besonders .stein {
    filter: drop-shadow(0 0 0.5cqw var(--rolle-gold));
  }
  /* Die runde Vertiefung im Stein. */
  .oval {
    width: 4.7cqw;
    height: 4.7cqw;
    margin: 0.65cqw 0 0.9cqw;
  }
  .oval :global(.figur) {
    background: transparent;
    color: var(--park-schrift);
  }
  .name {
    font-size: 1.65cqw;
    font-weight: 600;
    line-height: 1.15;
    overflow-wrap: anywhere;
    hyphens: auto;
  }
  .name.lang {
    font-size: 1.4cqw;
  }
  .tag {
    font-size: max(0.7rem, 1.35cqw);
    line-height: 1.2;
  }
  .blume {
    position: absolute;
    /* Rechts am Fuß, damit sie weder Namen noch Datum verdeckt. */
    left: 82%;
    bottom: -0.9cqw;
    width: 4.2cqw;
    aspect-ratio: 1055 / 1223;
    padding: 0;
    border: 0;
    background: var(--friedhof-blume) center / contain no-repeat;
    transform-origin: 50% 100%;
    cursor: pointer;
  }
  .blume:hover,
  .blume:focus-visible {
    transform: scale(1.15);
    outline: none;
    filter: drop-shadow(0 0 0.5cqw var(--park-glanz));
  }
  p.mitte {
    text-align: center;
  }
  .pfeil {
    border: 0;
    background: none;
    color: inherit;
    font-size: 2cqw;
    line-height: 1;
    cursor: pointer;
  }
  .pfeil {
    position: absolute;
    top: 45%;
    z-index: 200;
    width: 4cqw;
    height: 6cqw;
    font-size: 4.5cqw;
    border-radius: var(--ecke-1);
    background: var(--urkunde-papier);
    color: var(--urkunde-tinte);
  }
  .links {
    left: 0.4cqw;
    top: 12%;
  }
  .rechts {
    right: 0.4cqw;
  }
  .leer {
    position: absolute;
    left: 50%;
    top: 68%;
    transform: translateX(-50%);
    color: var(--park-schrift);
    font-family: var(--schrift-titel);
  }
  .leise {
    margin: 0;
    color: var(--text-leise);
  }
</style>
