<script lang="ts">
  // Wo die Daten liegen und wie man den Ort wechselt. Dieselbe Karte steht
  // in den Einstellungen und im Einrichtungsassistenten.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, type Ortsart } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ORTSARTEN: Record<Ortsart, string> = {
    stick: "Stick-Modus: Die Daten liegen neben der App und reisen mit ihr mit.",
    gewaehlt: "Selbst gewählter Ordner",
    standard: "Standardordner in deinen Dokumenten",
    vorgabe: "Testordner, für diesen Start fest vorgegeben",
  };

  let beschaeftigt = $state(false);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  const aenderbar = $derived(z.hauptfenster && (z.ort?.art === "standard" || z.ort?.art === "gewaehlt"));

  async function wechsle(wie: "waehlen" | "standard") {
    beschaeftigt = true;
    meldung = null;
    try {
      if (await z.wechsleDatenordner(wie)) meldung = { art: "erfolg", text: "Kaiserreich arbeitet jetzt in diesem Ordner." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<Karte titel="Datenordner">
  {#if z.ort}
    <p data-testid="datenort"><code>{z.ort.pfad}</code></p>
    <p class="leise">{ORTSARTEN[z.ort.art]}</p>
    {#if aenderbar}
      <div class="reihe">
        <Knopf onclick={() => wechsle("waehlen")} disabled={beschaeftigt}>Anderen Ordner wählen …</Knopf>
        {#if z.ort.art === "gewaehlt"}
          <Knopf art="still" onclick={() => wechsle("standard")} disabled={beschaeftigt}>Zurück zum Standardordner</Knopf>
        {/if}
      </div>
      <p class="leise klein">
        Deine Einstellungen kommen mit, falls im neuen Ordner noch keine liegen. Arbeitsbereiche bleiben, wo sie sind: Zum Umziehen
        verschiebst du ihre Ordner im Explorer in den neuen Datenordner. Gelöste Fenster schließen beim Wechsel.
      </p>
    {:else if z.ort.art === "stick"}
      <p class="leise klein">Dieser Ort ist fest, solange neben der App der Ordner „Kaiserreich-Daten“ liegt.</p>
    {:else if !z.hauptfenster}
      <p class="leise klein">Den Ort änderst du im Hauptfenster.</p>
    {/if}
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
  }
</style>
