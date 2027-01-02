<script lang="ts">
  // Ein Fenster über dem Bogen (0.6.3): Überschrift, Inhalt, Knöpfe unten.
  import type { Snippet } from "svelte";
  import { dialogfokus } from "../../design/dialogfokus";
  type Props = { titel: string; breit?: boolean; /** Etwas breiter als üblich, für Ranglisten (0.6.27). */ mittel?: boolean; /** Fast so groß wie das Fenster der App (0.6.4). */ ganz?: boolean; /** Immer gleich hoch, damit die Knöpfe unten stehen bleiben (0.6.18). */ fest?: boolean; rechts?: Snippet; fuss?: Snippet; children: Snippet; onschliessen: () => void };
  let { titel, breit = false, mittel = false, ganz = false, fest = false, rechts, fuss, children, onschliessen }: Props = $props();
  const id = $props.id();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="hintergrund" use:dialogfokus={onschliessen} onclick={(e) => e.target === e.currentTarget && onschliessen()}>
  <div class="fenster" class:breit class:mittel class:ganz class:fest role="dialog" aria-modal="true" aria-labelledby={id}>
    <header>
      <h2 {id}>{titel}</h2>
      {@render rechts?.()}
    </header>
    <div class="inhalt">{@render children()}</div>
    {#if fuss}<footer>{@render fuss()}</footer>{/if}
  </div>
</div>

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-3);
    background: var(--schleier);
  }
  .fenster {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    width: min(36rem, 100%);
    max-height: 100%;
    min-height: 0;
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .mittel {
    width: min(46rem, 100%);
  }
  .breit {
    width: min(62rem, 100%);
  }
  .ganz {
    width: min(100rem, 100%);
    height: 100%;
  }
  .ganz .inhalt {
    flex: 1;
  }
  .fest {
    height: min(100%, 60rem);
  }
  .fest .inhalt {
    flex: 1;
    container-type: size;
  }
  header,
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-5);
  }
  header {
    border-bottom: var(--rahmen) solid var(--rand);
  }
  footer {
    justify-content: flex-start;
    border-top: var(--rahmen) solid var(--rand);
  }
  h2 {
    margin: 0;
    font-family: var(--bogen-schrift-titel, var(--schrift-titel));
    font-size: 1.5rem;
    font-weight: 400;
  }
  .inhalt {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-height: 0;
    padding: var(--abstand-4) var(--abstand-5);
    overflow: auto;
  }
</style>
