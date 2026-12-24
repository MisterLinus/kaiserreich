<script lang="ts">
  // „Neu für dich“ (Schritt 10): Was das letzte Spielerpaket neu oder
  // geändert brachte, wie Patch-Notes. Neu ist auch, was zum ersten Mal
  // freigegeben wurde. Geänderte Geheimnisse zählen nicht, damit nichts
  // verraten wird. Seit 12d kommt die Liste vom Server und sammelt sich an;
  // dazu stehen hier die Neuerungen der App-Version (keine für Artikel).
  import Patchnotes from "../design/Patchnotes.svelte";
  import { hoere, ladeNeuFuerDich, ladeVersionsnotizen, type NeuFuerDich, type Versionsnotizen } from "../lib/kern";
  import { artikelseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  /** In der Lese-Ecke: nur die Artikel dieses Arbeitsbereichs, ohne eigenen Rahmen (0.5.7). */
  let { bereich }: { bereich?: string } = $props();
  const z = holeZustand();
  let stand = $state<NeuFuerDich | null>(null);
  let notizen = $state<Versionsnotizen | null>(null);
  let alle = $state(false);
  const ZEIGEN = 8;

  async function lade() {
    stand = await ladeNeuFuerDich().catch(() => null);
  }

  $effect(() => {
    lade();
    ladeVersionsnotizen()
      .then((n) => (notizen = n))
      .catch(() => {});
    const ab: (() => void)[] = [];
    let vorbei = false;
    const merke = (p: Promise<() => void> | undefined) => p?.then((loese) => (vorbei ? loese() : ab.push(loese))).catch(() => {});
    merke(hoere<null>("arbeitsbereiche", () => lade()));
    merke(hoere<unknown>("livehinweise", () => lade()));
    return () => {
      vorbei = true;
      ab.forEach((f) => f());
    };
  });

  const eintraege = $derived((stand?.eintraege ?? []).filter((e) => !bereich || e.bereich === bereich));
  const gezeigt = $derived(alle ? eintraege : eintraege.slice(0, ZEIGEN));
  const datum = $derived(stand?.erstellt ? new Date(stand.erstellt * 1000).toLocaleDateString("de-DE") : null);
</script>

{#if eintraege.length > 0 || notizen}
  <section class="neu" class:lose={!!bereich} aria-label="Neu für dich" data-testid="neu-fuer-dich">
    {#if !bereich}<h2>Neu für dich</h2>{/if}
    {#if datum && eintraege.length > 0}<p class="leise klein">zuletzt am {datum}</p>{/if}
    {#if eintraege.length > 0}
    <ul>
      {#each gezeigt as e (e.bereich + e.kennung)}
        {@const seite = artikelseite(e.bereich, e.kennung)}
        <li>
          <button type="button" data-seite={seite} onclick={() => z.oeffneSeite(seite)}>{e.titel}</button>
          <span class="leise klein">{e.art === "neu" ? "neu" : "geändert"}</span>
        </li>
      {/each}
    </ul>
    {#if eintraege.length > ZEIGEN}
      <button type="button" class="mehr klein" onclick={() => (alle = !alle)}>
        {alle ? "Weniger zeigen" : `Alle ${eintraege.length} zeigen`}
      </button>
    {/if}
    {/if}
    {#if notizen}
      <details class="version" data-testid="versionsnotizen">
        <summary>Neu in Version {notizen.version}</summary>
        <Patchnotes text={notizen.notizen} />
      </details>
    {/if}
  </section>
{:else if bereich && stand}
  <p class="leise klein">Gerade ist nichts neu.</p>
{/if}

<style>
  .neu {
    width: min(22rem, 100%);
    max-height: 100%;
    overflow-y: auto;
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: color-mix(in oklab, var(--flaeche-1) 86%, transparent);
  }
  .lose {
    width: auto;
    max-height: none;
    padding: 0;
    border: 0;
    background: none;
  }
  h2 {
    font-size: var(--text-titel);
  }
  ul {
    list-style: none;
    margin: var(--abstand-3) 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  li {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  li button,
  .mehr {
    border: none;
    background: none;
    padding: 0;
    color: var(--akzent);
    text-align: left;
    cursor: pointer;
  }
  .mehr {
    margin-top: var(--abstand-3);
  }
  .version {
    margin-top: var(--abstand-4);
  }
  .version > summary {
    cursor: pointer;
    font-weight: 600;
  }
</style>
