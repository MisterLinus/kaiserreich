<script lang="ts">
  // Die eigene Fensterleiste in Fensterfarbe. Sie ersetzt die Titelleiste
  // von Windows: An ihr zieht man das Fenster, rechts sitzen Minimieren,
  // Maximieren und Schließen. Nur im Vollbild versteckt sie sich und kommt
  // hervor, sobald man den oberen Bildschirmrand berührt.
  import Zeichen from "../design/Zeichen.svelte";
  import Namensknopf from "./Namensknopf.svelte";
  import FeedbackFenster from "../ansichten/FeedbackFenster.svelte";
  import { fensterAktion, type Fensteraktion } from "../lib/kern";
  import { UPDATE } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { titel }: { titel: string } = $props();
  const z = holeZustand();

  const versteckt = $derived(z.modus === "vollbild");
  // Schritt 12g: Feedback an die Spielleitung, nur für Spieler (E-125).
  const feedbackMoeglich = $derived(!!z.schutz?.spieler && z.bereit && !z.gesperrt);
  let feedbackOffen = $state(false);
  // Endet die Anmeldung, geht das Fenster beim nächsten Mal nicht von selbst wieder auf.
  $effect(() => {
    if (!feedbackMoeglich) feedbackOffen = false;
  });
  const aktion = (art: Fensteraktion) => {
    if (art === "schliessen") void z.schliesseFenster();
    else fensterAktion(art).catch(() => {});
  };
</script>

{#if versteckt}
  <div class="rand" aria-hidden="true"></div>
{/if}
<header class="leiste" class:versteckt data-tauri-drag-region={versteckt ? undefined : ""}>
  {#if z.ansicht === "arbeit"}
    <button
      type="button"
      class="knopf"
      aria-label={z.seitenleiste ? "Seitenleiste ausblenden" : "Seitenleiste einblenden"}
      aria-pressed={z.seitenleiste}
      title="Seitenleiste"
      onclick={() => z.schalteSeitenleiste()}
    >
      <Zeichen name="menue" />
    </button>
  {:else}
    <span class="luecke" data-tauri-drag-region={versteckt ? undefined : ""}></span>
  {/if}
  <img src="/logo.png" alt="" width="20" height="20" data-tauri-drag-region={versteckt ? undefined : ""} />
  <span class="titel" data-testid="fenstertitel" data-tauri-drag-region={versteckt ? undefined : ""}>{titel}</span>

  <div class="fensterknoepfe">
    {#if z.bereit && !z.gesperrt}
      {#if !z.schutz?.ansicht}
      <button
        type="button"
        class="knopf"
        aria-label="Rückgängig"
        title={z.verlauf.naechsterZurueck ? `Rückgängig: ${z.verlauf.naechsterZurueck.name}` : "Nichts zum Rückgängigmachen"}
        disabled={!z.verlauf.naechsterZurueck || z.verlauf.arbeitet}
        onclick={() => z.zurueck()}
      >
        <Zeichen name="zurueck" />
      </button>
      <button
        type="button"
        class="knopf"
        aria-label="Wiederholen"
        title={z.verlauf.naechsterWieder ? `Wiederholen: ${z.verlauf.naechsterWieder.name}` : "Nichts zum Wiederholen"}
        disabled={!z.verlauf.naechsterWieder || z.verlauf.arbeitet}
        onclick={() => z.wiederhole()}
      >
        <Zeichen name="wieder" />
      </button>
      <button type="button" class="knopf" aria-label="Jetzt sichern" title="Jetzt sichern" onclick={() => z.sichere()}>
        <Zeichen name="sichern" />
      </button>
      {/if}
      <!-- 0.6.11: alles kleiner, damit mehr auf den Bildschirm passt. -->
      {#if z.aussehen}
        <button type="button" class="knopf" aria-label="Kompakte Ansicht" aria-pressed={z.kompakt} title={z.kompakt ? "Kompakte Ansicht ist an: zurück zur vorigen Größe" : "Kompakte Ansicht: alles kleiner, damit mehr hineinpasst"} onclick={() => z.schalteKompakt()}>
          <Zeichen name="kompakt" />
        </button>
      {/if}
      <!-- 0.6.1: der Bereich „Pen & Paper“, für Spieler, sobald sie Regeln haben (0.6.4). -->
      {#if z.darfPenPaper && z.hauptfenster}
        <button type="button" class="knopf" aria-label="Pen &amp; Paper" title="Pen &amp; Paper: Charaktere und Regeln" onclick={() => z.oeffnePenPaper()}>
          <Zeichen name="wuerfel" />
        </button>
      {/if}
      <!-- 0.6.0: nur für die Spielleitung, nie in der Spieleransicht. -->
      {#if z.rolle === "admin" && z.hauptfenster}
        <button type="button" class="knopf" aria-label="Update" title="Update: die Schritte für eine neue Version" onclick={() => z.oeffneSeite(UPDATE)}>
          <Zeichen name="update" />
        </button>
      {/if}
      {#if z.nichtStoeren && z.rolle === "admin"}
        <button type="button" class="knopf" aria-label="Nicht stören ausschalten" title="Nicht stören ist an: Meldungen über Spieler warten im Postfach" onclick={() => z.setzeNichtStoeren(false)}>
          <Zeichen name="mond" />
        </button>
      {/if}
      {#if z.hauptfenster}
        <Namensknopf />
      {/if}
      {#if z.schutz?.eingerichtet && z.hauptfenster}
        <button type="button" class="knopf" aria-label="App sperren" title="App sperren" onclick={() => z.sperre()}>
          <Zeichen name="schloss" />
        </button>
      {/if}
    {/if}
    {#if !z.hauptfenster}
      <button type="button" class="knopf breit" title="Alle Tabs zurück ins Hauptfenster" onclick={() => z.dockeAn()}>
        <Zeichen name="andocken" /> <span>Andocken</span>
      </button>
    {/if}
    {#if versteckt}
      <button type="button" class="knopf breit" onclick={() => z.setzeModus("fenster")}>
        <Zeichen name="fenster" /> <span>Als Fenster</span>
      </button>
    {/if}
    {#if feedbackMoeglich}
      <button type="button" class="knopf breit" title="Feedback an die Spielleitung" onclick={() => (feedbackOffen = true)}>
        <Zeichen name="sprechblase" /> <span>Feedback</span>
      </button>
    {/if}
    <button type="button" class="knopf" aria-label="Minimieren" title="Minimieren" onclick={() => aktion("minimieren")}>
      <Zeichen name="minimieren" />
    </button>
    {#if !versteckt}
      <button type="button" class="knopf" aria-label="Maximieren oder verkleinern" title="Maximieren" onclick={() => aktion("maximieren")}>
        <Zeichen name="maximieren" />
      </button>
    {/if}
    <button type="button" class="knopf schliessen" aria-label="Schließen" title="Schließen" onclick={() => aktion("schliessen")}>
      <Zeichen name="schliessen" />
    </button>
  </div>
</header>
{#if feedbackOffen && feedbackMoeglich}
  <FeedbackFenster seite={titel} version={z.info?.version ?? ""} onschliessen={() => (feedbackOffen = false)} />
{/if}

<style>
  .leiste {
    display: flex;
    align-items: stretch;
    gap: var(--abstand-2);
    height: var(--leistenhoehe);
    flex: none;
    background: var(--leiste);
    border-bottom: var(--rahmen) solid var(--rand);
    user-select: none;
    -webkit-user-select: none;
  }
  .leiste.versteckt {
    position: fixed;
    inset: var(--testband) 0 auto 0;
    z-index: 20;
    box-shadow: var(--schatten-1);
    transform: translateY(-100%);
    transition: transform var(--tempo);
  }
  .rand {
    position: fixed;
    inset: var(--testband) 0 auto 0;
    /* Schmal, damit die Tabs darunter bis fast ganz oben klickbar bleiben. */
    height: 3px;
    z-index: 19;
  }
  .rand:hover + .leiste,
  .leiste.versteckt:hover,
  .leiste.versteckt:focus-within {
    transform: none;
  }
  .luecke {
    width: var(--abstand-2);
  }
  img {
    align-self: center;
    pointer-events: auto;
  }
  .titel {
    flex: 1;
    min-width: 0;
    align-self: center;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .fensterknoepfe {
    display: flex;
    margin-left: auto;
  }
  .knopf:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-2);
    min-width: var(--ziel);
    padding: 0 var(--abstand-2);
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--text-klein);
    cursor: pointer;
    transition: background var(--tempo);
  }
  .knopf.breit {
    padding: 0 var(--abstand-3);
    white-space: nowrap;
  }
  .knopf:hover {
    background: color-mix(in oklab, var(--text) 12%, transparent);
  }
  .knopf.schliessen:hover {
    background: var(--gefahr);
    color: var(--flaeche-1);
  }
  .knopf:focus-visible {
    outline-offset: -3px;
  }
</style>
