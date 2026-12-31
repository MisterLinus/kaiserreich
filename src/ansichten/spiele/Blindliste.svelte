<script lang="ts">
  // Eine fertige Liste aus Blindranking, auf Wunsch neben einer fremden.
  import Knopf from "../../design/Knopf.svelte";
  import type { Blindliste } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelverweis from "./Artikelverweis.svelte";
  import Spielbild from "./Spielbild.svelte";
  let { bereich, l, onloeschen }: { bereich: string; l: Blindliste; onloeschen: () => void } = $props();
  const z = holeZustand();
  async function kopiere(text: string, was: string) {
    try {
      await navigator.clipboard.writeText(text);
      z.melde(`${was} ist kopiert.`);
    } catch {
      z.melde("Das Kopieren hat nicht geklappt.", null, "fehler");
    }
  }
  const seiten = $derived([{ name: l.fremd ? "Deine Liste" : "", plaetze: l.plaetze }, ...(l.fremd ? [{ name: `Liste von ${l.fremd.name}`, plaetze: l.fremd.plaetze }] : [])]);
</script>

<div class="listen">
  {#each seiten as s, i (i)}
    <div>
      {#if s.name}<h4>{s.name}</h4>{/if}
      <ol aria-label={s.name || "Deine Liste"}>
        {#each s.plaetze as a, n (a.kennung)}
          <li><span class="nr">{n + 1}</span><span class="klein-bild"><Spielbild {bereich} kennung={a.kennung} /></span><Artikelverweis {bereich} kennung={a.kennung} titel={a.titel} /></li>
        {/each}
      </ol>
    </div>
  {/each}
</div>
<div class="knoepfe">
  <Knopf onclick={() => kopiere(l.text, "Deine Liste")}>Liste kopieren</Knopf>
  {#if l.code}<Knopf title="Wer ihn eingibt, ordnet dieselben Artikel und sieht am Ende beide Listen." onclick={() => kopiere(l.code!, "Der Code")}>Code für andere kopieren</Knopf>{/if}
  <Knopf art="still" onclick={onloeschen}>Löschen</Knopf>
</div>

<style>
  .listen {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--abstand-4);
  }
  h4 {
    margin: 0 0 var(--abstand-2);
  }
  ol {
    display: grid;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 2rem 2.6rem 1fr;
    align-items: center;
    gap: var(--abstand-2);
    overflow-wrap: anywhere;
  }
  .nr {
    font-weight: 700;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin-top: var(--abstand-3);
  }
</style>
