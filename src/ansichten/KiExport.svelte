<script lang="ts">
  // KI-Export (0.4.5, getrennt seit 0.4.6): legt den Hauptartikel oder nur
  // seine Beiträge als Text in die Zwischenablage. Nur für die Spielleitung.
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeKiExport } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung, beitraege = false, offen = true, onfertig }: {
    bereich: string;
    kennung: string;
    /** Der Artikel hat Beiträge: Sie bekommen einen eigenen Knopf. */
    beitraege?: boolean;
    /** Steht das Menü drumherum offen? Beim Schließen fällt der Haken weg. */
    offen?: boolean;
    onfertig?: () => void;
  } = $props();
  const z = holeZustand();

  /** Gilt immer nur für einen Export, damit Geheimes nie aus Versehen mitgeht. */
  let mitGeheimem = $state(false);
  $effect(() => {
    if (!offen) mitGeheimem = false;
  });

  async function kopiere(teil: "artikel" | "beitraege") {
    const alles = mitGeheimem;
    mitGeheimem = false;
    onfertig?.();
    const was = teil === "artikel" ? "Der Artikel liegt" : "Die Beiträge liegen";
    try {
      const { text, ausgelassen } = await ladeKiExport(bereich, kennung, teil, alles);
      if (text === null) {
        z.melde(`Nichts kopiert: ${teil === "artikel" ? "Dieser Artikel ist" : "Hier sind alle Beiträge"} ganz geheim. Hake „Geheimes mitnehmen“ an, wenn du es trotzdem willst.`);
        return;
      }
      await navigator.clipboard.writeText(text);
      z.melde(alles ? `${was} in der Zwischenablage, auch Geheimes. Es ist mit „GEHEIM“ markiert.` : `${was} in der Zwischenablage.${ausgelassen ? " Geheimes ist nicht dabei." : ""}`);
    } catch (e) {
      z.melde(`Der Export hat nicht geklappt: ${fehlertext(e)}`, null, "fehler");
    }
  }
</script>

<Knopf art="still" title="Den Hauptartikel als Text für eine KI in die Zwischenablage legen" onclick={() => kopiere("artikel")}>KI-Export</Knopf>
{#if beitraege}
  <Knopf art="still" title="Nur die Beiträge als Text für eine KI in die Zwischenablage legen" onclick={() => kopiere("beitraege")}>KI-Export Beiträge</Knopf>
{/if}
<label><input type="checkbox" bind:checked={mitGeheimem} /> Geheimes mitnehmen</label>

<style>
  label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    cursor: pointer;
  }
</style>
