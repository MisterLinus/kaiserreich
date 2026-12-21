<script lang="ts">
  // Der Hinweis unten rechts bei neuen Fehlern, für den Einrichtungsassistenten
  // (Schritt 15). Im Debug-Menü steht derselbe Schalter neben dem Protokoll.
  import Karte from "../design/Karte.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
</script>

<Karte titel="Hinweis bei neuen Fehlern">
  <Schalter beschriftung="Unten rechts auf neue Fehler hinweisen" an={z.fehlerhinweis} onchange={(an) => z.setzeFehlerhinweis(an)} />
  <p class="leise klein">Ein Klick auf den Hinweis öffnet das Debug-Menü. Dort kannst du den Fehler ansehen und melden.</p>
</Karte>
