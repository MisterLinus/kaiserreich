<script lang="ts">
  // Aussuchen im Assistenten (0.6.2): links die Möglichkeiten, daneben, was
  // die gewählten bedeuten. Ein Klick wählt, ein zweiter nimmt es zurück.
  import Regelkurz from "./Regelkurz.svelte";
  import Wahlknoepfe, { type Listenteile } from "./Wahlknoepfe.svelte";

  let { titel, eintraege, gewaehlt, onwahl, kurz, rand, randname, onblick, leer, auch, filter, voll, nichts, gesperrt, satz = "", falsch = false }: Listenteile & { /** Was rechts steht, solange nichts gewählt ist. */ leer: string; /** Neben der Überschrift, etwa wie viele erlaubt sind (0.6.4). */ satz?: string; falsch?: boolean } = $props();

  let angesehen = $state<string | null>(null);
  const gezeigt = $derived.by(() => {
    const da = (auch ?? eintraege).filter((e) => gewaehlt.includes(e.id));
    const blick = angesehen && !gewaehlt.includes(angesehen) ? eintraege.find((e) => e.id === angesehen) : undefined;
    return blick ? [blick, ...da] : da;
  });
</script>

<section aria-label={titel}>
  <h3>{titel}{#if satz}<span class="satz" class:falsch aria-live="polite">{satz}</span>{/if}</h3>
  <div class="spalten">
    <Wahlknoepfe {titel} {eintraege} {gewaehlt} {onwahl} {kurz} {rand} {randname} {onblick} {auch} {filter} {voll} {nichts} {gesperrt} bind:angesehen />
    <div class="dazu" role="group" aria-label={`Zu deiner Wahl: ${titel}`}>
      {#each gezeigt as e (e.id)}
        <article class:nur={!gewaehlt.includes(e.id)}>
          <h4>{e.name} <span class="leise">{gewaehlt.includes(e.id) ? "gewählt" : "Vorschau"}</span></h4>
          <Regelkurz eintrag={e} />
        </article>
      {:else}
        <p class="leise">{leer}</p>
      {/each}
    </div>
  </div>
</section>

<style>
  h3,
  h4,
  p {
    margin: 0;
  }
  h3 {
    margin-bottom: var(--abstand-2);
    font-size: var(--text-gross);
  }
  .satz {
    margin-left: var(--abstand-3);
    color: var(--text-leise);
    font-size: var(--text-normal);
    font-weight: 400;
  }
  .falsch {
    color: var(--gefahr);
    font-weight: 600;
  }
  .spalten {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: var(--abstand-4);
    align-items: start;
  }
  .dazu {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    max-height: 30em;
    overflow-y: auto;
  }
  article {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .nur {
    border-style: dashed;
  }
  article h4 {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
    margin-bottom: var(--abstand-2);
    font-size: var(--text-gross);
  }
  article h4 span {
    font-size: var(--text-klein);
    font-weight: 400;
  }
  /* Untereinander steht die Vorschau vor der Liste, sonst sähe man sie nicht. */
  @container blatt (max-width: 42rem) {
    .spalten {
      grid-template-columns: minmax(0, 1fr);
    }
    .nur {
      display: none;
    }
    .dazu {
      max-height: none;
    }
  }
</style>
