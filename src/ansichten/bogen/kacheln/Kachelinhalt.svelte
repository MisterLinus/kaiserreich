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
  import Werkzeugkachel from "./Werkzeugkachel.svelte";
  import { kampagnen } from "../../../lib/kampagnen.svelte";
  import { werkzeugeVon } from "../../../lib/werkzeugkacheln";
  let { blatt, id }: { blatt: Bogenblatt; id: string } = $props();
  const werkzeug = $derived(blatt.bogen ? werkzeugeVon(blatt.bogen, kampagnen.stand).find((w) => w.id === id) : undefined);
  const seite = $derived(blatt.bogen ? seiteVon(blatt.bogen, id) : undefined);
</script>

{#if id === "begleiter"}<Begleiterkachel {blatt} />
{:else if id === "verbrauch" || id === "waffen" || id === "ausruestung"}<Dingekachel {blatt} was={id} />
{:else if werkzeug}<Werkzeugkachel {blatt} kachel={werkzeug} />
{:else if seite}
  {#if seite.art === "zaehler"}<Zaehlerkachel {blatt} {seite} />
  {:else if seite.art === "liste"}<Listenkachel {blatt} {seite} />
  {:else if seite.art === "effekte" || seite.art === "form" || seite.art === "pfad"}<Stufenkachel {blatt} {seite} />
  {:else}<Seitenkachel {blatt} {seite} />{/if}
{/if}
