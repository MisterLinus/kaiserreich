<script lang="ts">
  // Ob die App vor dem Laden eines Speicherplatzes nachfragt. Steht unter
  // Einstellungen › Sicherung und Daten und im Einrichtungsassistenten (Schritt 15).
  import Karte from "../design/Karte.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
</script>

<Karte titel="Rückfrage vor dem Laden">
  <Schalter beschriftung="Vor dem Laden eines Speicherplatzes nachfragen" an={z.rueckfrageLaden} onchange={(an) => z.setzeRueckfrageLaden(an)} />
  <p class="leise klein">Gilt für die Speicherplätze der Einstellungen und für die der Arbeitsbereiche. Beim Laden wird der jetzige Stand ersetzt.</p>
</Karte>
