<script lang="ts">
  // Welche Werte sich ändern und um wie viel (0.6.6): erst die Gruppe, dann
  // der Wert. Für Besonderheiten, Formen, Effekte und Begleiter dieselbe Wahl.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { istSchlaf, istUebernommen, istVorteil, wertDer, WERTGRUPPEN, zieleIn, zielVon, type Wertgruppe, type Zeile } from "../../lib/besonderheit";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";

  let { blatt, zeilen = $bindable(), frage, haken = false, immer = false }: { blatt: Bogenblatt; zeilen: Zeile[]; frage: string; /** Fragt bei Zahlen aus einem alten Bogen, ob die Änderung dort schon drinsteckt (0.6.22). */ haken?: boolean; /** Kommt immer obendrauf, wie bei einer Form. */ immer?: boolean } = $props();
  const id = $props.id();
  const name = (ziel: string | undefined) => zielVon(ziel, blatt.rechnung, buch.finde);
  let gruppe = $state<Wertgruppe | "">("");
  const ziele = $derived(gruppe && blatt.rechnung ? zieleIn(gruppe, blatt.rechnung, buch.eintraege) : []);
  const abschnitte = $derived([...new Set(ziele.map((x) => x.gruppe))].map((titel) => ({ titel, ziele: ziele.filter((x) => x.gruppe === titel) })));
  const falsch = $derived(zeilen.find((x) => !istVorteil(x.art) && x.zahl.trim() && wertDer(x) === null));
  function waehle(ziel: string) {
    if (zeilen.some((x) => x.ziel === ziel)) zeilen = zeilen.filter((x) => x.ziel !== ziel);
    else zeilen.push({ ziel, art: "plus", zahl: "" });
  }
  const ARTEN: { wert: Zeile["art"]; anzeige: string }[] = [
    { wert: "plus", anzeige: "Plus" },
    { wert: "minus", anzeige: "Minus" },
    { wert: "setzt", anzeige: "Fest auf" },
    { wert: "vorteil", anzeige: "Vorteil" },
    { wert: "nachteil", anzeige: "Nachteil" },
  ];
  /** Würfelt man darauf? Auf Leben, Rüstung oder Bewegung gibt es keinen Vorteil. */
  const wuerfelt = (ziel: string) => {
    const e = buch.finde(ziel);
    return ziel.startsWith("waffe:") || ziel === "waffenangriff" || e?.liste === "probe" || e?.liste === "grundwert" || e?.gruppe === "kampfwert";
  };
  /** Eine Besonderheit zählt immer dazu, nur beim Schlaf steckt eine ältere vielleicht schon drin. */
  const fragt = (x: Zeile) => (haken || (!immer && istSchlaf(x.ziel))) && !istVorteil(x.art) && istUebernommen(blatt.bogen, x.ziel);
  const probe = (ziel: string) => buch.finde(ziel)?.liste === "probe";
  function aendereArt(x: Zeile, art: Zeile["art"]) {
    if (istVorteil(art) !== istVorteil(x.art)) x.zahl = istVorteil(art) ? "1" : "";
    x.art = art;
  }
  const arten = (x: Zeile) => arten_alle(x).filter((a) => !istVorteil(a.wert) || a.wert === x.art || wuerfelt(x.ziel));
  const arten_alle = (x: Zeile) => (x.art === "mal" ? [...ARTEN, { wert: "mal" as const, anzeige: "Mal" }] : ARTEN);
</script>

{#if zeilen.length}
  <ul class="zeilen">
    {#each zeilen as x, i (i)}
      <li>
        <span class="name">{name(x.ziel)}</span>
        <Auswahl nebenbei beschriftung="Was geschieht" bind:wert={() => x.art, (w) => aendereArt(x, w)} moeglichkeiten={arten(x)} />
        {#if !istVorteil(x.art)}
          <Textfeld beschriftung="Zahl" bind:wert={x.zahl} inputmode="text" aria-label={`Zahl für ${name(x.ziel)}`} />
        {:else if probe(x.ziel)}
          <Auswahl nebenbei beschriftung="Wie viel" bind:wert={x.zahl} moeglichkeiten={[{ wert: "1", anzeige: "einfach" }, { wert: "2", anzeige: "doppelt" }]} />
        {:else}<span></span>{/if}
        <span class="knoepfe">
          {#if wuerfelt(x.ziel)}<Knopf art="still" aria-label={`Noch eine Änderung an ${name(x.ziel)}`} onclick={() => zeilen.splice(i + 1, 0, { ziel: x.ziel, art: istVorteil(x.art) ? "plus" : "vorteil", zahl: istVorteil(x.art) ? "" : "1" })}>Noch eine</Knopf>{/if}
          <Knopf art="still" aria-label={`${name(x.ziel)} nicht ändern`} onclick={() => (zeilen = zeilen.filter((y) => y !== x))}>Weg</Knopf>
        </span>
        {#if fragt(x)}<label class="haken"><input type="checkbox" bind:checked={() => !!x.drin, (an) => (x.drin = an)} /> steckt schon in der alten Zahl</label>{/if}
      </li>
    {/each}
  </ul>
{/if}
{#if falsch}<Hinweis art="warnung">„{falsch.zahl}“ ist keine Zahl.</Hinweis>{/if}
{#if zeilen.some(fragt)}<p class="leise">Diese Zahl kommt aus einem alten Bogen. Mit Haken ist die Änderung dort schon eingerechnet und zählt nicht noch einmal. Ohne Haken kommt sie dazu.</p>{/if}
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
  .haken {
    grid-column: 1 / -1;
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
    font-size: var(--text-klein);
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-1);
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
