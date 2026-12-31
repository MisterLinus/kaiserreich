<script lang="ts">
  // Die Karte in klein auf der Startseite einer Kampagne (0.6.22): Bild,
  // Provinzfarben, Orte und Figuren. Sie nimmt dieselben Angaben wie die große
  // Karte, bei Spielern also nur, was der Kern ihnen schickt.
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import type { Landkartensicht } from "../../lib/kern";
  import { bilderVon, GANZ, pfad } from "../../lib/landkarte";

  let { kampagne, karte, onoeffne }: { kampagne: string; karte: Landkartensicht; onoeffne: () => void } = $props();
  const bild = (name: string | undefined) => kampagnen.datei(kampagne, name);
  $effect(() => {
    for (const n of bilderVon(karte)) kampagnen.hole(kampagne, n);
  });
  let form = $state(1.5);
  const farbe = $derived(new Map(karte.kartenbesitzer.map((b) => [b.id, b.farbe])));
  const zeichen = $derived(new Map(karte.ortszeichen.map((z) => [z.id, z.bild])));
  const wo = (o: { x: number; y: number }) => `left:${o.x / 100}%;top:${o.y / 100}%`;
</script>

<section>
  <h3>{karte.name || "Karte"}</h3>
  <button type="button" style:--form={form} aria-label={`${karte.name || "Karte"} groß öffnen`} onclick={onoeffne}>
    {#if bild(karte.bild)}<img class="grund" src={bild(karte.bild)} alt="" draggable="false" onload={(e) => { const i = e.currentTarget as HTMLImageElement; if (i.naturalHeight) form = i.naturalWidth / i.naturalHeight; }} />{:else}<span class="fehlt">Das Kartenbild ist noch nicht da.</span>{/if}
    <svg viewBox="0 0 {GANZ} {GANZ}" preserveAspectRatio="none" aria-hidden="true">
      {#each karte.provinzen as p (p.id)}{#if p.umriss.length}<path d={pfad(p.umriss)} fill-rule="evenodd" class:verborgen={p.verborgen} style:--farbe={farbe.get(p.besitzer) || "var(--karte-frei)"} vector-effect="non-scaling-stroke" />{/if}{/each}
    </svg>
    {#each karte.orte as o (o.id)}<span class="ort" class:verborgen={o.verborgen} style={wo(o)} title={o.name}>{#if bild(zeichen.get(o.art))}<img src={bild(zeichen.get(o.art))} alt="" draggable="false" />{:else}<span class="punkt"></span>{/if}</span>{/each}
    {#each karte.pins as p (p.id)}<span class="pin" class:verborgen={p.verborgen} style={wo(p)} title={p.name}>{#if bild(p.bild)}<img src={bild(p.bild)} alt="" draggable="false" />{:else}{(p.name || "?").slice(0, 1)}{/if}</span>{/each}
    <span class="wort">Karte öffnen</span>
  </button>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  h3 {
    margin: 0;
  }
  button {
    position: relative;
    width: min(100%, 26rem * var(--form));
    aspect-ratio: var(--form);
    padding: 0;
    overflow: hidden;
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button:focus-visible {
    outline: 3px solid var(--k-ton);
    outline-offset: 2px;
  }
  .grund,
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  path {
    fill: var(--farbe);
    fill-opacity: 0.42;
    stroke: var(--karte-saum);
    stroke-width: 1.5;
  }
  .ort,
  .pin {
    position: absolute;
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    transform: translate(-50%, -50%);
  }
  .ort img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .punkt {
    width: 0.6rem;
    height: 0.6rem;
    border: 2px solid var(--karte-saum);
    border-radius: 50%;
    background: var(--karte-schrift);
  }
  .pin {
    width: 2rem;
    height: 2rem;
    overflow: hidden;
    border: 2px solid var(--karte-saum);
    border-radius: 50%;
    background: var(--karte-schrift);
    color: var(--karte-saum);
  }
  .pin img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .verborgen {
    opacity: 0.5;
  }
  .fehlt {
    display: block;
    padding: var(--abstand-5);
  }
  .wort {
    position: absolute;
    right: var(--abstand-2);
    bottom: var(--abstand-2);
    padding: var(--abstand-1) var(--abstand-3);
    border-radius: var(--ecke-1);
    background: var(--karte-saum);
    color: var(--karte-schrift);
    font-weight: 600;
  }
  button:hover .wort {
    text-decoration: underline;
    text-underline-offset: 0.15em;
  }
</style>
