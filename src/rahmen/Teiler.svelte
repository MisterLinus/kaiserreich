<script lang="ts">
  // Der Griff zwischen den beiden Hälften der geteilten Ansicht. Man zieht
  // ihn mit Maus oder Finger; mit der Tastatur gehen die Pfeiltasten, ein
  // Doppelklick stellt wieder halb und halb ein.
  import { ANTEIL_MAX, ANTEIL_MIN } from "../lib/arbeitsflaeche.svelte";

  let { anteil, onanteil }: { anteil: number; onanteil: (prozent: number) => void } = $props();
  let zieht = $state(false);

  function bewege(ereignis: PointerEvent) {
    if (!zieht) return;
    const flaeche = (ereignis.currentTarget as HTMLElement).parentElement?.getBoundingClientRect();
    if (flaeche && flaeche.width > 0) onanteil(((ereignis.clientX - flaeche.left) / flaeche.width) * 100);
  }

  function taste(ereignis: KeyboardEvent) {
    const schritt = { ArrowLeft: -2, ArrowRight: 2 }[ereignis.key];
    if (schritt) onanteil(anteil + schritt);
    else if (ereignis.key === "Home") onanteil(ANTEIL_MIN);
    else if (ereignis.key === "End") onanteil(ANTEIL_MAX);
    else return;
    ereignis.preventDefault();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="teiler"
  class:zieht
  role="separator"
  aria-orientation="vertical"
  aria-label="Breite der beiden Hälften"
  aria-valuemin={ANTEIL_MIN}
  aria-valuemax={ANTEIL_MAX}
  aria-valuenow={anteil}
  tabindex="0"
  onpointerdown={(e) => {
    zieht = true;
try {
      e.currentTarget.setPointerCapture?.(e.pointerId);
    } catch {
      // Ohne Festhalten endet das Ziehen am Rand des Griffs.
    }
    e.preventDefault();
  }}
  onpointermove={bewege}
  onpointerup={() => (zieht = false)}
  onpointercancel={() => (zieht = false)}
  ondblclick={() => onanteil(50)}
  onkeydown={taste}
></div>

<style>
  .teiler {
    position: relative;
    flex: none;
    width: var(--abstand-1);
    background: var(--rand);
    cursor: col-resize;
    touch-action: none;
    transition: background var(--tempo);
  }
  /* Die Fläche zum Greifen ist breiter als der sichtbare Strich. */
  .teiler::before {
    content: "";
    position: absolute;
    inset: 0 calc(var(--abstand-2) * -1);
    z-index: 5;
  }
  .teiler:hover,
  .teiler.zieht,
  .teiler:focus-visible {
    background: var(--akzent);
  }
  @media (pointer: coarse) {
    .teiler::before {
      inset: 0 calc(var(--abstand-3) * -1);
    }
  }
</style>
