<script lang="ts">
  // Eine Resistenz oder Ähnliches, das die Regeln zum Aussuchen geben (0.6.23).
  import Auswahl from "../../design/Auswahl.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import type { Schutzwahl } from "../../lib/kern";
  import { waehleSchutz } from "../../lib/schutz";

  let { blatt, wahl }: { blatt: Bogenblatt; wahl: Schutzwahl } = $props();
  const setze = (name: string) => name !== wahl.gewaehlt && void blatt.aendere((b) => waehleSchutz(b, wahl, name), name ? `${wahl.name}: ${name}` : `${wahl.name} zurückgenommen`);
</script>

<Auswahl nebenbei beschriftung={`${wahl.name} (${wahl.quelle})`} bind:wert={() => wahl.gewaehlt, setze} moeglichkeiten={[{ wert: "", anzeige: wahl.gewaehlt ? "Keine" : "Aussuchen …" }, ...wahl.auswahl.map((n) => ({ wert: n, anzeige: n }))]} />
