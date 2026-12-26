<script lang="ts">
  // Was in einer Kachel steht (0.6.7), nach ihrer Kennung.
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import { seiteVon } from "../../../lib/bogenbausteine";
  import Begleiterkachel from "./Begleiterkachel.svelte";
  import Dingekachel from "./Dingekachel.svelte";
  import Listenkachel from "./Listenkachel.svelte";
  import Seitenkachel from "./Seitenkachel.svelte";
  import Stufenkachel from "./Stufenkachel.svelte";
  import Zaehlerkachel from "./Zaehlerkachel.svelte";
  let { blatt, id }: { blatt: Bogenblatt; id: string } = $props();
  const seite = $derived(blatt.bogen ? seiteVon(blatt.bogen, id) : undefined);
</script>

{#if id === "begleiter"}<Begleiterkachel {blatt} />
{:else if id === "verbrauch" || id === "waffen" || id === "ausruestung"}<Dingekachel {blatt} was={id} />
{:else if seite}
  {#if seite.art === "zaehler"}<Zaehlerkachel {blatt} {seite} />
  {:else if seite.art === "liste"}<Listenkachel {blatt} {seite} />
  {:else if seite.art === "effekte" || seite.art === "form" || seite.art === "pfad"}<Stufenkachel {blatt} {seite} />
  {:else}<Seitenkachel {blatt} {seite} />{/if}
{/if}
