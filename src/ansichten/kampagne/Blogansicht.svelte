<script lang="ts">
  // Die Beiträge eines Blogs zum Lesen, der neueste zuerst (0.6.9).
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import type { Blogbeitrag } from "../../lib/kern";
  import Langtext from "../bogen/Langtext.svelte";

  let { kampagne, beitraege }: { kampagne: string; beitraege: Blogbeitrag[] } = $props();
  $effect(() => {
    for (const b of beitraege) for (const n of b.bilder) kampagnen.hole(kampagne, n);
  });
  const tag = (am: number) => new Date(am).toLocaleDateString("de-DE", { dateStyle: "long" });
  const fertig = async () => {};
</script>

{#each beitraege as b (b.id)}
  <article>
    <h3>{b.titel || "Ohne Titel"}</h3>
    <p class="leise">{tag(b.am)}</p>
    {#if b.text}<Langtext fest text={b.text} beschriftung={b.titel || "Beitrag"} onfertig={fertig} />{/if}
    {#each b.bilder as n (n)}{#if kampagnen.datei(kampagne, n)}<img src={kampagnen.datei(kampagne, n)} alt={`Bild zu: ${b.titel || "Beitrag"}`} />{/if}{/each}
  </article>
{/each}

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding-bottom: var(--abstand-4);
    border-bottom: var(--rahmen) solid var(--k-linie, var(--rand));
  }
  h3,
  p {
    margin: 0;
  }
  img {
    max-width: min(100%, 44rem);
    border-radius: var(--ecke-1);
  }
</style>
