<script lang="ts">
  // Eine leere Seite: ein gemaltes Bild über dem Hinweistext. Das Bild
  // schmückt nur; was los ist, sagt allein der Text darunter.
  import type { Snippet } from "svelte";
  import papierkorb from "./wiki/bilder/leer-papierkorb.webp";
  import server from "./wiki/bilder/leer-server.webp";
  import treffer from "./wiki/bilder/leer-keine-treffer.webp";
  import ordner from "./wiki/bilder/leer-ordner.webp";

  const BILDER = { treffer, ordner, papierkorb, server };
  let { bild, children }: { bild: keyof typeof BILDER; children: Snippet } = $props();
</script>

<div class="leerbild" data-leerbild={bild}>
  <img src={BILDER[bild]} alt="" width="160" height="160" draggable="false" />
  {@render children()}
</div>

<style>
  .leerbild {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-4);
    text-align: center;
  }
</style>
