<script lang="ts">
  // Die Bogenstile als Kacheln (0.6.27): in den Einstellungen und am Bogen dieselben.
  import { onMount } from "svelte";
  import Aussehensbild from "../../design/Aussehensbild.svelte";
  import Kachelwahl from "../../design/Kachelwahl.svelte";
  import { aussehenfrei } from "../../lib/aussehenfrei.svelte";
  import { stilVon } from "../../lib/bogenstil";
  let { beschriftung = "Stil", stil, disabled = false, onwahl }: { beschriftung?: string; stil: string | undefined; disabled?: boolean; onwahl: (stil: string) => void } = $props();
  onMount(() => void aussehenfrei.lade());
  const gilt = $derived(stilVon(stil));
  const fremd = $derived(!aussehenfrei.stile.some(([k]) => k === gilt));
</script>

<Kachelwahl {beschriftung} wert={gilt} {disabled} moeglichkeiten={aussehenfrei.stile.map(([wert, anzeige, erklaerung]) => ({ wert, anzeige, erklaerung }))} {onwahl}>
  {#snippet bild(name)}<Aussehensbild art="bogenstil" {name} />{/snippet}
</Kachelwahl>
{#if fremd}<p>Dieser Bogen trägt einen Stil, der dir nicht zur Wahl steht. Wählst du einen anderen, kannst du nicht von selbst dorthin zurück.</p>{/if}

<style>
  p {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
