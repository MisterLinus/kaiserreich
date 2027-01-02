<script lang="ts" module>
  /** Ein Zugang mit allem, was an ihm steht. */
  export type Zugang = { id: string; titel: string; satz: string; x?: number; y?: number; schild_x?: number; schild_y?: number };
</script>

<script lang="ts">
  // Eine Startseite als Szene (0.6.17): ein großes Bild, auf dem die Zugänge
  // einer Kampagne liegen. Jeder Punkt sitzt in Tausendsteln auf dem Bild und
  // damit in jeder Größe auf demselben Gegenstand. Was keinen Punkt hat, steht
  // links in der Liste. In einem schmalen Fenster stehen alle unter dem Bild.
  let { bild, name, zeilen = "", zugaenge, onoeffne, onort }: {
    bild: string;
    name: string;
    zeilen?: string;
    zugaenge: Zugang[];
    onoeffne: (id: string) => void;
    /** Beim Bearbeiten: Ein Klick auf das Bild nennt den Ort in Tausendsteln. */
    onort?: (x: number, y: number) => void;
  } = $props();
  const liegt = (z: Zugang) => !!(z.x || z.y);
  const drauf = $derived(zugaenge.filter(liegt).map((z) => ({ ...z, x: z.x ?? 0, y: z.y ?? 0, sx: z.schild_x || z.schild_y ? (z.schild_x ?? 0) : Math.min(900, (z.x ?? 0) + 90), sy: z.schild_x || z.schild_y ? (z.schild_y ?? 0) : (z.y ?? 0) })));
  const liste = $derived(zugaenge.filter((z) => !liegt(z)));
  function klick(e: MouseEvent) {
    if (!onort) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    onort(Math.round(((e.clientX - r.left) / r.width) * 1000), Math.round(((e.clientY - r.top) / r.height) * 1000));
  }
</script>

<div class="szene">
<div class="innen">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="bild" class:setzt={!!onort} onclick={klick}>
    <img src={bild} alt="" draggable="false" />
    <svg class="faeden" viewBox="0 0 1000 1000" preserveAspectRatio="none" aria-hidden="true">
      {#each drauf as z (z.id)}<line x1={z.x} y1={z.y} x2={z.sx} y2={z.sy} vector-effect="non-scaling-stroke" />{/each}
    </svg>
    {#each drauf as z (z.id)}
      <button type="button" class="ort" style:--x="{z.x / 10}%" style:--y="{z.y / 10}%" style:--sx="{z.sx / 10}%" style:--sy="{z.sy / 10}%" onclick={() => onort ?? onoeffne(z.id)}>
        <span class="punkt" aria-hidden="true"></span>
        <span class="schild"><b>{z.titel}</b>{#if z.satz}<span>{z.satz}</span>{/if}</span>
      </button>
    {/each}
  </div>
  <div class="links">
    <h2>{name || "Ohne Namen"}</h2>
    {#if zeilen}<p>{zeilen}</p>{/if}
    {#each liste as z, i (z.id)}
      <button type="button" class="eintrag" class:haupt={!i} onclick={() => onoeffne(z.id)}><b>{z.titel}</b>{#if z.satz}<span>{z.satz}</span>{/if}</button>
    {/each}
  </div>
</div>
</div>

<style>
  .szene {
    container-type: inline-size;
    position: relative;
    overflow: hidden;
    border-radius: var(--ecke-2);
    background: var(--k-szene);
    color: var(--k-bannertext);
  }
  .bild {
    position: relative;
  }
  .bild::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, var(--k-szene), transparent 46%);
    opacity: 0.72;
    pointer-events: none;
  }
  .setzt {
    cursor: crosshair;
  }
  img {
    display: block;
    width: 100%;
  }
  .faeden {
    position: absolute;
    z-index: 1;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  line {
    stroke: var(--stern-feuer);
    stroke-width: 1.5;
    opacity: 0.75;
  }
  button {
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  /* Der Knopf selbst hat keine Fläche: Klickbar sind Punkt und Schild. */
  .ort {
    position: absolute;
    z-index: 2;
    inset: 0;
    padding: 0;
    outline: none;
    pointer-events: none;
  }
  .ort > span {
    pointer-events: auto;
  }
  .setzt .ort > span {
    pointer-events: none;
  }
  .punkt,
  .schild {
    position: absolute;
    z-index: 2;
    transform: translate(-50%, -50%);
  }
  .punkt {
    left: var(--x);
    top: var(--y);
    width: max(2.6cqi, 44px);
    height: max(2.6cqi, 44px);
    border-radius: 50%;
    background: radial-gradient(circle, var(--k-bannertext) 0 14%, var(--stern-feuer) 24%, transparent 62%);
    animation: atmet 4.5s ease-in-out infinite;
  }
  :global([data-bewegung="aus"]) .punkt {
    animation: none;
  }
  .schild {
    left: var(--sx);
    top: var(--sy);
    display: flex;
    flex-direction: column;
    padding: 0.4em 0.8em;
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--k-szene) 88%, transparent);
    font-size: clamp(0.85rem, 1cqi, 1.3rem);
    line-height: 1.25;
    white-space: nowrap;
  }
  .schild b,
  .eintrag b {
    font-family: var(--k-schrift);
    font-size: 1.3em;
    font-weight: 500;
  }
  .ort:hover .schild,
  .ort:focus-visible .schild {
    border-color: var(--stern-feuer);
  }
  .ort:focus-visible .punkt,
  .eintrag:focus-visible {
    outline: 3px solid var(--stern-feuer);
    outline-offset: 2px;
  }
  .links {
    position: absolute;
    z-index: 2;
    left: 4.4%;
    bottom: 6%;
    width: min(24%, 24rem);
    min-width: 15rem;
    display: flex;
    flex-direction: column;
    font-size: clamp(0.95rem, 1.15cqi, 1.5rem);
  }
  h2,
  p {
    margin: 0;
  }
  h2 {
    color: inherit;
    font-family: var(--k-schrift);
    font-size: clamp(2rem, 4cqi, 5rem);
    font-weight: 500;
    line-height: 1.1;
    white-space: nowrap;
  }
  p {
    margin: 0.3em 0 1em;
    white-space: pre-line;
  }
  .eintrag {
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-height: var(--ziel);
    padding: 0.6em 0.1em;
    border-bottom: var(--rahmen) solid color-mix(in oklab, var(--stern-feuer) 45%, transparent);
  }
  .eintrag b {
    font-size: 1.1em;
  }
  .eintrag:hover b {
    text-decoration: underline;
    text-underline-offset: 5px;
  }
  .eintrag.haupt {
    margin-bottom: 0.3em;
    padding: 0.7em 1em;
    border: 0;
    border-radius: var(--ecke-1);
    background: var(--stern-feuer);
    color: var(--k-szene);
  }
  /* Schmal: Punkte und Schilder hätten keinen Platz. Alles steht als Liste unter dem Bild. */
  @container (max-width: 900px) {
    .bild:not(.setzt) .faeden,
    .bild:not(.setzt) .punkt {
      display: none;
    }
    .innen {
      display: flex;
      flex-direction: column;
    }
    /* Erst das Bild, dann Titel und Liste, dann die Zugänge vom Bild. */
    .bild:not(.setzt) {
      display: contents;
    }
    .bild::after {
      display: none;
    }
    .links {
      order: 1;
      position: static;
      width: auto;
      padding: var(--abstand-4) var(--abstand-4) 0;
    }
    h2 {
      white-space: normal;
    }
    .bild:not(.setzt) .ort {
      order: 2;
      position: static;
      pointer-events: auto;
      display: block;
      width: 100%;
      padding: 0.2em var(--abstand-4);
    }
    .bild:not(.setzt) .schild {
      position: static;
      transform: none;
      padding: 0.7em 0;
      border: 0;
      border-bottom: var(--rahmen) solid color-mix(in oklab, var(--stern-feuer) 45%, transparent);
      border-radius: 0;
      background: none;
      font-size: 1rem;
      white-space: normal;
    }
  }
  @keyframes atmet {
    50% {
      opacity: 0.6;
      scale: 0.88;
    }
  }
</style>
