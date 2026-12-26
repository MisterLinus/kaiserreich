<script lang="ts">
  // Die Truhe neben dem Namen eines Artikels, der nicht für alle da ist.
  // Zu: Noch kein Spieler sieht ihn (0.5.8). Einen Spalt offen: nur einzelne,
  // beim Darüberfahren stehen ihre Namen da (0.6.3). Erst öffentlich trägt
  // ein Artikel keine mehr. Nur die Spielleitung bekommt sie zu sehen.
  import offen from "../design/wiki/bilder/geheim-truhe-offen.webp";
  import zu from "../design/wiki/bilder/geheim-truhe.webp";
  import { ladeFreigabeliste, namenVon } from "../lib/freigaben.svelte";
  import type { Freigabe } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { artikel, gross = false }: { artikel: { verschlossen?: boolean; freigabe?: Freigabe } | null | undefined; gross?: boolean } = $props();
  const z = holeZustand();
  const satz = $derived(artikel?.verschlossen ? "Geheim: Noch kein Spieler sieht diesen Artikel" : `Diesen Artikel sehen nur: ${namenVon(artikel?.freigabe).join(", ")}`);
</script>

{#if (artikel?.verschlossen || artikel?.freigabe) && z?.darfVerwalten}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <span class="geheimtruhe" class:gross title={satz} onmouseenter={() => artikel?.freigabe && void ladeFreigabeliste()}
    ><img src={artikel.verschlossen ? zu : offen} alt="" draggable="false" /><span class="unsichtbar"> {artikel.verschlossen ? "(geheim)" : "(nur für einzelne)"}</span></span
  >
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
