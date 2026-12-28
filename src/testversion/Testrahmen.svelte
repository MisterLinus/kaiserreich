<script lang="ts">
  // Der Rahmen der Testversion (0.5.0, Schritt 1): oben ein farbiges Band,
  // das sich nicht wegklicken lässt, darunter die gewöhnliche App oder, solange
  // keine Testwelt offen ist, die Seite „Testwelt“.
  import { onMount } from "svelte";
  import App from "../App.svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Zeichen from "../design/Zeichen.svelte";
  import { fensterAktion, type Teststand } from "../lib/kern";
  import { live } from "../lib/live.svelte";
  import Testweltseite from "./Testweltseite.svelte";
  import { zeitpunkt } from "./texte";

  let { stand }: { stand: Teststand } = $props();

  let fenster = $state<HTMLDialogElement | null>(null);
  let seite = $state<ReturnType<typeof Testweltseite> | null>(null);
  let marke = $state<HTMLElement | null>(null);
  let offen = $state(false);
  let vorgefuehrt = $state(false);

  const text = $derived(stand.testwelt?.probe ? `Erfundene Probewelt, ${live.an ? "mit dem Testserver verbunden" : "gerade nicht mit dem Testserver verbunden"}` : stand.testwelt ? `Kopie der Welt vom ${zeitpunkt(stand.testwelt.vom)}` : "noch keine Testwelt");

  $effect(() => {
    if (offen) fenster?.showModal?.();
  });

  // Eine Präsentation im Vollbild liegt über allem anderen, auch über dem
  // Band. Die Marke kommt erst danach nach oben und liegt damit darüber.
  function vollbildwechsel() {
    vorgefuehrt = document.fullscreenElement !== null;
    if (marke?.matches(":popover-open")) marke.hidePopover();
    if (vorgefuehrt) marke?.showPopover?.();
  }

  onMount(() => {
    live.beginne();
    document.documentElement.style.setProperty("--testband", "1.75rem");
    document.title = "TESTVERSION Kaiserreich";
    document.addEventListener("fullscreenchange", vollbildwechsel);
    return () => {
      document.documentElement.style.removeProperty("--testband");
      document.removeEventListener("fullscreenchange", vollbildwechsel);
    };
  });

  /** Führt aus dem Testprotokoll zu einer Karte der Einstellungen. */
  function zeige(ziel: string) {
    if (fenster?.close) fenster.close();
    offen = false;
    window.dispatchEvent(new CustomEvent("kaiserreich-einstellung", { detail: ziel }));
  }

  const aktion = (art: "minimieren" | "schliessen") => void fensterAktion(art).catch(() => {});
</script>

<div class="band" data-testid="testband" data-tauri-drag-region>
  <strong data-tauri-drag-region>TESTVERSION</strong>
  <span class="text" data-tauri-drag-region>{text}</span>
  {#if stand.offen}
    <button type="button" onclick={() => (offen = true)}>Testwelt und Protokoll</button>
  {:else}
    <button type="button" aria-label="Minimieren" title="Minimieren" onclick={() => aktion("minimieren")}><Zeichen name="minimieren" /></button>
    <button type="button" aria-label="Schließen" title="Schließen" onclick={() => aktion("schliessen")}><Zeichen name="schliessen" /></button>
  {/if}
</div>
<div class="platz">
  {#if stand.offen}
    <App />
  {:else}
    <main class="allein"><Testweltseite {stand} /></main>
  {/if}
</div>
<div class="marke" popover="manual" bind:this={marke} data-testid="testmarke">TESTVERSION</div>

{#if offen}
  <!-- Tasten gehören hier dem Fenster und nicht der App dahinter. Esc nimmt
       schon `dialogfokus`: Ein zweites `cancel` ohne neue Eingabe ließe sich
       nicht mehr verhindern, und das Fenster ginge ohne Frage zu. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <dialog bind:this={fenster} use:dialogfokus={() => void seite?.schliesse()} aria-label="Testwelt und Protokoll" onclose={() => (offen = false)} oncancel={(e) => (e.preventDefault(), void seite?.schliesse())} onkeydown={(e) => e.stopPropagation()}>
    <Testweltseite bind:this={seite} {stand} onschliessen={() => (fenster?.close ? fenster.close() : (offen = false))} onziel={zeige} />
  </dialog>
{/if}

<style>
  .band {
    position: fixed;
    inset: 0 0 auto 0;
    /* Über allem, was die App selbst darüberlegt. */
    z-index: 100000;
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    box-sizing: border-box;
    height: var(--testband);
    padding: 0 var(--abstand-3);
    background: var(--testfarbe);
    color: var(--auf-testfarbe);
    font-family: var(--schrift-text);
    font-size: 0.875rem;
    user-select: none;
    -webkit-user-select: none;
  }
  strong {
    letter-spacing: 0.08em;
  }
  .text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .band button {
    display: inline-flex;
    align-items: center;
    height: 100%;
    min-height: 0;
    padding: 0 var(--abstand-3);
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    white-space: nowrap;
    text-decoration: underline;
    cursor: pointer;
  }
  .band button:hover {
    background: color-mix(in oklab, var(--auf-testfarbe) 20%, transparent);
  }
  .band button:focus-visible {
    outline: var(--fokusbreite) solid var(--auf-testfarbe);
    outline-offset: -4px;
  }
  .platz {
    padding-top: var(--testband);
  }
  .allein {
    height: calc(100vh - var(--testband));
    overflow: auto;
    background: var(--flaeche-0);
  }
  .marke {
    position: fixed;
    inset: auto var(--abstand-3) var(--abstand-3) auto;
    margin: 0;
    padding: var(--abstand-1) var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: var(--testfarbe);
    color: var(--auf-testfarbe);
    font-family: var(--schrift-text);
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    pointer-events: none;
  }
  dialog {
    width: min(56rem, calc(100vw - 2rem));
    max-height: calc(100vh - 5rem);
    margin: calc(var(--testband) + var(--abstand-5)) auto auto;
    padding: 0;
    overflow: auto;
    border: 2px solid var(--testfarbe);
    border-radius: var(--ecke-2);
    background: var(--flaeche-0);
  }
  dialog::backdrop {
    background: var(--schleier);
  }
</style>
