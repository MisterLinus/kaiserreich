<script lang="ts">
  // Nur für Tests: die Anmeldung vor dem Tor, wie in der App.
  import Anmeldung from "../../src/rahmen/Anmeldung.svelte";
  import Torszene from "../../src/rahmen/Torszene.svelte";
  import { setzeZustand, type Zustand } from "../../src/lib/zustand.svelte";

  let { zustand }: { zustand: Zustand } = $props();
  // svelte-ignore state_referenced_locally
  setzeZustand(zustand);
</script>

<Torszene><Anmeldung /></Torszene>
