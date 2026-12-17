<script lang="ts">
  // Nur für Tests: zeigt eine Seite mit einem vorgegebenen Zustand, etwa
  // dem eines Spielers.
  import { setzeZustand, type Zustand } from "../../src/lib/zustand.svelte";
  import Seite from "../../src/seiten/Seite.svelte";

  let { zustand, seite }: { zustand: Zustand; seite: string } = $props();
  // svelte-ignore state_referenced_locally
  setzeZustand(zustand);
</script>

<Seite {seite} />
