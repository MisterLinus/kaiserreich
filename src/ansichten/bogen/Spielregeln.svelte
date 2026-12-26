<script lang="ts">
  // Die Spielregeln in einem Fenster, ohne den Bogen zu verlassen (0.6.3).
  import Fenster from "./Fenster.svelte";
  import Regeltexte from "./Regeltexte.svelte";
  let { onschliessen }: { onschliessen: () => void } = $props();
</script>

<Fenster breit titel="Spielregeln" {onschliessen}><Regeltexte /></Fenster>
