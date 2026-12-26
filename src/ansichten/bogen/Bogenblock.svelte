<script lang="ts">
  // Ein Block der Übersicht (0.6.2). Jeder steht für sich; wo er steht, sagt
  // nur die Liste auf der Bogenseite.
  import type { Snippet } from "svelte";
  let { titel, rollt = false, rechts, children }: { titel: string; /** Ein langer Inhalt rollt im Block, wenn der Bogen das Fenster füllt. */ rollt?: boolean; rechts?: Snippet; children: Snippet } = $props();
  const id = $props.id();
</script>

<section aria-labelledby={id}>
  <header>
    <h2 {id}>{titel}</h2>
    {@render rechts?.()}
  </header>
  <div class="innen" class:rollt>{@render children()}</div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
    min-height: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .innen {
    flex: 1;
    min-height: 0;
  }
  .rollt {
    /* Hält auch die Wörter nur für den Vorleser in diesem Rollbereich. */
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    overflow-y: auto;
  }
  .rollt > :global(*) {
    flex: none;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-1) var(--abstand-3);
  }
  h2 {
    margin: 0;
    font-family: var(--bogen-schrift-titel);
    font-size: 1.25em;
    font-weight: 400;
    line-height: 1.1;
    white-space: nowrap;
  }
  /* Die Zierleiste füllt, was neben der Überschrift frei ist. */
  header::after {
    content: "";
    flex: 1 1 4rem;
    height: 0.9em;
    background:
      var(--bogen-leiste) center / min(100%, 20rem) auto no-repeat,
      linear-gradient(var(--bogen-linie), var(--bogen-linie)) center / 100% 1px no-repeat;
  }
</style>
