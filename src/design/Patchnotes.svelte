<script lang="ts">
  // Zeigt Patch-Notes gegliedert: Überschriften, Absätze und Listen.
  import { leseNotizen, type Teil } from "../lib/notizen";

  /** `ganz`: in voller Höhe statt im eigenen Rollfeld (0.6.29). */
  let { text, ganz = false }: { text: string; ganz?: boolean } = $props();
  const bloecke = $derived(leseNotizen(text));
</script>

{#snippet zeile(teile: Teil[])}
  {#each teile as teil, nr (nr)}{#if teil.art === "fett"}<strong>{teil.text}</strong>{:else if teil.art === "kursiv"}<em>{teil.text}</em>{:else if teil.art === "code"}<code>{teil.text}</code>{:else}{teil.text}{/if}{/each}
{/snippet}

<div class="patchnotes" class:ganz data-testid="patchnotes">
  {#each bloecke as block, nr (nr)}
    {#if block.art === "titel"}
      <p class="titel stufe{block.stufe}" role="heading" aria-level={block.stufe + 2}>{@render zeile(block.teile)}</p>
    {:else if block.art === "liste"}
      {#if block.geordnet}
        <ol>
          {#each block.punkte as punkt, p (p)}<li>{@render zeile(punkt)}</li>{/each}
        </ol>
      {:else}
        <ul>
          {#each block.punkte as punkt, p (p)}<li>{@render zeile(punkt)}</li>{/each}
        </ul>
      {/if}
    {:else}
      <p>{@render zeile(block.teile)}</p>
    {/if}
  {/each}
</div>

<style>
  .patchnotes {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    max-height: 22rem;
    overflow: auto;
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    overflow-wrap: anywhere;
  }
  .ganz {
    max-height: none;
  }
  .titel {
    margin-top: var(--abstand-2);
    font-weight: 700;
    color: var(--akzent);
  }
  .titel:first-child {
    margin-top: 0;
  }
  .stufe1 {
    font-size: 1.15rem;
  }
  .stufe3 {
    color: inherit;
  }
  ul,
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding-left: var(--abstand-5);
  }
  code {
    font-size: var(--text-klein);
  }
</style>
