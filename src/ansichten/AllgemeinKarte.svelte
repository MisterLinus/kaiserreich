<script lang="ts">
  // Allgemeines: der Einrichtungsassistent.
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
</script>

<Karte titel="Allgemeines">
  {#if z.hauptfenster}
    <div><Knopf onclick={() => (z.einrichtung = true)}>Einrichtungsassistent erneut starten</Knopf></div>
    <p class="leise klein">Der Assistent führt noch einmal durch Datenordner, Aussehen und den ersten Arbeitsbereich. Er ändert nichts von selbst.</p>
  {:else}
    <p class="leise">Den Einrichtungsassistenten startest du im Hauptfenster.</p>
  {/if}
</Karte>
