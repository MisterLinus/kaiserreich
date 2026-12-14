<script lang="ts">
  // Zeigt zu einem Seitennamen die passende Seite.
  import Hinweis from "../design/Hinweis.svelte";
  import { EINSTELLUNGEN, GESICHERTES, PAPIERKORB, START } from "../lib/seiten";
  import Gesichertes from "./Gesichertes.svelte";
  import Papierkorb from "./Papierkorb.svelte";
  import Bereichsseite from "./Bereichsseite.svelte";
  import Einstellungen from "./Einstellungen.svelte";
  import Start from "./Start.svelte";

  let { seite }: { seite: string } = $props();
</script>

<div class="seite">
  {#if seite === START}
    <Start />
  {:else if seite === EINSTELLUNGEN}
    <Einstellungen />
  {:else if seite === GESICHERTES}
    <Gesichertes />
  {:else if seite === PAPIERKORB}
    <Papierkorb />
  {:else if seite.startsWith("bereich:")}
    <Bereichsseite {seite} />
  {:else}
    <Hinweis art="warnung">Diese Seite gibt es nicht (mehr).</Hinweis>
  {/if}
</div>

<style>
  .seite {
    max-width: var(--lesebreite);
    margin: 0 auto;
    padding: var(--abstand-6) var(--abstand-5);
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
  }
</style>
