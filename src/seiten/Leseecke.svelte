<script lang="ts">
  // Die Lese-Ecke eines Arbeitsbereichs: alles Persönliche zu seinen Artikeln.
  import Leseeckeinhalt from "../ansichten/Leseeckeinhalt.svelte";

  // Mit `ordner` (aus der Seitenleiste) springt sie zu diesem Ordner.
  let { bereich, ordner }: { bereich: string; ordner?: string } = $props();
</script>

<div class="seite-lesecke">
  <header>
    <h2>Lese-Ecke</h2>
    <p class="leise klein">Nur für dich: Favoriten, eigene Ordner, Notizen und Spitznamen. Kein Import ändert etwas daran; mit der persönlichen Cloud ist sie auf all deinen Geräten gleich.</p>
  </header>
  <Leseeckeinhalt {bereich} zielordner={ordner} />
</div>

<style>
  .seite-lesecke {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: var(--abstand-1) 0 0;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
