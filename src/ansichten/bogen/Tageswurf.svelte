<script lang="ts">
  // Der tägliche Wurf auf einen Grundwert (0.6.26). Gewürfelt wird immer in
  // der App, eine freie Wahl gibt es nicht.
  import Knopf from "../../design/Knopf.svelte";
  import { wuerfle } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { nameVon } from "../../lib/regelwerk";
  import { heuteGewuerfelt, setzeTageswurf, tageseintrag } from "../../lib/tageswurf";

  let { blatt, nurOffen = false }: { blatt: Bogenblatt; /** Nur zeigen, wenn nach dem Schlaf noch nicht gewürfelt ist. */ nurOffen?: boolean } = $props();
  const t = $derived(blatt.offen?.rechnung.taeglich);
  const jetzt = $derived(tageseintrag(blatt.bogen!));
  const schon = $derived(heuteGewuerfelt(blatt.bogen!));
  let fragt = $state(false);
  async function wirf() {
    fragt = false;
    const zahl = wuerfle(t!.ziele.length);
    await blatt.aendere((b) => setzeTageswurf(b, t!, zahl), `${t!.name}: ${zahl}, ${nameVon(t!.ziele[zahl - 1], buch.finde)} +${t!.wert}`);
  }
</script>

{#if t && !(nurOffen && schon)}
  <div class="tageswurf" role="group" aria-label={t.name}>
    <span class="text" aria-live="polite">
      <strong>{t.name}</strong>
      {#if jetzt}
        {nameVon(jetzt.ziel, buch.finde)} +{t.wert}, gewürfelt: {t.ziele.indexOf(jetzt.ziel ?? "") + 1}{jetzt.am ? ` (${new Date(jetzt.am).toLocaleString("de-DE", { dateStyle: "short", timeStyle: "short" })})` : ""}{schon ? "" : ". Ein neuer Tag: Du darfst neu würfeln."}
      {:else}
        Noch nicht gewürfelt.
      {/if}
    </span>
    {#if fragt}
      <span role="alert">Heute ist schon gewürfelt. Wirklich noch einmal? Der alte Wurf gilt dann nicht mehr.</span>
      <Knopf onclick={wirf}>Ja, neu würfeln</Knopf>
      <Knopf art="still" onclick={() => (fragt = false)}>Nein</Knopf>
    {:else}
      <Knopf onclick={() => (schon ? (fragt = true) : wirf())}>1W{t.ziele.length} würfeln</Knopf>
    {/if}
  </div>
{/if}

<style>
  .tageswurf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    margin-top: var(--abstand-2);
  }
  .text {
    flex: 1 1 12rem;
  }
</style>
