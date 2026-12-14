<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = { titel?: string; children: Snippet };
  let { titel, children }: Props = $props();
  const id = $props.id();
</script>

<section class="karte" aria-labelledby={titel ? id : undefined}>
  {#if titel}<h2 {id}>{titel}</h2>{/if}
  {@render children()}
</section>

<style>
  .karte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--verlauf-flaeche);
    box-shadow: var(--schatten-1);
  }
</style>
