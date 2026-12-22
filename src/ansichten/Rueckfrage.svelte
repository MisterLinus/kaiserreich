<script lang="ts">
  // Eine Rückfrage vor einem Schritt, der viel ändert: Titel, ein Text, die
  // ersten Namen einer Liste und zwei Knöpfe. Esc und „Abbrechen“ ändern nichts.
  import Knopf from "../design/Knopf.svelte";

  let {
    titel,
    text,
    namen = [],
    weitere = 0,
    knopf,
    gefahr = false,
    onja,
    onnein,
  }: {
    titel: string;
    text: string;
    /** Die ersten Namen, die betroffen sind. */
    namen?: string[];
    /** So viele mehr sind betroffen, ohne genannt zu sein. */
    weitere?: number;
    knopf: string;
    gefahr?: boolean;
    onja: () => void;
    onnein: () => void;
  } = $props();
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="hintergrund"
  onkeydown={(e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onnein();
    }
  }}
>
  <div class="fenster" role="alertdialog" aria-modal="true" aria-labelledby="rueckfrage-titel" aria-describedby="rueckfrage-text">
    <h2 id="rueckfrage-titel">{titel}</h2>
    <p id="rueckfrage-text">{text}</p>
    {#if namen.length}
      <ul class="namen" aria-label="Betroffen">
        {#each namen as n, i (i)}<li>{n}</li>{/each}
        {#if weitere > 0}<li class="leise">und {weitere} weitere</li>{/if}
      </ul>
    {/if}
    <div class="knoepfe">
      <!-- svelte-ignore a11y_autofocus -->
      <Knopf art="still" onclick={onnein} autofocus>Abbrechen</Knopf>
      <Knopf art={gefahr ? "gefahr" : "haupt"} onclick={onja}>{knopf}</Knopf>
    </div>
  </div>
</div>

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .fenster {
    width: min(32rem, 100%);
    max-height: 100%;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: 0;
  }
  .namen {
    margin: 0;
    padding-left: var(--abstand-4);
    max-height: 14rem;
    overflow: auto;
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-2);
    justify-content: flex-end;
  }
  .leise {
    color: var(--text-leise);
  }
</style>
