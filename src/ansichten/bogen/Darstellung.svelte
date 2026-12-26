<script lang="ts">
  // Der Knopf „Darstellung“ (0.6.3): Aufteilung, Größe und Stil. Er ändert
  // keinen einzigen Wert.
  import Knopf from "../../design/Knopf.svelte";
  import { bogenansicht as wie, setzeBogenansicht } from "../../lib/bogenansicht.svelte";
  import { eigeneAnordnung } from "../../lib/bogenbausteine";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { BOGENSTILE, stilVon } from "../../lib/bogenstil";
  import Fenster from "./Fenster.svelte";
  let { blatt }: { blatt: Bogenblatt } = $props();
  let offen = $state(false);
  const eigen = $derived(!!blatt.bogen && eigeneAnordnung(blatt.bogen));
  // Die eigene Anordnung steht am Bogen und bleibt aufgehoben, wenn man eine andere Aufteilung wählt.
  function teileAuf(w: string) {
    if (w !== "eigen") setzeBogenansicht({ ansicht: w as typeof wie.ansicht });
    if ((w === "eigen") !== eigen) void blatt.aendere((b) => ({ ...b, anordnung: w === "eigen" ? "eigen" : "" }), "Aufteilung geändert");
  }
  const stil = $derived(stilVon(blatt.bogen?.stil));
</script>

{#snippet wahl(titel: string, name: string, jetzt: string, moeglich: [string, string, string][], setze: (w: string) => void)}
  <fieldset>
    <legend>{titel}</legend>
    {#each moeglich as [w, anzeige, satz] (w)}
      <label><input type="radio" {name} value={w} checked={jetzt === w} onchange={() => setze(w)} /><span><strong>{anzeige}</strong><span class="leise">{satz}</span></span></label>
    {/each}
  </fieldset>
{/snippet}

<Knopf onclick={() => (offen = true)}>Darstellung</Knopf>
{#if offen}
  <Fenster titel="Darstellung" onschliessen={() => (offen = false)}>
    {@render wahl("Aufteilung", "aufteilung", eigen ? "eigen" : wie.ansicht, [["eigen", "Eigene Anordnung", "wie du sie mit „Anpassen“ festlegst, nur für diesen Charakter"], ["reiter", "Reiter", "Proben, Kampf, Zauber, Ordner und Eigenschaften einzeln"], ["alles", "Alles auf einmal", "dicht nebeneinander, lange Listen rollen für sich"], ["frueher", "Wie früher", "eine lange Seite, angeordnet wie die alten Excel-Bögen"]], teileAuf)}
    {@render wahl("Größe", "groesse", wie.groesse, [["klein", "Klein", "am meisten auf einen Blick"], ["mittel", "Mittel", "passt auf einen großen Bildschirm"], ["gross", "Groß", "gut lesbar, dafür rollt die Seite"]], (w) => setzeBogenansicht({ groesse: w as typeof wie.groesse }))}
    {@render wahl("Stil", "stil", stil, BOGENSTILE, (w) => void blatt.aendere((b) => ({ ...b, stil: w }), "Stil geändert"))}
    <p class="leise">Größe und Aufteilung gelten für alle Bögen an diesem PC, der Stil und eine eigene Anordnung nur für diesen Charakter, dafür auf jedem PC.</p>
    {#snippet fuss()}<Knopf art="haupt" onclick={() => (offen = false)}>Fertig</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    padding: 0;
    font-weight: 700;
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    min-height: var(--ziel);
    padding: var(--abstand-1) 0;
    cursor: pointer;
  }
  label .leise {
    display: block;
    font-size: var(--text-klein);
  }
  p {
    margin: 0;
  }
</style>
