<script lang="ts">
  // Das Menü, das Esc in einem Arbeitsbereich in den Vordergrund holt:
  // weiterarbeiten, ins Hauptmenü, zu den Einstellungen oder die App
  // schließen. Esc oder ein Klick daneben schließt es wieder.
  import Knopf from "../design/Knopf.svelte";
  import { fensterAktion } from "../lib/kern";
  import { EINSTELLUNGEN } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { onschliessen }: { onschliessen: () => void } = $props();
  const z = holeZustand();
  let erster = $state<HTMLElement | null>(null);

  $effect(() => {
    erster?.querySelector<HTMLElement>("button")?.focus();
  });

  function hauptmenue() {
    onschliessen();
    z.zumMenue();
  }

  function einstellungen() {
    onschliessen();
    z.flaeche.zeige(EINSTELLUNGEN);
  }

  async function beenden() {
    await z.sichereSitzung();
    fensterAktion("schliessen").catch(() => {});
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="schleier" onclick={(e) => e.target === e.currentTarget && onschliessen()}>
  <div class="menue" role="dialog" aria-modal="true" aria-labelledby="escmenue-titel">
    <h2 id="escmenue-titel">Kaiserreich</h2>
    <div class="knoepfe" bind:this={erster}>
      <Knopf art="haupt" onclick={onschliessen}>Weiterarbeiten</Knopf>
      <Knopf onclick={hauptmenue}>Hauptmenü</Knopf>
      <Knopf onclick={einstellungen}>Einstellungen</Knopf>
      <Knopf art="gefahr" onclick={beenden}>Kaiserreich schließen</Knopf>
    </div>
    <p class="leise klein">Esc schließt dieses Menü.</p>
  </div>
</div>

<style>
  .schleier {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 65%, transparent);
    backdrop-filter: blur(3px);
  }
  .menue {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    width: min(22rem, 100%);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--verlauf-flaeche);
    box-shadow: var(--schatten-2, var(--schatten-1));
    text-align: center;
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-titel);
  }
  .knoepfe {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .knoepfe :global(button) {
    width: 100%;
    justify-content: center;
  }
  p {
    margin: 0;
  }
</style>
