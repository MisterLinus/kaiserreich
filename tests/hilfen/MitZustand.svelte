<script lang="ts">
  // Nur für Tests: zeigt Seitenleiste und Einstellungen mit einem
  // vorgegebenen Zustand, etwa dem eines Spielers.
  import { setzeZustand, type Zustand } from "../../src/lib/zustand.svelte";
  import Seitenleiste from "../../src/rahmen/Seitenleiste.svelte";
  import Einstellungen from "../../src/seiten/Einstellungen.svelte";

  let { zustand }: { zustand: Zustand } = $props();
  // svelte-ignore state_referenced_locally
  setzeZustand(zustand);
</script>

<Seitenleiste />
<main><Einstellungen /></main>
