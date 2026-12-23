<script lang="ts">
  // Freigabe für bestimmte Spieler und Gruppen (Schritt 9). Steht neben
  // jedem Schloss „Nur Spielleitung“: Ist es zu, öffnet „Freigeben …“ eine
  // Liste der Spieler und Gruppen, die es trotzdem sehen. Ohne Schloss gilt
  // alles für alle, und eine Freigabe hat keine Bedeutung.
  import { anzahl, freigabeliste, ladeFreigabeliste, namenVon } from "../lib/freigaben.svelte";
  import type { Freigabe } from "../lib/kern";
  import Zeichen from "./Zeichen.svelte";

  let {
    freigabe = $bindable(),
    geheim,
    beschriftung = "Freigeben für",
    onaendern,
  }: {
    freigabe?: Freigabe | null;
    /** Nur wenn das Schloss zu ist, gibt es etwas freizugeben. */
    geheim: boolean;
    beschriftung?: string;
    onaendern?: (f: Freigabe | null) => void;
  } = $props();

  let offen = $state(false);
  let griff = $state<HTMLElement | null>(null);
  /** Esc klappt erst die Liste zu, nicht gleich das Fenster darum. */
  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape" || !offen) return;
    e.preventDefault();
    e.stopPropagation();
    offen = false;
    griff?.focus();
  }
  const zahl = $derived(anzahl(freigabe));
  const namen = $derived(namenVon(freigabe));

  $effect(() => {
    if (geheim) void ladeFreigabeliste();
  });

  function schalte(art: "spieler" | "gruppen", kennung: string, an: boolean) {
    const f: Freigabe = { spieler: [...(freigabe?.spieler ?? [])], gruppen: [...(freigabe?.gruppen ?? [])] };
    f[art] = an ? [...f[art].filter((k) => k !== kennung), kennung] : f[art].filter((k) => k !== kennung);
    freigabe = f;
    onaendern?.(f);
  }

  const leer = $derived(freigabeliste.geladen && freigabeliste.spieler.length === 0 && freigabeliste.gruppen.length === 0);
</script>

{#if geheim && (!leer || zahl > 0)}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <span class="freigabe" data-esc-selbst={offen || undefined} onkeydown={taste}>
    <button
      bind:this={griff}
      type="button"
      class="knopf"
      class:an={zahl > 0}
      aria-expanded={offen}
      title={zahl > 0 ? `Sehen trotzdem: ${namen.join(", ")}` : "Bestimmten Spielern oder Gruppen trotzdem zeigen"}
      onclick={() => (offen = !offen)}
    >
      <Zeichen name="person" />
      {zahl > 0 ? `für ${zahl}` : "Freigeben …"}
    </button>
    {#if offen}
      <div class="liste" role="group" aria-label={beschriftung}>
        <p class="kopf">{beschriftung}</p>
        {#each freigabeliste.spieler as s (s.kennung)}
          <label><input type="checkbox" checked={freigabe?.spieler.includes(s.kennung) ?? false} onchange={(e) => schalte("spieler", s.kennung, e.currentTarget.checked)} /> {s.name}</label>
        {/each}
        {#if freigabeliste.gruppen.length > 0}
          <p class="kopf">Gruppen</p>
          {#each freigabeliste.gruppen as g (g.kennung)}
            <label><input type="checkbox" checked={freigabe?.gruppen.includes(g.kennung) ?? false} onchange={(e) => schalte("gruppen", g.kennung, e.currentTarget.checked)} /> {g.name}</label>
          {/each}
        {/if}
        <button type="button" class="zu" onclick={() => (offen = false)}>Fertig</button>
      </div>
    {/if}
  </span>
{/if}

<style>
  .freigabe {
    position: relative;
    display: inline-flex;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    border: 1px solid var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text-leise);
    font: inherit;
    font-size: 0.85em;
    padding: 0.1rem 0.4rem;
    cursor: pointer;
  }
  .knopf.an {
    color: var(--akzent);
    border-color: var(--akzent);
  }
  .liste {
    position: absolute;
    z-index: 30;
    top: calc(100% + 0.25rem);
    left: 0;
    min-width: 14rem;
    max-height: 18rem;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    padding: 0.5rem 0.6rem;
    background: var(--flaeche-1);
    border: 1px solid var(--rand);
    border-radius: var(--ecke-1);
    box-shadow: var(--schatten-2);
  }
  .kopf {
    margin: 0.2rem 0 0;
    font-size: 0.8em;
    color: var(--text-leise);
  }
  label {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    cursor: pointer;
  }
  .zu {
    align-self: flex-end;
    margin-top: 0.3rem;
    font: inherit;
    font-size: 0.85em;
    background: transparent;
    border: none;
    color: var(--akzent);
    cursor: pointer;
  }
</style>
