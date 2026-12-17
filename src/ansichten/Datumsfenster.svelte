<script lang="ts">
  // Ein Datum unter dem Titel eines Artikels. Ein Klick öffnet ein kleines
  // Fenster mit demselben Tag in allen Kalendern, mit Wochentag, Jahreszeit,
  // Jahresname und Jahresrhythmen.
  import type { Zeitzeile } from "../lib/kern";

  let { zeile }: { zeile: Zeitzeile } = $props();
  let offen = $state(false);
  let feld: HTMLElement | undefined = $state();
  const umrechnung = $derived(zeile.umrechnung ?? []);

  function draussen(e: PointerEvent) {
    if (offen && feld && !feld.contains(e.target as Node)) offen = false;
  }
  function taste(e: KeyboardEvent) {
    if (offen && e.key === "Escape") {
      e.stopPropagation();
      offen = false;
    }
  }
</script>

<svelte:window onpointerdown={draussen} onkeydown={taste} />

<span class="datum" bind:this={feld}>
  {#if umrechnung.length > 0}
    <button type="button" class="ausloeser" aria-expanded={offen} title="In allen Kalendern zeigen" onclick={() => (offen = !offen)}>{zeile.text}</button>
  {:else}
    {zeile.text}
  {/if}
  {#if offen}
    <div class="fenster" role="dialog" aria-label={`${zeile.art} in allen Kalendern`}>
      <dl>
        {#each umrechnung as u, i (i)}
          <dt>{u.kalender}</dt>
          <dd>
            <span class="tag">{u.text}</span>
            {#each [u.wochentag, u.jahreszeit, u.jahresname, ...u.rhythmen].filter(Boolean) as zusatz, j (j)}
              <span class="zusatz">{zusatz}</span>
            {/each}
          </dd>
        {/each}
      </dl>
    </div>
  {/if}
</span>

<style>
  .datum {
    position: relative;
  }
  .ausloeser {
    font: inherit;
    color: inherit;
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    text-decoration: underline dotted;
    text-underline-offset: 0.2em;
  }
  .ausloeser:hover,
  .ausloeser:focus-visible {
    color: var(--text);
  }
  .fenster {
    position: absolute;
    left: 50%;
    top: calc(100% + var(--abstand-1));
    transform: translateX(-50%);
    z-index: 30;
    min-width: 18rem;
    max-width: 28rem;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    text-align: left;
    color: var(--text);
  }
  dl {
    margin: 0;
    display: grid;
    gap: var(--abstand-1);
  }
  dt {
    font-weight: 600;
    font-size: var(--text-klein);
  }
  dd {
    margin: 0 0 var(--abstand-1);
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: baseline;
  }
  .zusatz {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .zusatz::before {
    content: "· ";
  }
</style>
