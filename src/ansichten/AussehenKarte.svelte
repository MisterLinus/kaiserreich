<script lang="ts">
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { wendeAussehenAn } from "../design/aussehen";
  import {
    fehlertext,
    hintergrundUrl,
    speichereAussehen,
    waehleHintergrund,
    type Aussehen,
    type AussehenAntwort,
    type Design,
    type Schrift,
  } from "../lib/kern";

  // `stand` meldet den jeweils gespeicherten Stand nach außen, damit die
  // Karte beim nächsten Öffnen dort weitermacht.
  // `teil` wählt, was die Karte zeigt: die Darstellung, die Leistung oder beides.
  let {
    start,
    stand = $bindable(),
    teil = "alles",
  }: { start: AussehenAntwort; stand?: AussehenAntwort | null; teil?: "alles" | "darstellung" | "leistung" } = $props();

  // svelte-ignore state_referenced_locally
  let antwort = $state(start);
  // svelte-ignore state_referenced_locally
  let aussehen = $state<Aussehen>({ ...start.aussehen });
  // svelte-ignore state_referenced_locally
  let fehler = $state<string | null>(start.warnung);

  const STANDARDFARBE = "#6b5a45";
  const DESIGNS: { wert: Design; anzeige: string }[] = [
    { wert: "system", anzeige: "Wie Windows" },
    { wert: "dunkel", anzeige: "Dunkel" },
    { wert: "hell", anzeige: "Hell" },
  ];
  const SCHRIFTEN: { wert: Schrift; anzeige: string }[] = [
    { wert: "standard", anzeige: "Standard (Segoe UI)" },
    { wert: "serife", anzeige: "Mit Serifen (Georgia)" },
    { wert: "breit", anzeige: "Breit (Verdana)" },
  ];
  const GROESSEN = [50, 62, 75, 87, 100, 112, 125, 150, 175, 200].map((wert) => ({ wert, anzeige: `${wert} %` }));

  /** Zeigt die Änderung sofort, ohne zu speichern (etwa beim Ziehen). */
  function zeige() {
    wendeAussehenAn(aussehen, hintergrundUrl(antwort));
  }

  async function speichere() {
    zeige();
    try {
      antwort = await speichereAussehen($state.snapshot(aussehen) as Aussehen);
      stand = antwort;
      aussehen = { ...antwort.aussehen };
      fehler = null;
      zeige();
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  async function bildWaehlen() {
    try {
      const neu = await waehleHintergrund();
      if (neu) {
        antwort = neu;
        stand = neu;
        aussehen = { ...neu.aussehen };
        fehler = null;
        zeige();
      }
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  function bildEntfernen() {
    aussehen.hintergrund = null;
    antwort = { ...antwort, hintergrund_pfad: null };
    speichere();
  }

  function farbeZuruecksetzen() {
    aussehen.fensterfarbe = null;
    speichere();
  }
</script>

<Karte titel={teil === "leistung" ? "Leistung" : "Aussehen"}>
  {#if teil !== "leistung"}
  <div class="reihe">
    <Auswahl beschriftung="Design" bind:wert={aussehen.design} moeglichkeiten={DESIGNS} onchange={speichere} />
    <Auswahl beschriftung="Schrift" bind:wert={aussehen.schrift} moeglichkeiten={SCHRIFTEN} onchange={speichere} />
    <Auswahl beschriftung="Schriftgröße" bind:wert={aussehen.schriftgrad} moeglichkeiten={GROESSEN} onchange={speichere} />
  </div>

  <div class="reihe">
    <label class="farbe">
      <span class="leise klein">Fensterfarbe</span>
      <input
        type="color"
        value={aussehen.fensterfarbe ?? STANDARDFARBE}
        oninput={(e) => {
          aussehen.fensterfarbe = e.currentTarget.value;
          zeige();
        }}
        onchange={speichere}
      />
    </label>
    <Knopf art="still" onclick={farbeZuruecksetzen} disabled={!aussehen.fensterfarbe}>Standardfarbe</Knopf>
  </div>

  <div class="reihe">
    <Knopf onclick={bildWaehlen}>Hintergrundbild wählen …</Knopf>
    {#if aussehen.hintergrund}
      <Knopf art="still" onclick={bildEntfernen}>Bild entfernen</Knopf>
      <label class="regler">
        <span class="leise klein">Stärke des Bildes: {aussehen.hintergrund_staerke} %</span>
        <input type="range" min="5" max="100" step="5" bind:value={aussehen.hintergrund_staerke} oninput={zeige} onchange={speichere} />
      </label>
    {/if}
  </div>
  {#if aussehen.hintergrund}
    <p class="leise klein" data-testid="hintergrundname">Aktuelles Bild: {aussehen.hintergrund}</p>
  {/if}

  {/if}
  {#if teil !== "darstellung"}
    <Schalter beschriftung="Sparmodus (keine Bewegung)" bind:an={aussehen.sparmodus} onchange={speichere} />
    {#if teil === "leistung"}
      <p class="leise">
        Der Sparmodus schaltet Übergänge und Bewegung ab. Das Hauptmenü zeigt dann ein ruhiges Bild, statt zu wechseln, und Videos
        im Hintergrund bleiben stehen. Das schont schwächere Rechner und den Akku.
      </p>
    {/if}
  {/if}

  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {/if}
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3) var(--abstand-4);
  }
  .farbe,
  .regler {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .regler {
    flex: 1 1 12rem;
  }
  input[type="color"] {
    width: calc(var(--ziel) * 1.6);
    height: var(--ziel);
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    cursor: pointer;
  }
  input[type="range"] {
    width: 100%;
    height: var(--ziel);
    accent-color: var(--akzent);
  }
</style>
