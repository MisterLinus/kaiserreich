<script lang="ts">
  // Ein Wurf mit mehreren Würfeln (0.6.21): selbst würfeln und eintragen, oder die App lassen.
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { wuerfle } from "../../lib/bogen";
  let { anzahl, seiten, wert, onwurf }: { anzahl: number; seiten: number; wert: number | null; /** Nur was mit diesen Würfeln geht, sonst `null`. */ onwurf: (n: number | null) => void } = $props();
  const id = $props.id();
  let feld = $state<string | null>(null);
  const zahl = (t: string) => (/^\d{1,4}$/.test(t.trim()) && Number(t) >= anzahl && Number(t) <= anzahl * seiten ? Number(t) : null);
  const text = $derived(feld ?? (wert === null ? "" : String(wert)));
  const falsch = $derived(!!text.trim() && zahl(text) === null);
</script>

<span class="wurf">
  <Textfeld beschriftung={`Wurf (${anzahl}W${seiten})`} type="text" inputmode="numeric" aria-invalid={falsch} aria-describedby={falsch ? id : undefined} bind:wert={() => text, (x) => (feld = String(x ?? ""))} onchange={() => (onwurf(zahl(text)), !falsch && (feld = null))} />
  <Knopf onclick={() => ((feld = null), onwurf(Array.from({ length: anzahl }, () => wuerfle(seiten)).reduce((a, b) => a + b, 0)))}>Würfeln</Knopf>
  {#if falsch}<span {id} role="alert">Möglich ist {anzahl} bis {anzahl * seiten}.</span>{/if}
</span>

<style>
  .wurf {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  [role="alert"] {
    color: var(--gefahr);
  }
</style>
