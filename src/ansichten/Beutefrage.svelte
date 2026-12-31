<script lang="ts">
  // Bevor verteilte Beute zurückgeht (0.6.23): was davon schon benutzt ist.
  import Knopf from "../design/Knopf.svelte";
  import { beutefenster } from "../lib/beute.svelte";
  import Fenster from "./bogen/Fenster.svelte";
</script>

{#if beutefenster.frage}
  {@const f = beutefenster.frage}
  <Fenster titel="Beute trotzdem zurücknehmen?" onschliessen={() => f.antwort(false)}>
    <p>Seit dem Verteilen hat sich etwas getan:</p>
    <ul>{#each f.saetze as s, i (i)}<li>{s}</li>{/each}</ul>
    <p>Zurück geht nur, was noch da ist. Niemand rutscht dabei ins Minus.</p>
    {#snippet fuss()}
      <Knopf art="haupt" onclick={() => f.antwort(true)}>Zurücknehmen</Knopf>
      <Knopf art="still" onclick={() => f.antwort(false)}>Alles so lassen</Knopf>
    {/snippet}
  </Fenster>
{/if}

<style>
  p,
  ul {
    margin: 0;
  }
</style>
