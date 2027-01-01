<script lang="ts">
  // Das Bild zu einer Freigabe (0.6.15): ein Artikelbild oder eine Datei der
  // Spielerwelt, je nach Art in ihrem Seitenverhältnis.
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import Aussehensbild from "../../design/Aussehensbild.svelte";
  import { freierRahmen } from "../../lib/stein";
  import { dateiUrl, type Menuehintergrund } from "../../lib/kern";
  let { art, name = "", artikel = "", bild = "", hintergrund }: { art: string; /** Welches Design oder welcher Stil (0.6.27). */ name?: string; artikel?: string; bild?: string; hintergrund?: Menuehintergrund } = $props();
  $effect(() => {
    if (bild) welt.holeBild("", bild);
    else if (artikel) welt.holeArtikel(artikel);
  });
  // Ein Rahmen (0.6.27) kommt mit seiner Deckung und wird erst hier freigestellt.
  let frei = $state.raw<string | null>(null);
  $effect(() => {
    const roh = art === "rahmen" ? welt.bild("", bild) : null;
    frei = null;
    if (!roh) return;
    let gilt = true;
    void freierRahmen(roh).then((r) => gilt && (frei = r?.src ?? null));
    return () => void (gilt = false);
  });
  const src = $derived(art === "rahmen" ? frei : bild ? welt.bild("", bild) : (welt.artikel[artikel]?.bild ?? null));
  const fehlt = $derived(bild ? welt.bildFehlt("", bild) : !!artikel && artikel in welt.artikel);
</script>

<span class="rahmen {art}" class:ganz={art === "rahmen"}>{#if art === "design" || art === "bogenstil"}<Aussehensbild {art} {name} />{:else if hintergrund}{#if hintergrund.art === "bild" || hintergrund.standbild}<img src={dateiUrl(hintergrund.art === "bild" ? hintergrund.pfad : hintergrund.standbild!)} alt="" draggable="false" loading="lazy" />{/if}{:else if src}<img {src} alt="" draggable="false" />{:else if fehlt}<small>{bild ? "Bild noch nicht angekommen" : "Ohne Bild"}</small>{/if}</span>

<style>
  .rahmen {
    display: block;
    width: 100%;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .banner {
    aspect-ratio: 3;
  }
  .menue,
  .design,
  .bogenstil,
  .hintergrund {
    aspect-ratio: 16 / 9;
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  small {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 2px;
    color: var(--text-leise);
    font-size: 0.7rem;
    text-align: center;
  }
  .ganz img {
    object-fit: contain;
  }
  .profilbild img {
    object-position: 50% 20%;
  }
</style>
