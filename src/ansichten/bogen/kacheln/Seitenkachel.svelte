<script lang="ts">
  // Eine Notiz, eine Sitzung oder ein Wikiartikel, unmittelbar am Bogen (0.6.7).
  // Es bleibt derselbe Eintrag wie im Ordner.
  import Knopf from "../../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenseite } from "../../../lib/kern";
  import { aendereSeite, felderVon, SPIELLEITUNG } from "../../../lib/mappen";
  import { seitenblick } from "../../../lib/seitenblick.svelte";
  import { holeZustand } from "../../../lib/zustand.svelte";
  import Langtext from "../Langtext.svelte";
  let { blatt, seite }: { blatt: Bogenblatt; seite: Bogenseite } = $props();
  const z = holeZustand();
  const fest = $derived(!z.darfRegeln && (seite.von === SPIELLEITUNG || seite.art === "schriftstueck"));
</script>

{#each felderVon(seite).filter(([, w]) => w && seite.art !== "artikel") as [n, w] (n)}<p><strong>{n}:</strong> {w}</p>{/each}
{#if seite.art !== "artikel"}<Langtext {fest} text={seite.text ?? ""} beschriftung={`Text: ${seite.titel ?? ""}`} onfertig={(t) => blatt.aendere((b) => aendereSeite(b, seite.id, { text: t }), `„${seite.titel}“ geändert`)} />{/if}
{#if seite.ziel}<div><Knopf onclick={() => seitenblick.zeige(seite.ziel!)}>Im Wiki lesen</Knopf></div>{/if}

<style>
  p {
    margin: 0;
  }
</style>
