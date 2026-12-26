<script lang="ts">
  // Ein langer Text am Charakter (0.6.5): formatiert zu lesen, nach einem
  // Klick ein einziges Schreibfeld. Enter macht nur eine neue Zeile.
  import { onDestroy, untrack } from "svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext, ladeVorschau } from "../../lib/kern";
  import { alsBlock, verbindeZeilen } from "../../lib/fliesstext";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Schreibfeld from "../Schreibfeld.svelte";

  let { text, beschriftung, fest = false, leer = "Noch leer.", onfertig }: { text: string; beschriftung: string; fest?: boolean; leer?: string; onfertig: (t: string) => Promise<unknown> } = $props();
  const z = holeZustand();
  const welt = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "");
  let html = $state<string | null>(null);
  // Wo noch nichts steht, ist das Schreibfeld gleich da, ohne die Schreibmarke zu holen.
  let schreibt = $state(untrack(() => !fest && !text.trim()));
  let geklickt = $state(false);
  let wert = $state(untrack(() => text));
  let zuletzt = untrack(() => text);
  let feld = $state<Schreibfeld>();
  let warten: ReturnType<typeof setTimeout> | undefined;

  // Kommt inzwischen etwas von außen, bleibt stehen, was gerade getippt wird.
  $effect(() => {
    const neu = text;
    untrack(() => {
      if (wert === zuletzt) wert = neu;
      zuletzt = neu;
    });
  });
  $effect(() => {
    if (schreibt || !welt || !wert.trim()) return;
    let gilt = true;
    // Ohne Welt oder bei einem Fehler steht der Text einfach so da.
    ladeVorschau(welt, [alsBlock(wert)]).then((h) => gilt && (html = h?.[0] ?? null), () => gilt && (html = null));
    return () => (gilt = false);
  });
  $effect(() => {
    if (!schreibt || wert === zuletzt) return;
    clearTimeout(warten);
    warten = setTimeout(sichere, 1500);
  });
  function sichere() {
    clearTimeout(warten);
    if (wert === zuletzt) return;
    zuletzt = wert;
    void onfertig(wert);
  }
  onDestroy(sichere);

  function klick(e: MouseEvent) {
    const link = (e.target as HTMLElement).closest?.("a");
    if (link) {
      e.preventDefault();
      if (link.dataset.artikel && !link.classList.contains("fehlt")) seitenblick.zeige(`${welt}/${link.dataset.artikel}`);
      else if (link.dataset.artikel) z.melde("Diesen Artikel gibt es hier nicht.");
      return;
    }
    if (!fest && !getSelection()?.toString()) schreibt = geklickt = true;
  }
  const WERKZEUGE = [["fett", "Fett"], ["kursiv", "Kursiv"], ["ueberschrift", "Überschrift"], ["liste", "Liste"], ["verweis", "Artikel verlinken"]] as const;
</script>

<svelte:window onbeforeunload={sichere} />
{#if schreibt}
  <div class="werkzeuge" role="toolbar" aria-label="Text gestalten">
    <!-- Der Text behält dabei die Schreibmarke. -->
    {#each WERKZEUGE as [art, name] (art)}<Knopf art="still" onmousedown={(e: MouseEvent) => e.preventDefault()} onclick={() => feld?.formatiere(art as never)}>{name}</Knopf>{/each}
    <Knopf art="still" title="Macht aus abgehackten Zeilen, etwa aus einer Tabelle, wieder ganze Sätze" onclick={() => (wert = verbindeZeilen(wert))}>Zeilen verbinden</Knopf>
    <Knopf art="haupt" onclick={() => (sichere(), (schreibt = false))}>Fertig</Knopf>
  </div>
  <Schreibfeld bind:this={feld} bereich={welt} bind:wert beschriftung={beschriftung} autofokus={geklickt} zeilen={10} nurtext />
{:else}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="gelesen" class:aenderbar={!fest} onclick={klick}>
    {#if !wert.trim()}<p class="leise">{leer}</p>
    {:else if html}{@html html}
    {:else}<p class="roh">{wert}</p>{/if}
  </div>
  {#if !fest}<div><Knopf onclick={() => (schreibt = geklickt = true)}>{wert.trim() ? "Text ändern" : "Schreiben"}</Knopf></div>{/if}
{/if}

<style>
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .gelesen {
    overflow-wrap: anywhere;
    line-height: 1.55;
  }
  .aenderbar {
    cursor: text;
  }
  .roh {
    white-space: pre-wrap;
  }
  .gelesen :global(:first-child) {
    margin-top: 0;
  }
  .gelesen :global(a) {
    color: var(--akzent-text);
  }
</style>
