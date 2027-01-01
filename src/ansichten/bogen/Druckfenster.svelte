<script lang="ts">
  // „Als PDF speichern …“ am lebenden und am eingefrorenen Bogen (0.6.26).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { alsPdf, texteFuer, type Druckstand } from "../../lib/druck";
  import { fehlertext } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";

  let { stand, bild, zeile = "", onschliessen }: { stand: Druckstand; bild: string | null; zeile?: string; onschliessen: () => void } = $props();
  const z = holeZustand();
  let notizen = $state(false);
  let vorgeschichte = $state(false);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  const zahl = (w: { notizen: boolean; vorgeschichte: boolean }) => texteFuer(stand.bogen, w).length;
  const anzahl = $derived([zahl({ notizen: true, vorgeschichte: false }), zahl({ notizen: false, vorgeschichte: true })]);
  async function speichere() {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    try {
      const welt = z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "";
      if (await alsPdf(stand, { notizen, vorgeschichte }, { bild, zeile, welt })) {
        z.melde("Die PDF ist gespeichert.");
        onschliessen();
      }
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
</script>

<Fenster titel="Als PDF speichern" {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p>Eine helle Fassung für A4, die wenig Tinte braucht. Darin stehen alle Werte, Proben, Fähigkeiten und das Inventar.</p>
  <label><input type="checkbox" bind:checked={notizen} disabled={!anzahl[0]} /> Auch die Notizen ({anzahl[0] || "keine"})</label>
  <label><input type="checkbox" bind:checked={vorgeschichte} disabled={!anzahl[1]} /> Auch die Vorgeschichte ({anzahl[1] || "keine"})</label>
  {#if z.darfRegeln}<p class="leise">Was du noch nicht übergeben oder verdeckt hast, steht nie darin.</p>{/if}
  {#snippet fuss()}<Knopf art="haupt" disabled={laeuft} onclick={speichere}>{laeuft ? "Wird gespeichert …" : "Speichern unter …"}</Knopf><Knopf art="still" disabled={laeuft} onclick={onschliessen}>Abbrechen</Knopf>{/snippet}
</Fenster>

<style>
  p {
    margin: 0;
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
