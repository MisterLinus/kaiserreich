<script lang="ts">
  // Artikel in einem Baustein, die nur gezeigt und nicht geordnet werden:
  // zuletzt gelesen und oft besucht (0.5.7), als Liste oder Kacheln.
  import Geheimtruhe from "./Geheimtruhe.svelte";
  import type { Baustein, Kurz } from "../lib/kern";
  import { ladeOftGelesen, ladeZuletztGelesen } from "../lib/kern";
  import { begrenzt } from "../lib/bausteine";
  import Kachelraster from "./Kachelraster.svelte";
  import { artikelseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, baustein }: { bereich: string; baustein: Baustein } = $props();
  const z = holeZustand();
  let artikel = $state<Kurz[] | null>(null);
  const art = $derived(baustein.art);
  $effect(() => {
    let gilt = true;
    Promise.resolve((art === "oft" ? ladeOftGelesen : ladeZuletztGelesen)(bereich)).then(
      (l) => gilt && (artikel = (l ?? []).map((x) => x.artikel)),
      () => gilt && (artikel = []),
    );
    return () => (gilt = false);
  });
  const gezeigt = $derived(begrenzt(artikel ?? [], baustein));
  function gehe(k: string, e: MouseEvent) {
    e.preventDefault();
    const seite = artikelseite(bereich, k);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
</script>

{#if artikel && artikel.length === 0}
  <p class="leer">{art === "oft" ? "Noch nichts gezählt. Ein Artikel zählt, wenn du ihn mindestens zehn Sekunden liest." : "An diesem PC noch nichts gelesen."}</p>
{:else if baustein.darstellung === "klein" || baustein.darstellung === "gross"}
  <Kachelraster {bereich} artikel={gezeigt} gross={baustein.darstellung === "gross"} />
{:else}
  <ul>
    {#each gezeigt as a (a.kennung)}
      <li><a href="#{artikelseite(bereich, a.kennung)}" onclick={(e) => gehe(a.kennung, e)} onauxclick={(e) => e.button === 1 && gehe(a.kennung, e)}>{a.titel}</a><Geheimtruhe artikel={a} /></li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  a {
    overflow-wrap: anywhere;
  }
  .leer {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
