<script lang="ts">
  // Die verschlossene Truhe neben dem Namen eines Artikels, den noch kein
  // Spieler sieht (0.5.8). Nur die Spielleitung bekommt sie zu sehen.
  import truhe from "../design/wiki/bilder/geheim-truhe.webp";
  import { holeZustand } from "../lib/zustand.svelte";

  let { artikel, gross = false }: { artikel: { verschlossen?: boolean } | null | undefined; gross?: boolean } = $props();
  const z = holeZustand();
</script>

{#if artikel?.verschlossen && z?.darfVerwalten}
  <span class="geheimtruhe" class:gross title="Geheim: Noch kein Spieler sieht diesen Artikel"><img src={truhe} alt="" draggable="false" /><span class="unsichtbar"> (geheim)</span></span>
{/if}

<style>
  .geheimtruhe {
    position: relative;
    display: inline-block;
    flex: none;
    margin-left: 0.3em;
    line-height: 1;
    vertical-align: -0.2em;
  }
  img {
    display: block;
    width: max(1.25em, 20px);
    height: max(1.25em, 20px);
    object-fit: contain;
  }
  .gross img {
    width: 0.95em;
    height: 0.95em;
  }
</style>
