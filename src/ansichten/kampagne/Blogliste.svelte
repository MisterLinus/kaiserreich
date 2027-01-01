<script lang="ts">
  // Alle Blogs einer Kampagne, in denen etwas steht (0.6.9).
  import Knopf from "../../design/Knopf.svelte";
  import type { Blog } from "../../lib/kern";
  import { blogseite } from "../../lib/seiten";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import Siegel from "../welt/Siegel.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  let { kampagne, blogs, eigen = false }: { kampagne: string; blogs: Blog[]; /** Ein Spieler mit Platz: Sein eigener steht immer da. */ eigen?: boolean } = $props();
  $effect(() => welt.oeffne());
  const z = holeZustand();
  const tag = (am: number) => new Date(am).toLocaleDateString("de-DE", { dateStyle: "medium" });
</script>

{#if eigen}<div><Knopf art="haupt" onclick={() => z.flaeche.zeige(blogseite(kampagne, "mein"))}>Mein Blog</Knopf></div>{/if}
<ul>
  {#each blogs.filter((b) => !(eigen && b.mein)) as b (b.id)}
    <li><Knopf onclick={() => z.flaeche.zeige(blogseite(kampagne, b.id))}>{b.name || "Ohne Namen"}</Knopf> <Siegel bogen={b.id} /> <span class="leise">{b.beitraege.length === 1 ? "ein Beitrag" : `${b.beitraege.length} Beiträge`}, zuletzt „{b.beitraege[0]?.titel || "Ohne Titel"}“ am {tag(b.beitraege[0]?.am ?? 0)}</span></li>
  {:else}<li class="leise">{eigen ? "Von den anderen steht noch nichts da." : "Noch hat niemand etwas geschrieben. Ein leerer Blog bleibt für die anderen unsichtbar."}</li>{/each}
</ul>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
</style>
