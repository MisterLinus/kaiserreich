<script lang="ts">
  // Musterkarte: zeigt alle Grundbausteine des Designsystems auf einen Blick.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
</script>

<Karte titel="Bausteine des Designs">
  <p class="leise">
    So sehen Knöpfe, Hinweise und Text überall in der App aus. Mit der Tabulatortaste wanderst du durch die Knöpfe
    und siehst den Fokusrahmen.
  </p>
  <div class="reihe">
    <Knopf art="haupt">Hauptknopf</Knopf>
    <Knopf>Nebenknopf</Knopf>
    <Knopf art="still">Stiller Knopf</Knopf>
    <Knopf art="gefahr">Löschen</Knopf>
    <Knopf disabled>Nicht verfügbar</Knopf>
  </div>
  <Hinweis ruhig>Der Status steht immer auch als Wort da.</Hinweis>
  <Hinweis art="erfolg" ruhig>Sicherung angelegt.</Hinweis>
  <Hinweis art="warnung" ruhig>Der Stick ist fast voll.</Hinweis>
  <Hinweis art="fehler" ruhig>Die Datei ließ sich nicht lesen.</Hinweis>
  <h3>Überschrift im Artikel</h3>
  <p>
    Fließtext mit einer <mark>Markierung</mark>, einem <a href="#top">Verweis</a> und etwas <code>Code</code>. Die
    Größe: außergewöhnlich; Süßwäldchen, Übermut, Ärger.
  </p>
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
</style>
