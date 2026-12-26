<script lang="ts">
  // Ein Ordner, den die Spielleitung teilt, beim Spieler: nur zum Lesen (0.6.5).
  import Leerbild from "../design/Leerbild.svelte";
  import { ladeLeseecke, leseecken } from "../lib/leseecke.svelte";
  import { geordnet } from "../lib/leseordner";
  import { merkeGeteilt } from "../lib/teilen";
  import { artikelseite, kategoriename } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import Kachel from "./Kachel.svelte";
  import Ordnerzeichen from "./Ordnerzeichen.svelte";

  let { bereich, name }: { bereich: string; name: string } = $props();
  const z = holeZustand();
  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  const ecke = $derived(leseecken[bereich]);
  const o = $derived(ecke?.geteilt?.find((g) => g.name === name));
  const da = $derived(o && ecke ? geordnet(o, ecke.artikel) : []);
  $effect(() => {
    if (o) merkeGeteilt(bereich, $state.snapshot(o));
  });
  function gehe(ziel: string, e: MouseEvent) {
    e.preventDefault();
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }
</script>

{#if !ecke}
  <p class="leise">Lädt …</p>
{:else if !o}
  <Leerbild bild="ordner"><p class="leise">Diesen Ordner teilt die Spielleitung gerade nicht mit dir.</p></Leerbild>
{:else}
  <header>
    <p class="leise klein">Von der Spielleitung</p>
    <h2><Ordnerzeichen ordner={o} /> {o.name}</h2>
    <p class="leise klein">{da.length === 1 ? "1 Artikel" : `${da.length} Artikel`} · nur zum Lesen, die Spielleitung hält ihn aktuell</p>
    {#if o.beschreibung}<p>{o.beschreibung}</p>{/if}
  </header>
  {#if o.ansicht === "liste"}
    <ul class="zeilen">
      {#each da as a (a.kennung)}
        {@const ziel = artikelseite(bereich, a.kennung)}
        <li><a href="#{ziel}" onclick={(e) => gehe(ziel, e)} onauxclick={(e) => e.button === 1 && gehe(ziel, e)}>{a.titel}</a> <span class="leise klein">{kategoriename(bereich, a.typ)}</span></li>
      {/each}
    </ul>
  {:else}
    <div class="raster">
      {#each da as a (a.kennung)}<Kachel {bereich} artikel={a} kategorie={kategoriename(bereich, a.typ)} />{/each}
    </div>
  {/if}
{/if}

<style>
  h2 {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: var(--abstand-1) 0;
  }
  .raster {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr));
    gap: var(--abstand-4);
    align-items: start;
  }
  .zeilen {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .zeilen li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
