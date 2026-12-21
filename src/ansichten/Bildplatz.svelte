<script lang="ts">
  // Ein fester Bildplatz des Einrichtungsassistenten (Schritt 15). Ohne Bild
  // zeigt er das Logo oder nichts; so sieht der Assistent immer fertig aus.
  import { bildFuer, VORHANDEN } from "../lib/einrichtung/bildplaetze";

  let {
    kennung,
    rueckfall = "nichts",
    groesse = "4rem",
    vorhanden = VORHANDEN,
  }: { kennung: string; rueckfall?: "logo" | "nichts"; groesse?: string; vorhanden?: string[] } = $props();

  const bild = $derived(bildFuer(kennung, vorhanden));
</script>

{#if bild}
  <img class="bildplatz" src={bild} alt="" style:--groesse={groesse} data-bildplatz={kennung} />
{:else if rueckfall === "logo"}
  <img class="bildplatz logo" src="/logo.png" alt="" style:--groesse={groesse} data-bildplatz={kennung} />
{/if}

<style>
  .bildplatz {
    width: var(--groesse);
    height: var(--groesse);
    object-fit: contain;
    border-radius: var(--ecke-1);
    flex: none;
  }
  .logo {
    opacity: 0.85;
  }
</style>
