<script lang="ts">
  // „Wiki laden“ im Einrichtungsassistenten (Schritt 15): Nur wenn das Wiki
  // noch leer ist. Entweder aus Kanka (dafür entsteht ein Arbeitsbereich)
  // oder aus einer Datei, also einer Sicherung oder einem Export.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";
  import EinspielKarte from "./EinspielKarte.svelte";
  import KankaKarte from "./KankaKarte.svelte";

  const z = holeZustand();
  let name = $state("Kaiserreich");
  let bereich = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  async function legeAn(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!name.trim()) return;
    beschaeftigt = true;
    fehler = null;
    try {
      bereich = (await z.legeBereichAn(name.trim(), "welt")).id ?? null;
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<Karte titel="Aus Kanka laden">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if !bereich}
    <p>Dein Wiki liegt bei Kanka? Dann entsteht hier zuerst eine Welt, in die der Import geht.</p>
    <form class="reihe" onsubmit={legeAn}>
      <Textfeld beschriftung="Name der Welt" bind:wert={name} />
      <div class="unten"><Knopf type="submit" disabled={beschaeftigt || !name.trim()}>Welt anlegen</Knopf></div>
    </form>
  {:else}
    <p class="leise">Die Welt „{name}“ ist angelegt. Wähle jetzt den Kanka-Export.</p>
  {/if}
</Karte>
{#if bereich}
  <KankaKarte {bereich} />
{/if}
<EinspielKarte neu />

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--abstand-3);
  }
  .unten {
    align-self: flex-end;
  }
</style>
