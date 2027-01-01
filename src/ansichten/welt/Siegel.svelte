<script lang="ts">
  // Das Siegel neben einem Spielernamen (0.6.26). Wer keines hat, bei dem steht nichts.
  import { siegelVon } from "../../lib/siegel";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  let { konto = "", bogen = "", wert, gross = false }: { konto?: string; /** Statt des Kontos: einer seiner Charaktere. */ bogen?: string; /** Statt beidem: dieses Siegel. */ wert?: string; gross?: boolean } = $props();
  const s = $derived(siegelVon(wert ?? welt.von(konto || (bogen ? (welt.kontoVon(bogen) ?? "") : ""))?.profil.siegel));
</script>

{#if s}<span class="siegel" class:gross role="img" aria-label={`Siegel: ${s.name}`} title={`Siegel: ${s.name}`} style:--wachs={s.farbe} style:--zeichen={`url("${s.bild}")`}></span>{/if}

<style>
  /* Das graue Bild gibt Licht und Schatten, die Farbe liegt darunter. */
  .siegel {
    display: inline-block;
    flex: none;
    width: 2rem;
    height: 2rem;
    vertical-align: middle;
    background: var(--zeichen) center / contain no-repeat, var(--wachs);
    background-blend-mode: hard-light;
    mask: var(--zeichen) center / contain no-repeat;
  }
  .gross {
    width: 4.5rem;
    height: 4.5rem;
  }
</style>
