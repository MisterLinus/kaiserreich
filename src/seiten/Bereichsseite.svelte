<script lang="ts">
  // Die Seite eines Arbeitsbereichs. Noch leer: Das Wiki folgt in Phase 2.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import { bereichVon } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { seite }: { seite: string } = $props();
  const z = holeZustand();
  const ARTEN = { welt: "Welt", kampagne: "Kampagne", schreibprojekt: "Schreibprojekt" } as const;
  const bereich = $derived(bereichVon(seite, z.bereiche));
</script>

{#if bereich}
  <h2>{bereich.name}</h2>
  <Karte titel={bereich.art ? ARTEN[bereich.art] : "Arbeitsbereich"}>
    <p>Dieser Arbeitsbereich ist angelegt und noch leer.</p>
    <p class="leise">Artikel, Kategorien und die Suche kommen mit dem Wiki in Phase 2 dazu.</p>
    <p class="leise klein">Ordner „{bereich.ordner}“</p>
  </Karte>
{:else}
  <Hinweis art="warnung">Diesen Arbeitsbereich gibt es nicht (mehr).</Hinweis>
{/if}
