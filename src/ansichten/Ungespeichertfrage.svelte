<script lang="ts">
  // Fragt, was mit ungespeicherten Änderungen geschehen soll, bevor sie mit
  // einem Seitenwechsel oder dem Schließen verschwinden (0.4.7).
  import Knopf from "../design/Knopf.svelte";
  import { ungespeichert } from "../lib/ungespeichert.svelte";

  const f = $derived(ungespeichert.frage);
</script>

{#if f}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="hintergrund"
    onkeydown={(e) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      f.antworte("bleiben");
    }}
  >
    <div class="fenster" role="alertdialog" aria-modal="true" aria-labelledby="ungespeichert-titel" aria-describedby="ungespeichert-text">
      <h2 id="ungespeichert-titel">{f.misslungen ? "Speichern hat nicht geklappt" : "Änderungen speichern?"}</h2>
      <p id="ungespeichert-text">
        {#if f.misslungen}Diese Änderungen sind noch nicht gespeichert:{:else}Hier gibt es Änderungen, die noch nicht gespeichert sind:{/if}
      </p>
      <ul>
        {#each f.namen as n, i (i)}<li>{n}</li>{/each}
      </ul>
      <div class="knoepfe">
        <Knopf art="still" onclick={() => f.antworte("bleiben")}>Hier bleiben</Knopf>
        <Knopf art="gefahr" onclick={() => f.antworte("verwerfen")}>Nicht speichern</Knopf>
        <!-- svelte-ignore a11y_autofocus -->
        <Knopf art="haupt" onclick={() => f.antworte("speichern")} autofocus>{f.misslungen ? "Nochmal speichern" : "Speichern"}</Knopf>
      </div>
    </div>
  </div>
{/if}

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 70;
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
  h2,
  p {
    margin: 0;
  }
  h2 {
    font-family: var(--schrift-titel);
  }
  ul {
    margin: 0;
    padding-left: var(--abstand-4);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    justify-content: flex-end;
  }
</style>
