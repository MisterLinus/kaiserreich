<script lang="ts">
  // Fächer in einer Lederrolle (0.6.12): geprägtes Leder, darin eine Reihe von
  // Fächern. In einem belegten Fach steckt das Bild des Gegenstands. Fährt man
  // darüber oder wählt es an, hebt er sich, und eine Karte nennt, was er ist.
  // Das Leder ist der Hintergrund des Werkzeugs, eine Datei der Kampagne.
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { klaenge } from "../../lib/klaenge.svelte";
  import type { Werkzeug, Werkzeugzeile } from "../../lib/kern";
  import { STILLE_ANGABEN } from "../../lib/zeichen";

  let { kampagne, werkzeug: w }: { kampagne: string; werkzeug: Werkzeug } = $props();
  const zeilen = $derived(w.zeilen ?? []);
  $effect(() => {
    kampagnen.hole(kampagne, w.bild);
    for (const z of zeilen) kampagnen.hole(kampagne, z.bild);
  });
  const bild = (name: string | undefined) => kampagnen.datei(kampagne, name);
  const anzahl = $derived(Math.max(w.anzahl ?? 0, ...zeilen.map((z) => z.platz ?? 0), 1));
  const spalten = $derived(Math.min(10, anzahl));
  const reihen = $derived(Math.ceil(anzahl / spalten));
  const faecher = $derived(Array.from({ length: anzahl }, (_, i) => ({ nr: i + 1, z: zeilen.find((z) => z.platz === i + 1) })));
  const belegt = $derived(faecher.filter((f) => f.z).length);
  const leder = $derived(bild(w.bild));
  /** Das Fach unter dem Zeiger, und das angewählte: Das bleibt, bis man es schließt. */
  let ueber = $state<number | null>(null);
  let fest = $state<number | null>(null);
  const offen = $derived(faecher.find((f) => f.nr === (ueber ?? fest) && f.z));
  const angaben = (z: Werkzeugzeile) => (z.felder ?? []).filter((f) => !STILLE_ANGABEN.has(f.id.toLowerCase()) && f.wert);
  /** Die Karte steht über ihrem Fach, ohne über den Rand zu ragen. */
  const kartenort = (nr: number) => `${Math.min(78, Math.max(22, (((nr - 1) % spalten) + 0.5) * (83 / spalten) + 8.5))}%`;
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (fest = null)} />

<div class="tisch">
  <header>
    <h3>{w.name || "Rolle"}</h3>
    {#if w.text}<p class="unter">{w.text}</p>{/if}
    <p class="zahl">{belegt} von {anzahl} Fächern belegt{w.stand ? ` · Stand: ${w.stand}` : ""}</p>
  </header>
  <div class="rollt">
    <div class="leder" class:ohne={!leder} style:background-image={leder ? `url("${leder}")` : null}>
      <div class="faecher" style:--spalten={spalten} style:--reihen={reihen}>
        {#each faecher as f (f.nr)}
          {#if f.z}
            <button type="button" class="fach voll" class:offen={offen?.nr === f.nr} aria-expanded={fest === f.nr} aria-label={`Fach ${f.nr}: ${f.z.name || "Ohne Namen"}`} onpointerenter={() => (ueber = f.nr)} onpointerleave={() => (ueber = null)} onfocus={() => (ueber = f.nr)} onblur={() => (ueber = null)} onclick={() => ((fest = fest === f.nr ? null : f.nr), fest && klaenge.spiele("fach"))}>
              <span class="mund"></span>
              {#if bild(f.z.bild)}<img class="ding" src={bild(f.z.bild)} alt="" draggable="false" />{:else}<span class="ding ersatz">{(f.z.name || "?").slice(0, 1)}</span>{/if}
              <span class="tasche" style:background-image={leder ? `url("${leder}")` : null}></span>
              <span class="nr">{f.nr}</span>
            </button>
          {:else}
            <span class="fach" aria-label={`Fach ${f.nr}: leer`}><span class="mund"></span><span class="tasche" style:background-image={leder ? `url("${leder}")` : null}></span><span class="nr">{f.nr}</span></span>
          {/if}
        {/each}
      </div>
      {#if offen?.z}
        <div class="karte" role="status" style:left={kartenort(offen.nr)}>
          <h4>{offen.z.name || "Ohne Namen"}</h4>
          {#if offen.z.text}<div><span class="was">Wofür</span><p>{offen.z.text}</p></div>{/if}
          {#if offen.z.spaeter}<p>{offen.z.spaeter}</p>{/if}
          {#each angaben(offen.z) as a (a.id)}<p class="angabe"><span class="was">{a.id}</span> {a.wert}</p>{/each}
        </div>
      {/if}
    </div>
  </div>
  <p class="hinweis">{belegt ? "Fahr über ein Werkzeug oder wähle es an, um zu lesen, was es ist." : "Noch steckt nichts in der Rolle."}</p>
</div>

<style>
  .tisch {
    padding: var(--abstand-5) var(--abstand-3);
    border-radius: var(--ecke-1);
    background: radial-gradient(80% 70% at 50% 45%, var(--leder-2) 0%, var(--rolle-tisch) 75%);
    color: var(--rolle-tinte);
    font-family: var(--schrift-titel);
  }
  header {
    display: grid;
    gap: var(--abstand-1);
    margin-bottom: var(--abstand-4);
    text-align: center;
  }
  h3 {
    margin: 0;
    font-size: clamp(1.6rem, 4.6vw, 2.5rem);
    font-weight: 600;
    letter-spacing: 0.16em;
    color: var(--rolle-gold);
  }
  .unter,
  .zahl,
  .hinweis {
    margin: 0;
    color: var(--rolle-leise);
  }
  .unter,
  .hinweis {
    font-style: italic;
  }
  .zahl {
    font-size: var(--text-klein);
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.04em;
  }
  .hinweis {
    margin-top: var(--abstand-2);
    text-align: center;
  }
  .rollt {
    overflow-x: auto;
    padding: 0.6rem 0.25rem 1.5rem;
  }
  .leder {
    position: relative;
    width: 100%;
    min-width: 42rem;
    aspect-ratio: 1672 / 941;
    border-radius: 0.6rem;
    background-position: center;
    background-size: 100% 100%;
    background-repeat: no-repeat;
    box-shadow: 0 1.5rem 3rem var(--rolle-schatten), 0 0.25rem 0.75rem var(--rolle-schatten);
  }
  /* Ohne eigenes Bild: schlichtes Leder mit einer Naht. */
  .leder.ohne {
    background: linear-gradient(160deg, var(--leder-1), var(--leder-2));
    outline: 2px dashed var(--leder-naht);
    outline-offset: -1rem;
  }
  .faecher {
    position: absolute;
    left: 8.5%;
    right: 8.5%;
    top: 17%;
    bottom: 9%;
    display: grid;
    grid-template-columns: repeat(var(--spalten, 10), minmax(0, 1fr));
    grid-template-rows: repeat(var(--reihen, 1), minmax(0, 1fr));
    gap: 10% 1.3%;
  }
  .fach {
    position: relative;
    border: 0;
    padding: 0;
    margin: 0;
    background: none;
    color: inherit;
    font: inherit;
    outline: none;
  }
  .fach.voll {
    cursor: pointer;
  }
  .mund {
    position: absolute;
    left: 4%;
    right: 4%;
    top: 44%;
    height: 10%;
    border-radius: 50% 50% 0 0 / 100% 100% 0 0;
    background: radial-gradient(ellipse at 50% 100%, var(--rolle-schatten), transparent 72%);
    z-index: 1;
  }
  .ding {
    position: absolute;
    left: 50%;
    bottom: 6%;
    transform: translateX(-50%);
    max-width: 160%;
    max-height: 140%;
    width: auto;
    height: auto;
    z-index: 2;
    filter: drop-shadow(0 4px 4px var(--rolle-schatten));
    transition: transform 0.35s cubic-bezier(0.2, 0.8, 0.2, 1), filter 0.35s;
  }
  .ersatz {
    bottom: 40%;
    font-size: var(--text-gross);
    color: var(--rolle-gold);
  }
  .tasche {
    position: absolute;
    left: 0;
    right: 0;
    top: 50%;
    bottom: 0;
    z-index: 3;
    border-radius: 6px 6px 14px 14px;
    background-color: var(--leder-fach);
    background-position: 50% 50%;
    background-size: 1100% 220%;
    background-repeat: no-repeat;
    box-shadow: inset 0 10px 14px -6px var(--rolle-schatten), inset 0 -6px 10px var(--rolle-schatten), 0 6px 10px var(--rolle-schatten);
  }
  .fach:nth-child(odd) .tasche {
    background-position: 20% 40%;
  }
  .fach:nth-child(3n) .tasche {
    background-position: 75% 60%;
  }
  .tasche::before {
    content: "";
    position: absolute;
    inset: 6px;
    border: 1.5px dashed var(--rolle-gold-leise);
    border-radius: 4px 4px 10px 10px;
  }
  .nr {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 12%;
    z-index: 4;
    text-align: center;
    font-size: clamp(0.7rem, 1.3vw, 0.95rem);
    letter-spacing: 0.1em;
    color: var(--rolle-gold-leise);
  }
  .voll .nr {
    color: var(--rolle-gold);
  }
  .voll:hover .ding,
  .voll:focus-visible .ding,
  .voll.offen .ding {
    transform: translateX(-50%) translateY(-14%);
    filter: drop-shadow(0 8px 10px var(--rolle-schatten)) drop-shadow(0 0 12px var(--rolle-gold-leise));
  }
  .voll:focus-visible .tasche::before,
  .voll.offen .tasche::before {
    border-color: var(--rolle-gold);
    border-style: solid;
  }
  .karte {
    position: absolute;
    top: 2%;
    z-index: 20;
    width: min(19rem, 60%);
    transform: translateX(-50%);
    display: grid;
    gap: 0.55rem;
    padding: 1rem 1.1rem;
    background: var(--rolle-karte);
    color: var(--rolle-tinte);
    border: 1px solid var(--rolle-gold-leise);
    border-radius: 6px;
    box-shadow: 0 0.9rem 2.1rem var(--rolle-schatten);
    pointer-events: none;
    text-align: left;
  }
  .karte h4 {
    margin: 0;
    font-weight: 600;
    letter-spacing: 0.06em;
    color: var(--rolle-gold);
  }
  .karte p {
    margin: 0;
    line-height: 1.35;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .was {
    font-size: var(--text-klein);
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: var(--rolle-gold-leise);
  }
  .angabe {
    font-size: var(--text-klein);
    color: var(--rolle-leise);
  }
</style>
