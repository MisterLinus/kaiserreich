<script lang="ts">
  // „Nicht stören“ (0.5.6): Meldungen über Spieler warten, etwa am Spielabend
  // vor dem Beamer. Verloren geht nichts, alles liegt im Postfach.
  import Karte from "../design/Karte.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
</script>

<Karte titel="Meldungen über Spieler">
  <Schalter beschriftung="Nicht stören" an={z.nichtStoeren} onchange={(an) => z.setzeNichtStoeren(an)} />
  <p class="leise klein">
    Solange das an ist, erscheint keine Meldung über neues Feedback, neue Notizen und neue Kommentare. Alles sammelt sich im Postfach. Beim
    Ausschalten sagt dir die App, wie viel dort liegt. Meldungen über Fehler kommen weiter. Oben in der Fensterleiste zeigt ein Mond, dass
    es an ist; ein Klick darauf schaltet es aus.
  </p>
</Karte>
