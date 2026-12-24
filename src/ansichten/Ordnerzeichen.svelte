<script lang="ts">
  // Das Zeichen eines eigenen Ordners in seiner Farbe (0.5.7).
  import Zeichen from "../design/Zeichen.svelte";
  import { ordnerfarbe, ordnersymbol } from "../lib/bausteine";
  let { ordner }: { ordner: { symbol?: string; farbe?: string } } = $props();
</script>

<span class="ordnerzeichen" style:color={ordnerfarbe(ordner.farbe)}><Zeichen name={ordnersymbol(ordner.symbol)} /></span>

<style>
  .ordnerzeichen {
    display: inline-flex;
    flex: none;
  }
</style>
