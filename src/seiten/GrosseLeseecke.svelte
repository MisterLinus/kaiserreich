<script lang="ts">
  // Die große Lese-Ecke im Hauptmenü: die Lese-Ecken aller Arbeitsbereiche
  // auf einer Seite, je Arbeitsbereich ein Abschnitt.
  import Leseeckeinhalt from "../ansichten/Leseeckeinhalt.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import { fehlertext, ladeGrosseLeseEcke, type Bereichsecke } from "../lib/kern";
  import { leseecken } from "../lib/leseecke.svelte";

  let bereiche = $state<Bereichsecke[] | null>(null);
  let fehler = $state<string | null>(null);

  $effect(() => {
    let aktuell = true;
    ladeGrosseLeseEcke().then(
      (alle) => {
        if (!aktuell) return;
        for (const b of alle) leseecken[b.id] = b.ecke;
        bereiche = alle;
      },
      (f) => aktuell && (fehler = fehlertext(f)),
    );
    return () => (aktuell = false);
  });
</script>

<div class="gross">
  <header>
    <h1>Große Lese-Ecke</h1>
    <p class="leise klein">Die Lese-Ecken aller Arbeitsbereiche auf einen Blick.</p>
  </header>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if bereiche && bereiche.length === 0}<p class="leise">Es gibt noch keinen Arbeitsbereich.</p>{/if}
  {#each bereiche ?? [] as b (b.id)}
    <section aria-labelledby={`ecke-${b.id}`}>
      <h2 id={`ecke-${b.id}`}>{b.name}</h2>
      <Leseeckeinhalt bereich={b.id} />
    </section>
  {/each}
</div>

<style>
  .gross {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
  }
  h1,
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding-top: var(--abstand-4);
    border-top: var(--rahmen) solid var(--rand);
  }
  p {
    margin: var(--abstand-1) 0 0;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
