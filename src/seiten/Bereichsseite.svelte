<script lang="ts">
  // Die Seite eines Arbeitsbereichs. Das Wiki folgt in Phase 2; schon jetzt
  // bekommt der Bereich hier seine Hintergründe für das Hauptmenü.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, fuegeMenueHintergruendeHinzu } from "../lib/kern";
  import { bereichVon } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { seite }: { seite: string } = $props();
  const z = holeZustand();
  const ARTEN = { welt: "Welt", kampagne: "Kampagne", schreibprojekt: "Schreibprojekt" } as const;
  const bereich = $derived(bereichVon(seite, z.bereiche));
  const anzahl = $derived(z.menue?.hintergruende.filter((h) => h.bereich === bereich?.name).length ?? 0);

  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);

  async function hinzufuegen() {
    if (!bereich?.id) return;
    try {
      const neu = await fuegeMenueHintergruendeHinzu(bereich.id);
      await z.ladeMenue();
      meldung = neu > 0 ? { art: "erfolg", text: neu === 1 ? "Ein Hintergrund ist dazugekommen." : `${neu} Hintergründe sind dazugekommen.` } : null;
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }
</script>

{#if bereich}
  <h2>{bereich.name}</h2>
  <Karte titel={bereich.art ? ARTEN[bereich.art] : "Arbeitsbereich"}>
    <p>Dieser Arbeitsbereich ist angelegt und noch leer.</p>
    <p class="leise">Artikel, Kategorien und die Suche kommen mit dem Wiki in Phase 2 dazu.</p>
    <p class="leise klein">Ordner „{bereich.ordner}“</p>
  </Karte>

  <Karte titel="Hintergründe im Hauptmenü">
    <p data-testid="bereich-hintergruende">
      {anzahl === 0
        ? "Dieser Arbeitsbereich hat noch keine eigenen Hintergründe."
        : anzahl === 1
          ? "Ein Hintergrund dieses Arbeitsbereichs erscheint im Hauptmenü."
          : `${anzahl} Hintergründe dieses Arbeitsbereichs erscheinen im Hauptmenü.`}
    </p>
    <p class="leise">
      Bilder und Videos werden in den Unterordner „hauptmenue“ dieses Arbeitsbereichs kopiert; die Ursprungsdateien bleiben, wo sie sind.
      Zum Entfernen löschst du die Datei dort.
    </p>
    <div><Knopf onclick={hinzufuegen}>Bilder oder Videos hinzufügen …</Knopf></div>
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>
{:else}
  <Hinweis art="warnung">Diesen Arbeitsbereich gibt es nicht (mehr).</Hinweis>
{/if}
