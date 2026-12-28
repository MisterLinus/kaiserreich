<script lang="ts">
  // Siegel auf einem Blatt Pergament (0.6.12): eine Urkunde mit Kopf, Text und
  // den Siegeln in ihren Gruppen. Ein vergebenes Siegel ist ein Klecks Wachs
  // mit seinem Zeichen, ein offenes ein blasser Kreis. Die Spielleitung setzt
  // ein Siegel mit einem Klick darauf.
  import type { Werkzeug, Werkzeugzeile } from "../../lib/kern";
  import { klaenge } from "../../lib/klaenge.svelte";
  import { gruppenVon } from "../../lib/werkzeug";
  import { ROEMISCH, WACHSRAND, zeichen } from "../../lib/zeichen";

  let { werkzeug: w, onsetze }: { werkzeug: Werkzeug; onsetze?: (z: Werkzeugzeile, stand: string) => void } = $props();
  const zeilen = $derived(w.zeilen ?? []);
  const gruppen = $derived(gruppenVon(w).length ? gruppenVon(w) : [""]);
  const nummer = (z: Werkzeugzeile) => ROEMISCH[zeilen.indexOf(z)] ?? String(zeilen.indexOf(z) + 1);
  const angabe = (z: Werkzeugzeile, name: string) => z.felder?.find((f) => f.id.toLowerCase() === name)?.wert ?? "";
  const stand = (z: Werkzeugzeile) => (z.status === "bestanden" || z.status === "angemeldet" ? z.status : "offen");
  const FOLGE: Record<string, string> = { offen: "angemeldet", angemeldet: "bestanden", bestanden: "offen" };
  const NAMEN: Record<string, string> = { offen: "offen", angemeldet: "angemeldet", bestanden: "vergeben" };
  const satz = (g: string) => w.gruppen?.find((x) => x.id === g)?.wert ?? "";
  const vergeben = $derived(zeilen.filter((z) => z.status === "bestanden").length);
</script>

{#snippet siegel(z: Werkzeugzeile, erste: boolean)}
  {#if stand(z) !== "bestanden"}
    <svg class="siegel" viewBox="0 0 100 100" role="img" aria-label="Siegel noch nicht vergeben">
      <circle class="leer" cx="50" cy="50" r="44" />
      <g class="blass" transform="translate(50 50) scale(.62) translate(-50 -50)">{@html zeichen(angabe(z, "zeichen"))}</g>
    </svg>
  {:else}
    <svg class="siegel wachs" class:blau={!erste} viewBox="0 0 100 100" role="img" aria-label="Siegel vergeben">
      <defs>
        <radialGradient id={`wachs-${z.id}`} cx=".38" cy=".32" r=".8"><stop offset="0" class="w1" /><stop offset=".6" class="w2" /><stop offset="1" class="w3" /></radialGradient>
      </defs>
      <path d={WACHSRAND} fill={`url(#wachs-${z.id})`} />
      <circle class="glanz" cx="50" cy="50" r="33" />
      <circle class="kerbe" cx="50" cy="50" r="29" />
      <g transform="translate(50 50) scale(.58) translate(-50 -50)">
        <g class="tief" transform="translate(1.2 1.8)">{@html zeichen(angabe(z, "zeichen"))}</g>
        <g class="hoch">{@html zeichen(angabe(z, "zeichen"))}</g>
      </g>
    </svg>
  {/if}
{/snippet}

<div class="tisch">
  <article class="blatt" aria-label={w.name || "Urkunde"}>
    <header>
      {#if w.kopf}<div class="kopf">{w.kopf}</div>{/if}
      <h3>{w.name || "Urkunde"}</h3>
      <svg class="schmuck" viewBox="0 0 120 24" width="120" height="24" aria-hidden="true">
        {#each [20, 60, 100] as x (x)}<path transform={`translate(${x - 20} 0)`} d="M20 2 L22.7 9.3 L30.5 9.6 L24.4 14.4 L26.5 21.9 L20 17.6 L13.5 21.9 L15.6 14.4 L9.5 9.6 L17.3 9.3Z" />{/each}
      </svg>
    </header>
    {#if w.text}<p class="text">{w.text}</p>{/if}
    {#each gruppen as g, i (g)}
      {#if g}<h4>{g}</h4>{#if satz(g)}<p class="dazu">{satz(g)}</p>{/if}<div class="linie"></div>{/if}
      <div class="pruefungen" class:klein={i > 0}>
        {#each zeilen.filter((z) => (z.gruppe ?? "") === g) as z (z.id)}
          <div class="pruefung">
            <div class="nummer">{nummer(z)}</div>
            {#if onsetze}
              <button type="button" class="setzen" aria-label={`${z.name || "Siegel"}: ${NAMEN[stand(z)]}. Klick setzt auf ${NAMEN[FOLGE[stand(z)]]}.`} onclick={() => (FOLGE[stand(z)] === "bestanden" && klaenge.spiele("siegel"), onsetze(z, FOLGE[stand(z)]))}>{@render siegel(z, i === 0)}</button>
            {:else}
              {@render siegel(z, i === 0)}
            {/if}
            <div class="name">{z.name || "Ohne Namen"}</div>
            {#if z.text}<div class="was">{z.text}</div>{/if}
            {#if z.spaeter}<div class="beschreibung">{z.spaeter}</div>{/if}
            {#if stand(z) === "bestanden"}
              <div class="stand fest">Gesiegelt{angabe(z, "prüfer") ? ` von ${angabe(z, "prüfer")}` : ""}{angabe(z, "datum") ? ` · ${angabe(z, "datum")}` : ""}</div>
            {:else if stand(z) === "angemeldet"}
              <div class="stand pille">Angemeldet{angabe(z, "angemeldet") ? ` · ${angabe(z, "angemeldet")}` : ""}</div>
            {:else}
              <div class="stand">Noch nicht angemeldet</div>
            {/if}
          </div>
        {/each}
      </div>
    {/each}
    <footer><span>{w.stand ? `Stand: ${w.stand}` : ""}</span><span>{vergeben} von {zeilen.length} Siegeln vergeben</span></footer>
  </article>
</div>

<style>
  .tisch {
    padding: var(--abstand-4) var(--abstand-2);
    background: var(--urkunde-tisch);
    border-radius: var(--ecke-1);
  }
  .blatt {
    position: relative;
    max-width: 58rem;
    margin: 0 auto;
    padding: 2.75rem clamp(1.1rem, 5vw, 3.5rem) 3rem;
    border-radius: var(--ecke-1);
    color: var(--urkunde-tinte);
    background: radial-gradient(130% 100% at 50% 0%, var(--urkunde-papier) 0%, var(--urkunde-papier) 55%, var(--urkunde-papier-2) 100%);
    box-shadow: 0 1.1rem 2.5rem var(--stern-schatten);
    font-family: var(--schrift-titel);
    line-height: 1.5;
  }
  .blatt::before {
    content: "";
    position: absolute;
    inset: 0.9rem;
    border: 1px solid var(--urkunde-rand);
    outline: 1px solid var(--urkunde-rand);
    outline-offset: 4px;
    pointer-events: none;
  }
  header {
    text-align: center;
    display: grid;
    gap: 0.4rem;
    margin-bottom: 1.4rem;
  }
  .kopf {
    font-size: var(--text-klein);
    letter-spacing: 0.3em;
    text-transform: uppercase;
    color: var(--urkunde-leise);
  }
  .blatt header h3 {
    margin: 0;
    font-size: clamp(1.9rem, 6vw, 2.9rem);
    font-weight: 600;
    letter-spacing: 0.14em;
    color: var(--urkunde-tinte);
  }
  .schmuck {
    margin: 0 auto;
    fill: var(--urkunde-gold);
  }
  .text {
    max-width: 58ch;
    margin: 0 auto 1.75rem;
    text-align: center;
    font-size: var(--text-gross);
    white-space: pre-wrap;
  }
  .blatt h4 {
    margin: 1.9rem 0 0.25rem;
    text-align: center;
    font-weight: 400;
    letter-spacing: 0.22em;
    text-transform: uppercase;
    color: var(--urkunde-tinte);
  }
  .dazu {
    margin: 0;
    text-align: center;
    font-style: italic;
    color: var(--urkunde-leise);
  }
  .linie {
    height: 1px;
    max-width: 26rem;
    margin: 0.4rem auto 0.9rem;
    background: linear-gradient(90deg, transparent, var(--urkunde-rand), transparent);
  }
  .pruefungen {
    display: grid;
    gap: 0.9rem;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
  }
  .pruefungen.klein {
    grid-template-columns: repeat(auto-fit, minmax(8rem, 1fr));
  }
  .pruefung {
    display: grid;
    justify-items: center;
    align-content: start;
    text-align: center;
    gap: 0.3rem;
    padding: 0.75rem 0.4rem;
    min-width: 0;
  }
  .nummer {
    font-size: var(--text-klein);
    letter-spacing: 0.2em;
    color: var(--urkunde-leise);
  }
  .siegel {
    width: 6.25rem;
    height: 6.25rem;
    margin: 0.25rem 0;
    display: block;
  }
  .klein .siegel {
    width: 5rem;
    height: 5rem;
  }
  .setzen {
    padding: 0;
    border: 0;
    background: none;
    border-radius: 50%;
    cursor: pointer;
  }
  .setzen:hover .siegel,
  .setzen:focus-visible .siegel {
    transform: scale(1.06);
  }
  .setzen:focus-visible {
    outline: 2px solid var(--urkunde-gold);
    outline-offset: 2px;
  }
  .siegel {
    transition: transform 0.15s ease;
  }
  .leer {
    fill: none;
    stroke: var(--urkunde-rand);
    stroke-width: 1.5;
    stroke-dasharray: 3 5;
  }
  .blass {
    fill: var(--urkunde-rand);
    color: var(--urkunde-rand);
    opacity: 0.75;
  }
  .wachs {
    filter: drop-shadow(0 3px 3px var(--stern-schatten));
  }
  .w1 {
    stop-color: var(--wachs-rot-1);
  }
  .w2 {
    stop-color: var(--wachs-rot-2);
  }
  .w3 {
    stop-color: var(--wachs-rot-3);
  }
  .hoch {
    fill: var(--wachs-rot-4);
    color: var(--wachs-rot-4);
    opacity: 0.9;
  }
  .blau .w1 {
    stop-color: var(--wachs-blau-1);
  }
  .blau .w2 {
    stop-color: var(--wachs-blau-2);
  }
  .blau .w3 {
    stop-color: var(--wachs-blau-3);
  }
  .blau .hoch {
    fill: var(--wachs-blau-4);
    color: var(--wachs-blau-4);
  }
  .tief {
    fill: var(--urkunde-tinte);
    color: var(--urkunde-tinte);
    opacity: 0.3;
  }
  .glanz {
    fill: none;
    stroke: var(--urkunde-papier);
    stroke-width: 2;
    opacity: 0.22;
  }
  .kerbe {
    fill: none;
    stroke: var(--urkunde-tinte);
    stroke-width: 1;
    opacity: 0.25;
  }
  .name {
    font-weight: 600;
    letter-spacing: 0.04em;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
  .was {
    font-style: italic;
    color: var(--urkunde-leise);
    line-height: 1.3;
    overflow-wrap: anywhere;
  }
  .beschreibung {
    line-height: 1.35;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    border-top: 1px solid var(--urkunde-rand);
    padding-top: 0.4rem;
    margin-top: 0.15rem;
  }
  .stand {
    font-size: var(--text-klein);
    font-style: italic;
    color: var(--urkunde-leise);
    min-height: 1.4em;
  }
  .stand.fest {
    font-style: normal;
    color: var(--urkunde-tinte);
  }
  .stand.pille {
    font-style: normal;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--urkunde-tinte);
    background: var(--urkunde-pille);
    border: 1px solid var(--urkunde-rand);
    border-radius: 999px;
    padding: 0.1rem 0.6rem;
    min-height: 0;
  }
  footer {
    margin-top: 2.1rem;
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    flex-wrap: wrap;
    font-size: var(--text-klein);
    color: var(--urkunde-leise);
    border-top: 1px solid var(--urkunde-rand);
    padding-top: 0.75rem;
  }
</style>
