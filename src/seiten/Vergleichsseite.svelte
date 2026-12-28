<script lang="ts">
  // Vergleichen fürs Balancing (0.6.16): Bögen nebeneinander, und erfundene
  // Musterfiguren über alle Level. Nur für die Spielleitung, geändert wird nichts.
  import Bogenvergleich from "../ansichten/regeln/Bogenvergleich.svelte";
  import Mustervergleich from "../ansichten/regeln/Mustervergleich.svelte";
  import Knopf from "../design/Knopf.svelte";

  let art = $state<"boegen" | "muster">("boegen");
</script>

<h2>Vergleichen</h2>
<div class="reihe" role="group" aria-label="Was verglichen wird">
  <Knopf art={art === "boegen" ? "haupt" : "neben"} aria-pressed={art === "boegen"} onclick={() => (art = "boegen")}>Charaktere</Knopf>
  <Knopf art={art === "muster" ? "haupt" : "neben"} aria-pressed={art === "muster"} onclick={() => (art = "muster")}>Völker und Klassen</Knopf>
</div>
{#if art === "boegen"}<Bogenvergleich />{:else}<Mustervergleich />{/if}

<style>
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
