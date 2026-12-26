<script lang="ts">
  // Welche Werte sich ändern und um wie viel (0.6.6): erst die Gruppe, dann
  // der Wert. Für Besonderheiten, Formen, Effekte und Begleiter dieselbe Wahl.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { wertDer, WERTGRUPPEN, zieleIn, zielVon, type Wertgruppe, type Zeile } from "../../lib/besonderheit";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";

  let { blatt, zeilen = $bindable(), frage }: { blatt: Bogenblatt; zeilen: Zeile[]; frage: string } = $props();
  const id = $props.id();
  const name = (ziel: string | undefined) => zielVon(ziel, blatt.rechnung, buch.finde);
  let gruppe = $state<Wertgruppe | "">("");
  const ziele = $derived(gruppe && blatt.rechnung ? zieleIn(gruppe, blatt.rechnung, buch.eintraege) : []);
  const abschnitte = $derived([...new Set(ziele.map((x) => x.gruppe))].map((titel) => ({ titel, ziele: ziele.filter((x) => x.gruppe === titel) })));
  const falsch = $derived(zeilen.find((x) => x.zahl.trim() && wertDer(x) === null));
  function waehle(ziel: string) {
    if (zeilen.some((x) => x.ziel === ziel)) zeilen = zeilen.filter((x) => x.ziel !== ziel);
    else zeilen.push({ ziel, art: "plus", zahl: "" });
  }
  const ARTEN: { wert: Zeile["art"]; anzeige: string }[] = [
    { wert: "plus", anzeige: "Plus" },
    { wert: "minus", anzeige: "Minus" },
    { wert: "setzt", anzeige: "Fest auf" },
  ];
  const arten = (x: Zeile) => (x.art === "mal" ? [...ARTEN, { wert: "mal" as const, anzeige: "Mal" }] : ARTEN);
</script>

{#if zeilen.length}
  <ul class="zeilen">
    {#each zeilen as x (x.aus?.id ?? x.ziel)}
      <li>
        <span class="name">{name(x.ziel)}</span>
        <Auswahl nebenbei beschriftung="Was geschieht" bind:wert={x.art} moeglichkeiten={arten(x)} />
        <Textfeld beschriftung="Zahl" bind:wert={x.zahl} inputmode="text" aria-label={`Zahl für ${name(x.ziel)}`} />
        <Knopf art="still" aria-label={`${name(x.ziel)} nicht ändern`} onclick={() => (zeilen = zeilen.filter((y) => y !== x))}>Weg</Knopf>
      </li>
    {/each}
  </ul>
{/if}
{#if falsch}<Hinweis art="warnung">„{falsch.zahl}“ ist keine Zahl.</Hinweis>{/if}
{#if zeilen.some((x) => x.art === "setzt")}<p class="leise">Ein fester Wert bleibt, wie er ist, und wächst bei Aufstiegen nicht mit.</p>{/if}
<div class="wahl">
  <p {id}>{frage}</p>
  <div class="gruppen" role="group" aria-labelledby={id}>
    {#each WERTGRUPPEN as g (g.id)}<button type="button" aria-pressed={gruppe === g.id} onclick={() => (gruppe = gruppe === g.id ? "" : g.id)}>{g.titel}</button>{/each}
  </div>
  {#if gruppe}
    <div class="liste">
      {#each abschnitte as a (a.titel)}
        {#if a.titel}<h4>{a.titel}</h4>{/if}
        <ul>
          {#each a.ziele as x (x.id)}<li><button type="button" aria-pressed={zeilen.some((y) => y.ziel === x.id)} onclick={() => waehle(x.id)}><span>{x.name}</span><span class="leise">{x.jetzt}</span></button></li>{/each}
        </ul>
      {/each}
    </div>
  {/if}
</div>

<style>
  h4,
  p {
    margin: 0;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .gruppen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  h4 {
    padding: var(--abstand-2) var(--abstand-2) 0;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .zeilen {
    display: grid;
    gap: var(--abstand-2);
  }
  .zeilen li {
    display: grid;
    grid-template-columns: minmax(8rem, 1fr) 8rem 6rem auto;
    align-items: end;
    gap: var(--abstand-2);
  }
  .name {
    align-self: center;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .wahl {
    display: grid;
    gap: var(--abstand-2);
  }
  .gruppen button,
  .liste button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .gruppen button[aria-pressed="true"],
  .liste button[aria-pressed="true"] {
    border-color: var(--akzent);
    background: var(--flaeche-2);
    font-weight: 600;
  }
  .liste {
    max-height: 16rem;
    overflow: auto;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .liste ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: var(--abstand-1);
    padding: var(--abstand-2);
  }
  .liste button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
    width: 100%;
    text-align: left;
  }
  button:hover {
    border-color: var(--akzent);
  }
  @media (max-width: 45rem) {
    .zeilen li {
      grid-template-columns: 1fr 1fr;
    }
  }
</style>
