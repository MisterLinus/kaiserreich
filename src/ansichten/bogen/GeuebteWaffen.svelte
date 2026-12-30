<script lang="ts">
  // Zusätzlich geübte Waffen (0.6.12): außerhalb der Regeln, mit einem Grund.
  // Sie stehen am Bogen wie von Hand gegeben und zählen bei keiner Grenze mit.
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { gibVonHand, nimmVonHand } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const b = $derived(blatt.bogen!);
  const dazu = $derived((b.wahl ?? []).filter((w) => w.art === "geuebt" && w.von_hand));
  const schon = $derived(new Set((b.wahl ?? []).filter((w) => w.art === "geuebt").map((w) => w.vorlage)));
  const selbst = $derived(new Set((blatt.rechnung?.geuebt ?? []).map((w) => w.name)));
  const frei = $derived(buch.eintraege.filter((e) => e.liste === "waffe" && !schon.has(e.id) && !selbst.has(e.name)).sort((x, y) => x.name.localeCompare(y.name, "de")));
  const name = (id: string | undefined) => buch.finde(id ?? "")?.name ?? "Unbekannte Waffe";

  let offen = $state<{ waffe: string; grund: string } | null>(null);
  const bereit = $derived(!!offen?.waffe && !!offen.grund.trim());

  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    const eintrag = buch.finde(offen?.waffe ?? "");
    if (!offen || !bereit || !eintrag) return;
    const grund = offen.grund;
    if (await blatt.aendere((x) => gibVonHand(x, eintrag, grund), `„${eintrag.name}“ als geübt eingetragen`)) offen = null;
  }
</script>

{#if blatt.rechnung?.geuebt?.length}
  <h3>Von selbst geübt</h3>
  <p>{blatt.rechnung.geuebt.map((w) => w.name).join(", ")} <span class="leise">durch {[...new Set(blatt.rechnung.geuebt.flatMap((w) => w.quellen))].join(" und ")}</span></p>
{/if}
<h3>Zusätzlich geübte Waffen</h3>
{#each dazu as w (w.id)}
  <article>
    <div class="was">
      <strong>{name(w.vorlage)}</strong>
      {#if w.text}<span class="leise">{w.text}</span>{/if}
    </div>
    <Knopf art="still" aria-label={`„${name(w.vorlage)}“ ist nicht mehr zusätzlich geübt`} onclick={() => blatt.aendere((x) => nimmVonHand(x, w.id), `„${name(w.vorlage)}“ ist nicht mehr geübt`)}>Wegnehmen</Knopf>
  </article>
{:else}
  {#if !offen}<p class="leise">Kann dein Charakter mit einer Waffe umgehen, die ihm die Regeln nicht geben? Dann trag sie hier ein. Sie trifft ohne den Abzug für Ungeübte, und ihre Kampftechnik gehört dazu.</p>{/if}
{/each}

{#if offen}
  <form onsubmit={sichere} aria-label="Zusätzlich geübte Waffe">
    <Auswahl nebenbei beschriftung="Waffe" bind:wert={offen.waffe} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...frei.map((e) => ({ wert: e.id, anzeige: e.name }))]} />
    <Textfeld beschriftung="Begründung (nötig)" bind:wert={offen.grund} maxlength={200} placeholder="Beim alten Jäger gelernt" />
    <div class="knoepfe">
      <Knopf art="haupt" type="submit" disabled={!bereit}>Eintragen</Knopf>
      <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
    </div>
  </form>
{:else if frei.length}
  <div><Knopf onclick={() => (offen = { waffe: "", grund: "" })}>Waffe als geübt eintragen</Knopf></div>
{/if}

<style>
  h3 {
    margin: var(--abstand-4) 0 0;
    font-size: var(--text-gross);
  }
  p {
    margin: 0;
  }
  article {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .was {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-3);
    flex: 1 1 14rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  form {
    display: grid;
    gap: var(--abstand-3);
    padding: var(--abstand-3) 0;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
