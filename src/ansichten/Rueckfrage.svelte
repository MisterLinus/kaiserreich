<script lang="ts">
  // Eine Rückfrage vor einem Schritt, der viel ändert: Titel, ein Text, die
  // ersten Namen einer Liste und zwei Knöpfe. Esc und der Nein-Knopf ändern nichts.
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";

  let {
    titel,
    text,
    namen = [],
    weitere = 0,
    nachsatz = "",
    knopf,
    nein = "Abbrechen",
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
    /** Steht unter den Namen. */
    nachsatz?: string;
    knopf: string;
    /** Wo „Abbrechen“ selbst gefragt ist, muss hier etwas anderes stehen. */
    nein?: string;
    gefahr?: boolean;
    onja: () => void;
    onnein: () => void;
  } = $props();
  /** Zwei Rückfragen übereinander brauchen verschiedene Namen im Dokument. */
  const id = $props.id();
</script>

<div class="hintergrund" use:dialogfokus={onnein}>
  <div class="fenster" role="alertdialog" aria-modal="true" aria-labelledby="{id}-titel" aria-describedby="{id}-text">
    <h2 id="{id}-titel">{titel}</h2>
    <p id="{id}-text">{text}</p>
    {#if namen.length}
      <ul class="namen" aria-label="Betroffen">
        {#each namen as n, i (i)}<li>{n}</li>{/each}
        {#if weitere > 0}<li class="leise">und {weitere} weitere</li>{/if}
      </ul>
    {/if}
    {#if nachsatz}<p>{nachsatz}</p>{/if}
    <div class="knoepfe">
      <Knopf art="still" onclick={onnein}>{nein}</Knopf>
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
