<script lang="ts">
  // „Angefangen“: Artikel, an denen noch etwas offen ist (0.6.10).
  import { untrack } from "svelte";
  import { angefangen } from "../lib/angefangen.svelte";
  import { bearbeitungsseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  $effect(() => {
    const b = bereich;
    untrack(() => void angefangen.lade(b));
  });
  const liste = $derived(angefangen.von(bereich));
  const wann = (am: number) => new Date(am * 1000).toLocaleString("de-DE", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" });
</script>

{#if liste.length}
  <section aria-labelledby="angefangen-titel">
    <h3 id="angefangen-titel">Angefangen</h3>
    <p class="leise">Diese Änderungen stehen noch nicht im Wiki. Öffne den Artikel und klicke auf „Fertig“.</p>
    <ul>
      {#each liste as a (a.kennung)}
        {@const ziel = bearbeitungsseite(bereich, a.kennung)}
        <li>
          <a href="#{ziel}" data-seite={ziel} onclick={(e) => (e.preventDefault(), e.ctrlKey ? z.flaeche.oeffne(ziel) : z.flaeche.zeige(ziel))}>{a.titel}</a>
          <span class="leise">zuletzt am {wann(a.am)}</span>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.35rem; }
  li { display: flex; flex-wrap: wrap; gap: 0.25rem 0.75rem; align-items: baseline; }
  p { margin: 0 0 0.5rem; }
  .leise { color: var(--text-leise); font-size: 0.9em; }
</style>
