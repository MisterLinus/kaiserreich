<script lang="ts">
  // Nur für Tests: zeigt eine Komponente mit einem vorgegebenen Zustand.
  import type { Component } from "svelte";
  import { setzeZustand, type Zustand } from "../../src/lib/zustand.svelte";

  let { zustand, komponente, eigenschaften = {} }: { zustand: Zustand; komponente: Component<any>; eigenschaften?: Record<string, unknown> } = $props();
  // svelte-ignore state_referenced_locally
  setzeZustand(zustand);
  const Komponente = $derived(komponente);
</script>

<Komponente {...eigenschaften} />
