<script lang="ts">
  // Oben im Wiki: das Weltjahr des Zeitfilters (Phase 3, Schritt 5). Es gilt
  // für die ganze App. „Gegenwart“ schaltet den Filter aus; dann sieht jeder
  // Artikel aus wie ohne ihn. Ändert keine Datei.
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeWeltjahr, setzeWeltjahr, type Weltjahr } from "../lib/kern";
  import { weltjahr } from "../lib/wiki.svelte";

  let { bereich }: { bereich: string } = $props();

  let stand = $state<Weltjahr | null>(null);
  let eingabe = $state("");
  let fehler = $state<string | null>(null);

  // Beim Wechsel des Wikis und nach jeder Wahl neu lesen: Jedes Wiki liest
  // das Weltjahr in seinem eigenen Standardkalender.
  $effect(() => {
    const b = bereich;
    void weltjahr.stand;
    Promise.resolve(ladeWeltjahr(b))
      .then((j) => {
        if (b !== bereich || !j) return;
        stand = j;
        weltjahr.wahl = j.wahl;
        eingabe = j.wahl.text ?? "";
      })
      .catch(() => {});
  });

  async function waehle(aenderung: Partial<typeof weltjahr.wahl>) {
    fehler = null;
    try {
      const j = await setzeWeltjahr(bereich, { ...weltjahr.wahl, ...aenderung });
      if (!j) return;
      stand = j;
      weltjahr.wahl = j.wahl;
      eingabe = j.wahl.text ?? "";
      weltjahr.stand++;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  const aktiv = $derived(!!stand?.zeit);
</script>

<section class="weltjahr" class:aktiv aria-label="Weltjahr">
  <form
    class="reihe"
    onsubmit={(e) => {
      e.preventDefault();
      waehle({ text: eingabe.trim() || null });
    }}
  >
    <label class="beschriftung" for="weltjahr-eingabe">Weltjahr</label>
    <input
      id="weltjahr-eingabe"
      type="text"
      placeholder={stand?.gegenwart ? `Gegenwart (${stand.gegenwart})` : "Gegenwart"}
      bind:value={eingabe}
      aria-invalid={fehler ? "true" : undefined}
    />
    <Knopf type="submit">Zeigen</Knopf>
    {#if weltjahr.wahl.text}
      <Knopf art="still" onclick={() => waehle({ text: null })}>Gegenwart</Knopf>
    {/if}
  </form>
  {#if aktiv}
    <p class="stand">
      Das Wiki zeigt den Stand von <strong>{stand?.zeit?.text}</strong>.
    </p>
    <div class="reihe schalter">
      <label class="haken"><input type="checkbox" checked={weltjahr.wahl.blass} onchange={(e) => waehle({ blass: e.currentTarget.checked })} /> Unpassendes blass zeigen</label>
      <label class="haken"><input type="checkbox" checked={weltjahr.wahl.ausblenden} onchange={(e) => waehle({ ausblenden: e.currentTarget.checked })} /> Artikel außerhalb der Zeit ausblenden</label>
    </div>
  {:else if weltjahr.wahl.text && stand}
    <p class="leise klein">In diesem Wiki lässt sich „{weltjahr.wahl.text}“ nicht lesen, der Zeitfilter ist hier aus.</p>
  {/if}
  {#if fehler}<p class="fehler" role="alert">{fehler}</p>{/if}
</section>

<style>
  .weltjahr {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .weltjahr.aktiv {
    border-color: var(--akzent);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
  }
  .beschriftung {
    font-weight: 600;
  }
  input[type="text"] {
    flex: 1 1 14rem;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
  }
  .stand,
  .fehler {
    margin: 0;
  }
  .fehler {
    color: var(--gefahr);
  }
  .haken {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
  }
</style>
