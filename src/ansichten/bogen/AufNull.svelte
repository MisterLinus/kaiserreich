<script lang="ts">
  // „Auf Null“ (0.6.19): Der Charakter beginnt von vorn, sein Besitz bleibt.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { assistentseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";
  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  const z = holeZustand();
  let laeuft = $state(false);
  async function los() {
    laeuft = true;
    const gut = await blatt.aufNull();
    laeuft = false;
    if (!gut) return;
    // Ein alter Schritt mit Strg+Z holte sonst einzelne Stücke zurück.
    z.verlauf?.leere();
    onschliessen();
    z.melde(`„${blatt.bogen?.name || "Der Charakter"}“ beginnt von vorn.`);
    z.flaeche.zeige(assistentseite(blatt.id, ""));
  }
</script>

<Fenster titel="Auf Null" {onschliessen}>
  <p><strong>Wirklich zurücksetzen? Das lässt sich nicht rückgängig machen</strong></p>
  <p>Weg sind danach Level, Volk, Klasse, Grundwerte, Proben, Skills, Kampfkünste, Zauber und die Endzahlen aus einem alten Bogen.</p>
  <p>Name, Bild, Gegenstände, Geld, Notizen, Kampagne und Begleiter bleiben. Freie Einträge, eigene Formeln und alles, was du von Hand gegeben hast, bleiben ausgeschaltet stehen. Du kannst sie danach wieder einschalten.</p>
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#snippet fuss()}<Knopf art="haupt" disabled={laeuft} onclick={los}>Zurücksetzen</Knopf><Knopf art="still" disabled={laeuft} onclick={onschliessen}>Abbrechen</Knopf>{/snippet}
</Fenster>
