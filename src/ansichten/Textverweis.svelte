<script lang="ts">
  // „Artikel verlinken“ unter einem Schreibfeld (0.5.7): sucht einen Artikel
  // und setzt den Verweis an die Stelle des Zeigers.
  import { tick } from "svelte";
  import Knopf from "../design/Knopf.svelte";
  import { alsVerweis, fuegeEin } from "../lib/notiztext";
  import Artikelwahl from "./Artikelwahl.svelte";

  let { bereich, feld, text, ontext }: { bereich: string; feld: HTMLTextAreaElement | null; text: string; ontext: (text: string) => void } = $props();
  let offen = $state(false);
  let suche = $state<HTMLElement | null>(null);
  async function oeffne() {
    offen = true;
    await tick();
    suche?.querySelector("input")?.focus();
  }
</script>

{#if offen}
  <div bind:this={suche}>
  <Artikelwahl
    {bereich}
    beschriftung="Artikel im Text verlinken"
    platzhalter="Artikel zum Verlinken suchen …"
    onwahl={async (a) => {
      const neu = fuegeEin(text, feld?.selectionStart ?? text.length, alsVerweis(a.titel, a.kennung));
      ontext(neu.text);
      offen = false;
      await tick();
      feld?.focus();
      feld?.setSelectionRange(neu.stelle, neu.stelle);
    }}
  />
  </div>
{:else}
  <Knopf art="still" onclick={oeffne}>Artikel verlinken</Knopf>
{/if}
