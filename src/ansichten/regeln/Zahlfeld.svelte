<script lang="ts">
  // Eine Zahl oder ein Bruch, mit Komma geschrieben. Was keine Zahl ist,
  // bleibt stehen und wird angezeigt, statt still verworfen zu werden.
  import { getContext, onDestroy, untrack } from "svelte";
  import type { Bruch } from "../../lib/kern";
  import { liesZahl, zahl } from "../../lib/regelwerk";

  let { name, wert = $bindable(), leer = false }: { name: string; wert: Bruch | null | undefined; leer?: boolean } = $props();
  const id = $props.id();
  /** Das Formular sperrt „In den Entwurf“, solange hier etwas nicht stimmt. */
  const falsche = getContext<Set<string> | undefined>("falscheZahlen");
  const zeige = (w: Bruch | null | undefined) => (w === undefined || w === null ? (leer ? "" : "0") : zahl(w));
  let text = $state(untrack(() => zeige(wert)));
  let gelesen = untrack(() => zeige(wert));
  const falsch = $derived(!(leer && !text.trim()) && liesZahl(text) === null);
  $effect(() => {
    // Von außen geändert, nicht von hier.
    const neu = zeige(wert);
    if (neu !== gelesen) text = gelesen = neu;
  });
  function tippe() {
    const w = leer && !text.trim() ? null : liesZahl(text);
    if (falsch) return void falsche?.add(id);
    falsche?.delete(id);
    gelesen = zeige(w);
    wert = w;
  }
  onDestroy(() => falsche?.delete(id));
</script>

<input type="text" inputmode="decimal" aria-label={name} aria-invalid={falsch} title={falsch ? "Das ist keine Zahl." : undefined} bind:value={text} oninput={tippe} />

<style>
  input {
    width: 5.5rem;
    font-variant-numeric: tabular-nums;
  }
  input[aria-invalid="true"] {
    border-color: var(--gefahr);
    outline: 2px solid var(--gefahr);
  }
</style>
