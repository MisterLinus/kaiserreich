<script lang="ts">
  // Ein Regeltext mit Überschriften, Tabellen und farbigen Begriffen (0.6.5).
  import { farben, regeltext, type Stueck } from "../../lib/regeltext";
  let { text, bunt = "" }: { text: string; bunt?: string } = $props();
  const bloecke = $derived(regeltext(text, farben(bunt)));
</script>

{#snippet satz(teile: Stueck[])}{#each teile as t, i (i)}{#if t.fett}<strong>{t.text}</strong>{:else}{t.text}{/if}{/each}{/snippet}

<div class="regeltext">
  {#each bloecke as b, i (i)}
    {#if b.art === "titel"}<h5>{@render satz(b.text)}</h5>
    {:else if b.art === "satz"}<p>{@render satz(b.text)}</p>
    {:else if b.art === "punkte"}<ul>{#each b.zeilen as z, j (j)}<li>{@render satz(z)}</li>{/each}</ul>
    {:else if b.art === "tabelle"}
      <div class="rolle"><table>
        <thead><tr>{#each b.kopf as z, j (j)}<th scope="col">{@render satz(z)}</th>{/each}</tr></thead>
        <tbody>{#each b.zeilen as r, j (j)}<tr>{#each r as z, k (k)}<td>{@render satz(z)}</td>{/each}</tr>{/each}</tbody>
      </table></div>
    {:else}
      <dl>{#each b.zeilen as z, j (j)}
        <div><dt data-ton={z.farbe || undefined}>{z.name}</dt><dd>{#each z.teile as t, k (k)}<span>{@render satz(t)}</span>{/each}</dd></div>
      {/each}</dl>
    {/if}
  {/each}
</div>

<style>
  .regeltext {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    max-width: 62rem;
  }
  h5,
  p,
  ul,
  dl,
  dd {
    margin: 0;
  }
  h5 {
    margin-top: var(--abstand-2);
    font-size: var(--text-normal);
  }
  ul {
    padding-left: 1.2em;
  }
  dl {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  dl > div {
    display: grid;
    grid-template-columns: minmax(8.5rem, 11rem) minmax(0, 1fr);
    gap: var(--abstand-1) var(--abstand-3);
    align-items: baseline;
  }
  dt {
    padding: 1px var(--abstand-2);
    border-radius: var(--ecke-1);
    font-weight: 600;
  }
  dd {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--abstand-4);
  }
  .rolle {
    overflow-x: auto;
  }
  table {
    border-collapse: collapse;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-3) var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
  }
</style>
