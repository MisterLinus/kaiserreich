<script lang="ts">
  // Wer wann was am Bogen geändert hat (0.6.2). Nur für die Spielleitung.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { verlaufszeile, wurfsaetze } from "../../lib/bogen";
  import { fehlertext, ladeBogenverlauf, type Bogen, type Bogenaenderung } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";

  let { bogen }: { bogen: Bogen } = $props();
  const AUF_EINMAL = 40;
  let offen = $state(false);
  let zahl = $state(AUF_EINMAL);
  let zeilen = $state.raw<Bogenaenderung[]>([]);
  let fehler = $state<string | null>(null);
  $effect(() => {
    void bogen;
    if (!offen) return;
    let gilt = true;
    ladeBogenverlauf(bogen.id).then(
      (z) => gilt && ([zeilen, fehler] = [z, null]),
      (e) => gilt && (fehler = fehlertext(e)),
    );
    return () => (gilt = false);
  });
  const wann = (ms: number) => new Date(ms).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const WER: Record<string, string> = { spielleitung: "Spielleitung" };
</script>

{#each wurfsaetze(bogen, buch.finde) as w (w.satz)}
  <details class="wuerfe"><summary>{w.satz}</summary><ul>{#each w.wuerfe as x, i (i)}<li>{x}</li>{/each}</ul></details>
{/each}
<Knopf aria-expanded={offen} onclick={() => (offen = !offen)}>{offen ? "Verlauf schließen" : "Verlauf zeigen"}</Knopf>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if offen}
  <ol>
    {#each zeilen.slice(0, zahl) as a, i (i)}
      {@const s = verlaufszeile(a, buch.finde)}
      <li>
        <span class="wann">{wann(a.am)} · {WER[a.wer] ?? a.wer}</span>
        <span><strong>{s.was}</strong>{#if s.alt || s.neu}: <span class="alt">{s.alt}</span> → {s.neu}{/if}</span>
      </li>
    {:else}
      <li class="leise">Noch nichts geändert.</li>
    {/each}
  </ol>
  {#if zeilen.length > zahl}<Knopf art="still" onclick={() => (zahl += AUF_EINMAL)}>Ältere zeigen ({zeilen.length - zahl})</Knopf>{/if}
{/if}

<style>
  ol {
    max-height: 28rem;
    margin: var(--abstand-3) 0 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }
  li {
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
    overflow-wrap: anywhere;
  }
  .wann {
    display: block;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .alt {
    color: var(--text-leise);
  }
</style>
