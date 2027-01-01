<script lang="ts">
  // Der Friedhof einer abgeschlossenen Kampagne (0.6.26): alle, die fielen,
  // während sie hier spielten, gleich auf wessen Friedhof sie sonst liegen.
  import type { Friedhofsicht } from "../../lib/kern";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import Park from "../welt/Park.svelte";

  let { id, name, friedhof: f }: { id: string; name: string; friedhof: Friedhofsicht } = $props();
  $effect(() => welt.oeffne());
  $effect(() => kampagnen.hole(id, f.bild));
  const alle = $derived((welt.stand?.spieler ?? []).flatMap((s) => s.graeber.map((g) => ({ g, konto: s.konto }))));
  const hier = $derived(f.graeber.flatMap((x) => alle.find((a) => a.g.id === x) ?? []));
  const steine = $derived(hier.map((x, i) => ({ ...x.g, nr: i + 1 })));
</script>

{#if welt.stand}<Park name={`Friedhof von ${name}`} graeber={steine} konto={(g) => hier.find((x) => x.g.id === g.id)?.konto ?? ""} bild={kampagnen.datei(id, f.bild)} />
{:else}<p>Der Friedhof wird geladen …</p>{/if}
