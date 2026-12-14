<script lang="ts">
  // Allgemeines: Sprache und der Einrichtungsassistent.
  import Auswahl from "../design/Auswahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  // Weitere Sprachen brauchen nur einen Eintrag hier und ihre Texte.
  const SPRACHEN = [{ wert: "de", anzeige: "Deutsch" }];
</script>

<Karte titel="Allgemeines">
  <Auswahl beschriftung="Sprache" wert="de" moeglichkeiten={SPRACHEN} />
  <p class="leise klein">Bisher gibt es Kaiserreich nur auf Deutsch.</p>
  {#if z.hauptfenster}
    <div><Knopf onclick={() => (z.einrichtung = true)}>Einrichtungsassistent erneut starten</Knopf></div>
    <p class="leise klein">Der Assistent führt noch einmal durch Datenordner, Aussehen und den ersten Arbeitsbereich. Er ändert nichts von selbst.</p>
  {/if}
</Karte>
