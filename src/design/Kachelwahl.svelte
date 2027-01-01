<script lang="ts" generics="W extends string">
  // Eine Auswahl aus Kacheln (0.6.27): genau eine gilt. Darunter stecken
  // gewöhnliche Auswahlpunkte, deshalb wandern die Pfeiltasten von selbst.
  import type { Snippet } from "svelte";

  type Kachel = { wert: W; anzeige: string; erklaerung?: string; gesperrt?: boolean };
  type Props = {
    beschriftung: string;
    wert: W | null;
    moeglichkeiten: readonly Kachel[];
    disabled?: boolean;
    onwahl: (wert: W) => void;
    /** Was oben in der Kachel zu sehen ist. */
    bild?: Snippet<[W]>;
  };
  let { beschriftung, wert, moeglichkeiten, disabled = false, onwahl, bild }: Props = $props();
  const gruppe = $props.id();
</script>

<fieldset {disabled}>
  <legend>{beschriftung}</legend>
  <div class="kacheln" class:mitbild={!!bild}>
    {#each moeglichkeiten as m (m.wert)}
      <label class="kachel" class:gewaehlt={m.wert === wert} class:gesperrt={m.gesperrt}>
        <!-- Die Wahl zeigt, was gilt, nicht was geklickt wurde: Scheitert das Speichern, springt sie zurück. -->
        <input type="radio" name={gruppe} value={m.wert} checked={m.wert === wert} disabled={m.gesperrt} onchange={(e) => {
          onwahl(m.wert);
          e.currentTarget.checked = m.wert === wert;
        }} />
        {#if bild}<span class="bild" aria-hidden="true">{@render bild(m.wert)}</span>{/if}
        <strong>{m.anzeige}</strong>
        {#if m.erklaerung}<span class="leise klein">{m.erklaerung}</span>{/if}
      </label>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    margin-bottom: var(--abstand-2);
    padding: 0;
    font-weight: 600;
  }
  .kacheln {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
    gap: var(--abstand-2);
  }
  .mitbild {
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 9rem), 1fr));
  }
  .kachel {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    min-height: var(--ziel);
    padding: var(--abstand-3);
    border: 2px solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    overflow-wrap: anywhere;
    cursor: pointer;
    transition: border-color var(--tempo);
  }
  .kachel:hover:not(.gesperrt) {
    border-color: var(--akzent);
  }
  .gewaehlt {
    border-color: var(--akzent);
    background: var(--flaeche-2);
  }
  /* Nicht nur an der Farbe zu erkennen. */
  .gewaehlt strong::after {
    content: " ✓";
  }
  .gesperrt {
    cursor: default;
    opacity: 0.65;
  }
  .kachel:focus-within:has(:focus-visible) {
    outline: var(--fokusbreite) solid var(--fokus);
    outline-offset: 2px;
  }
  input {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
  }
  .bild {
    display: block;
    aspect-ratio: 16 / 10;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
  }
</style>
