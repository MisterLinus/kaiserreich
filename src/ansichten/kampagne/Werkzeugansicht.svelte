<script lang="ts">
  // Ein Werkzeug einer Kampagne, wie man es benutzt (0.6.12): Fächer mit
  // Gegenständen, Siegel, Buch oder Nachschlagetabelle. Spieler sehen genau
  // das, was der Kern ihnen schickt; die Spielleitung sieht es als Vorschau.
  import Auswahl from "../../design/Auswahl.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import type { Werkzeug, Werkzeugzeile } from "../../lib/kern";
  import { SIEGELSTAENDE, gefiltert, gruppenVon } from "../../lib/werkzeug";
  import Knopf from "../../design/Knopf.svelte";
  import Buchansicht from "./Buchansicht.svelte";
  import { STILLE_ANGABEN } from "../../lib/zeichen";
  import Sternkarte from "./Sternkarte.svelte";
  import Klangregler from "./Klangregler.svelte";
  import Rolle from "./Rolle.svelte";
  import Tagebuch from "./Tagebuch.svelte";
  import Urkunde from "./Urkunde.svelte";
  import { istTagebuch } from "../../lib/tagebuch";

  let { kampagne, werkzeug: w, beginnt = "", onsetze }: { kampagne: string; werkzeug: Werkzeug; /** Bei einem Buch: gleich ein neuer Eintrag in diesem Register. */ beginnt?: string; onsetze?: (z: Werkzeugzeile, stand: string) => void } = $props();
  /** Angaben, die nur das Aussehen steuern, stehen nicht als Text da. */
  const angaben = (z: Werkzeugzeile) => (z.felder ?? []).filter((f) => !STILLE_ANGABEN.has(f.id.toLowerCase()));
  const zeilen = $derived(w.zeilen ?? []);
  $effect(() => {
    kampagnen.hole(kampagne, w.bild);
    for (const z of zeilen) kampagnen.hole(kampagne, z.bild);
  });
  const bild = (name: string | undefined) => kampagnen.datei(kampagne, name);
  const faecher = $derived(Array.from({ length: Math.max(w.anzahl ?? 0, ...zeilen.map((z) => z.platz ?? 0)) }, (_, i) => ({ nr: i + 1, z: zeilen.find((z) => z.platz === i + 1) })));
  const gruppen = $derived(gruppenVon(w));
  const standname = (s: string | undefined) => SIEGELSTAENDE.find((x) => x.wert === s)?.anzeige ?? "Offen";
  let offen = $state<string | null>(null);
  const gewaehlt = $derived(zeilen.find((z) => z.id === offen));
  let suche = $state("");
  let gruppe = $state("");
  const treffer = $derived(gefiltert(w, suche, gruppe));
  let karteOffen = $state(false);
</script>

{#snippet karte(z: Werkzeugzeile)}
  <div class="karte">
    <strong>{z.name || "Ohne Namen"}</strong>
    {#if z.text}<p>{z.text}</p>{/if}
    {#if z.spaeter}<p>{z.spaeter}</p>{/if}
    {#if angaben(z).length}
      <dl>{#each angaben(z) as f (f.id)}<dt>{f.id}</dt><dd>{f.wert}</dd>{/each}</dl>
    {/if}
  </div>
{/snippet}

{#if w.art === "sternkarte" || (w.aussehen && !istTagebuch(w))}<Klangregler teppich={w.art === "sternkarte"} />{/if}
{#if istTagebuch(w)}
  <Tagebuch {kampagne} werkzeug={w} beginnt={!!beginnt} />
{:else if w.art === "siegel" && w.aussehen === "urkunde"}
  <Urkunde werkzeug={w} {onsetze} />
{:else if w.art === "faecher" && w.aussehen === "rolle"}
  <Rolle {kampagne} werkzeug={w} />
{:else}
<section class="werkzeug" aria-label={w.name || "Werkzeug"}>
  <header>
    <h3>{w.name || "Werkzeug ohne Namen"}</h3>
    {#if w.text}<p class="leise">{w.text}</p>{/if}
    {#if w.stand}<p class="leise">Stand: {w.stand}</p>{/if}
  </header>

  {#if w.art === "faecher"}
    <p class="leise">{zeilen.filter((z) => z.platz).length} von {faecher.length} Fächern belegt.</p>
    <ol class="faecher">
      {#each faecher as f (f.nr)}
        <li>
          {#if f.z}
            <button type="button" class="fach voll" aria-expanded={offen === f.z.id} aria-label={`Fach ${f.nr}: ${f.z.name || "Ohne Namen"}`} onclick={() => (offen = offen === f.z!.id ? null : f.z!.id)}>
              {#if bild(f.z.bild)}<img src={bild(f.z.bild)} alt="" />{:else}<span class="ohne">{(f.z.name || "?").slice(0, 1)}</span>{/if}
              <span class="nr">{f.nr}</span>
            </button>
          {:else}
            <span class="fach" aria-label={`Fach ${f.nr}: leer`}><span class="nr">{f.nr}</span></span>
          {/if}
        </li>
      {/each}
    </ol>
    {#if gewaehlt}{@render karte(gewaehlt)}{/if}
  {:else if w.art === "siegel"}
    {#each gruppen.length ? gruppen : [""] as g (g)}
      {#if g}<h4>{g}</h4>{/if}
      <ul class="siegel">
        {#each zeilen.filter((z) => (z.gruppe ?? "") === g) as z (z.id)}
          <li class={z.status || "offen"}>
            <span class="marke" aria-hidden="true">{#if bild(z.bild) && z.status === "bestanden"}<img src={bild(z.bild)} alt="" />{/if}</span>
            <div>
              <strong>{z.name || "Ohne Namen"}</strong> <span class="stand">{standname(z.status)}</span>
              {#if z.text}<p>{z.text}</p>{/if}
              {#if z.spaeter}<p>{z.spaeter}</p>{/if}
              {#if angaben(z).length}<dl>{#each angaben(z) as f (f.id)}<dt>{f.id}</dt><dd>{f.wert}</dd>{/each}</dl>{/if}
            </div>
          </li>
        {/each}
      </ul>
    {/each}
  {:else if w.art === "sternkarte"}
    <p class="leise">{zeilen.filter((z) => z.status === "erfuellt").length} von {zeilen.length} Sternen entfacht.</p>
    <div><Knopf art="haupt" onclick={() => (karteOffen = true)}>Sternkarte öffnen</Knopf></div>
    {#if karteOffen}<Sternkarte {kampagne} werkzeug={w} onschliessen={() => (karteOffen = false)} />{/if}
  {:else if w.art === "buch" && w.register?.length}
    <Buchansicht {kampagne} werkzeug={w} {beginnt} />
  {:else}
    <div class="filter">
      <Textfeld beschriftung="Suchen" bind:wert={suche} type="search" />
      {#if gruppen.length}<Auswahl nebenbei beschriftung={w.art === "buch" ? "Register" : "Gruppe"} bind:wert={gruppe} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...gruppen.map((g) => ({ wert: g, anzeige: g }))]} />{/if}
      <span class="leise" aria-live="polite">{treffer.length} von {zeilen.length}</span>
    </div>
    {#if w.art === "tabelle" && w.spalten?.length}
      <div class="rollt">
        <table>
          <thead><tr><th>Name</th>{#each w.spalten as s (s.id)}<th>{s.id}</th>{/each}</tr></thead>
          <tbody>
            {#each treffer as z (z.id)}
              <tr><th scope="row">{z.name}</th>{#each w.spalten as s (s.id)}<td>{z.felder?.find((f) => f.id === s.id)?.wert ?? ""}</td>{/each}</tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else}
      {#each treffer as z (z.id)}{@render karte(z)}{:else}<p class="leise">{zeilen.length ? "Dazu steht hier nichts." : "Noch leer."}</p>{/each}
    {/if}
  {/if}
</section>
{/if}

<style>
  .werkzeug {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h3,
  h4,
  p,
  ol,
  ul,
  dl {
    margin: 0;
  }
  .faecher {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(4.5rem, 1fr));
    gap: var(--abstand-2);
    padding: 0;
    list-style: none;
  }
  .fach {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    aspect-ratio: 1 / 2;
    padding: var(--abstand-1);
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
  }
  .fach.voll {
    border-style: solid;
    cursor: pointer;
  }
  .fach img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }
  .ohne {
    font-size: var(--text-gross);
  }
  .nr {
    position: absolute;
    bottom: var(--abstand-1);
    right: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .karte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    overflow-wrap: anywhere;
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--abstand-1) var(--abstand-3);
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
  }
  .siegel {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
    gap: var(--abstand-3);
    padding: 0;
    list-style: none;
  }
  .siegel li {
    display: flex;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    overflow-wrap: anywhere;
  }
  .siegel li.offen {
    opacity: 0.75;
  }
  .marke {
    flex: 0 0 3rem;
    height: 3rem;
    border: var(--rahmen) dashed var(--rand);
    border-radius: 50%;
    overflow: hidden;
  }
  .bestanden .marke {
    border-style: solid;
  }
  .marke img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .stand {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .filter {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  .rollt {
    overflow-x: auto;
  }
  table {
    border-collapse: collapse;
    width: 100%;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
  }
</style>
