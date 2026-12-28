<script lang="ts">
  // Die Gedenkseite eines besonderen Grabs (0.6.17): Der Moment, auf den ein
  // Leben hinauslief, füllt die Seite. Links stehen Bildnis, Zitate und bis zu
  // fünf Dinge, von dort geht es zum Artikel und, mit Blume, zum Bogen.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Figur from "../ansichten/welt/Figur.svelte";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { AKTEN, festseite, friedhofseite } from "../lib/seiten";
  import { spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { konto, grab }: { konto: string; grab: string } = $props();
  const z = holeZustand();
  $effect(() => welt.oeffne());
  const s = $derived(welt.von(konto));
  const g = $derived(s?.graeber.find((x) => x.id === grab));
  const d = $derived(g?.gedenken);
  $effect(() => welt.holeBild("", d?.szene ?? ""));
  const szene = $derived(welt.bild("", d?.szene ?? ""));
</script>

{#if welt.fehler}<div class="rand"><Hinweis art="fehler">{welt.fehler}</Hinweis></div>
{:else if !welt.stand}<p class="rand leise">Das Grab wird geladen …</p>
{:else if !g || !d}
  <div class="rand"><Hinweis art="warnung">Dieses Grab gibt es nicht (mehr).</Hinweis>{#if s}<Knopf onclick={() => z.flaeche.zeige(friedhofseite(konto))}>Zum Friedhof</Knopf>{/if}</div>
{:else}
  <article class="gedenken" class:ohne={!szene} aria-label={`Gedenken an ${g.name}`}>
    {#if szene}<img class="szene" src={szene} alt="" draggable="false" />{/if}
    <div class="schleier"></div>
    <div class="text">
      <button type="button" class="weg" onclick={() => z.flaeche.zeige(friedhofseite(konto))}>‹ Zum Friedhof</button>
      <header>
        <span class="bildnis"><Figur rund wer={g.bogen || g.id} name={g.name} bild={g.bild} artikel={g.artikel} /></span>
        <div>
          <h1>{g.name}</h1>
          {#if g.todestag}<p class="tag">† {g.todestag}</p>{/if}
        </div>
      </header>
      {#each d.zitate ?? [] as q (q.id)}
        {#if q.text.trim()}<blockquote><p>„{q.text.trim()}“</p>{#if q.quelle}<footer>{q.quelle}</footer>{/if}</blockquote>{/if}
      {/each}
      {#if d.dinge?.length}
        <ul>
          {#each d.dinge as x (x.id)}
            <li>
              {#if x.artikel}<button type="button" class="ding" onclick={() => seitenblick.zeige(x.artikel!)}>{x.name}</button>{:else}<strong>{x.name}</strong>{/if}
              {#if x.text}<span>{x.text}</span>{/if}
            </li>
          {/each}
        </ul>
      {/if}
      <nav>
        {#if g.artikel}<Knopf onclick={() => seitenblick.zeige(g.artikel)}>Zum Wikiartikel</Knopf>{/if}
        {#if g.blume && (g.datei || g.fassung)}<Knopf onclick={() => z.flaeche.zeige(festseite(g.bogen, g.fassung, g.datei))}>Den Bogen ansehen</Knopf>{/if}
        {#if z.darfRegeln}<Knopf art="still" onclick={() => z.flaeche.zeige(AKTEN)}>Einrichten</Knopf>{/if}
      </nav>
      {#if z.darfRegeln && !d.frei}<p class="nur">Noch nicht freigegeben: Diese Seite siehst nur du.</p>{/if}
    </div>
  </article>
{/if}

<style>
  .rand {
    display: grid;
    justify-items: start;
    gap: var(--abstand-3);
    margin: 0;
    padding: var(--abstand-4);
  }
  .leise {
    color: var(--text-leise);
  }
  .gedenken {
    /* Eigene Farben: Auf der Szene ist es in jedem Design dunkel. */
    color-scheme: dark;
    container-type: inline-size;
    position: relative;
    isolation: isolate;
    min-height: calc(100vh - 6rem);
    display: grid;
    align-items: center;
    overflow: hidden;
    background: var(--gedenk-grund);
    color: var(--rolle-tinte);
    font-family: var(--schrift-titel);
  }
  .szene {
    position: absolute;
    z-index: -2;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 70% 50%;
    animation: naht 14s ease-out both;
  }
  @keyframes naht {
    from {
      transform: scale(1.05);
      opacity: 0;
    }
    12% {
      opacity: 1;
    }
  }
  .schleier {
    position: absolute;
    z-index: -1;
    inset: 0;
    background: linear-gradient(90deg, var(--gedenk-grund) 0, var(--gedenk-schleier) 32%, transparent 58%);
    pointer-events: none;
  }
  /* Ohne Szene steht der nächtliche Park weich dahinter. */
  .ohne .schleier {
    background: linear-gradient(90deg, var(--gedenk-grund) 10%, var(--gedenk-schleier)), var(--friedhof-park) center / cover;
  }
  .text {
    display: grid;
    gap: 1.1rem;
    width: min(100%, max(24rem, 35cqw));
    box-sizing: border-box;
    padding: 1.6rem 1.5rem 1.6rem 2.6rem;
    text-shadow: 0 1px 0.4rem var(--gedenk-grund);
  }
  .weg {
    justify-self: start;
    padding: 0.2rem 0;
    border: 0;
    background: none;
    color: var(--rolle-leise);
    font: inherit;
    cursor: pointer;
  }
  .weg:hover,
  .weg:focus-visible {
    color: var(--rolle-gold);
  }
  header {
    display: flex;
    align-items: center;
    gap: 1.2rem;
  }
  .bildnis {
    flex: none;
    width: 7rem;
    height: 7rem;
    border: 2px solid var(--rolle-gold-leise);
    border-radius: 50%;
    box-shadow: 0 0 1.6rem var(--rolle-schatten);
  }
  .bildnis :global(.figur) {
    background: var(--rolle-karte);
    color: var(--rolle-gold);
    font-size: 2.4rem;
  }
  h1 {
    margin: 0;
    color: var(--rolle-gold);
    font-size: clamp(1.7rem, 3cqw, 3rem);
    line-height: 1.1;
    overflow-wrap: anywhere;
  }
  .tag {
    margin: 0.3rem 0 0;
    color: var(--rolle-leise);
  }
  blockquote {
    margin: 0;
    padding-left: 1rem;
    border-left: 2px solid var(--rolle-gold-leise);
    font-style: italic;
    font-size: clamp(1.05rem, 1.35cqw, 1.45rem);
    line-height: 1.45;
  }
  blockquote p {
    margin: 0;
  }
  blockquote footer {
    margin-top: 0.3rem;
    color: var(--rolle-leise);
    font-size: 0.82em;
    font-style: normal;
  }
  ul {
    display: grid;
    gap: 0.65rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    gap: 0.1rem;
    font-size: clamp(1rem, 1.05cqw, 1.3rem);
    line-height: 1.4;
  }
  li strong,
  .ding {
    color: var(--rolle-gold);
    font-weight: 600;
  }
  .ding {
    justify-self: start;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    font-weight: 600;
    text-align: left;
    text-decoration: underline;
    text-decoration-color: var(--rolle-gold-leise);
    text-underline-offset: 0.2em;
    cursor: pointer;
  }
  .ding:hover,
  .ding:focus-visible {
    text-decoration-color: currentColor;
  }
  nav {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    font-family: var(--schrift-text);
    text-shadow: none;
  }
  .nur {
    margin: 0;
    color: var(--rolle-leise);
    font-size: 0.9rem;
  }
  /* Schmal steht die Szene oben, der Text darunter. */
  @container (max-width: 46rem) {
    .text {
      width: 100%;
      padding: 50cqw 1.2rem 1.6rem;
    }
    .szene {
      height: auto;
      aspect-ratio: 16 / 9;
    }
    .schleier {
      background: linear-gradient(180deg, transparent 0, var(--gedenk-grund) 54cqw);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .szene {
      animation: none;
    }
  }
</style>
