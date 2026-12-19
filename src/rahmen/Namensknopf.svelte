<script lang="ts">
  // Der Knopf mit dem Namen der Spielleitung in der Fensterleiste (Schritt 9).
  // Er schaltet die Spielleitung aus, zeigt das Wiki als ein Spieler oder
  // eine Gruppe und führt zurück. Zurück geht es ohne Passwort.
  import Zeichen from "../design/Zeichen.svelte";
  import { freigabeliste, ladeFreigabeliste } from "../lib/freigaben.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  let offen = $state(false);
  let feld = $state<HTMLElement>();

  const sl = $derived(z.schutz?.spielleitung ?? null);
  const ansicht = $derived(z.schutz?.ansicht ?? null);
  const name = $derived(ansicht ? `Spieleransicht: ${ansicht.name}` : (sl?.anzeigename ?? "Spielleitung"));
  const andere = $derived(freigabeliste.spieler.filter((s) => s.kennung !== sl?.kennung));

  function oeffne() {
    offen = !offen;
    if (offen) void ladeFreigabeliste();
  }

  function waehle(tun: () => Promise<void>) {
    offen = false;
    void tun();
  }

  $effect(() => {
    if (!offen) return;
    const zu = (e: MouseEvent) => {
      if (feld && !feld.contains(e.target as Node)) offen = false;
    };
    const taste = (e: KeyboardEvent) => {
      if (e.key === "Escape") offen = false;
    };
    window.addEventListener("mousedown", zu, true);
    window.addEventListener("keydown", taste, true);
    return () => {
      window.removeEventListener("mousedown", zu, true);
      window.removeEventListener("keydown", taste, true);
    };
  });
</script>

{#if sl || ansicht}
  <div class="namensknopf" bind:this={feld}>
    <button type="button" class="knopf breit" class:ansicht={!!ansicht} aria-haspopup="menu" aria-expanded={offen} title="Spielleitung und Spieleransicht" onclick={oeffne}>
      <Zeichen name={ansicht ? "auge" : "person"} /> <span>{name}</span>
    </button>
    {#if offen}
      <div class="menue" role="menu">
        {#if ansicht}
          <button type="button" role="menuitem" onclick={() => waehle(() => z.zeigeAls(null))}>Zurück zur Spielleitung</button>
        {:else}
          <button type="button" role="menuitem" onclick={() => waehle(() => z.zeigeAls({ art: "ich" }))}>
            Spielleitung ausschalten
            <small>Du siehst, was dein eigenes Konto sieht.</small>
          </button>
          {#if andere.length > 0 || freigabeliste.gruppen.length > 0}
            <p class="kopf">Ansehen als …</p>
            {#each andere as s (s.kennung)}
              <button type="button" role="menuitem" onclick={() => waehle(() => z.zeigeAls({ art: "konto", kennung: s.kennung }))}>{s.name}</button>
            {/each}
            {#each freigabeliste.gruppen as g (g.kennung)}
              <button type="button" role="menuitem" onclick={() => waehle(() => z.zeigeAls({ art: "gruppe", kennung: g.kennung }))}>Gruppe {g.name}</button>
            {/each}
          {:else if freigabeliste.geladen}
            <p class="leise">Spieler und Gruppen legst du unter Einstellungen › Spielerkonten an.</p>
          {/if}
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .namensknopf {
    position: relative;
    display: flex;
  }
  .knopf {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    padding: 0 var(--abstand-2);
    border: none;
    background: transparent;
    color: var(--text-leise);
    font: inherit;
    font-size: 0.85rem;
    cursor: pointer;
    max-width: 16rem;
  }
  .knopf span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .knopf:hover {
    color: var(--text);
  }
  .knopf.ansicht {
    color: var(--akzent);
  }
  .menue {
    position: absolute;
    top: 100%;
    right: 0;
    z-index: 40;
    min-width: 15rem;
    max-height: 22rem;
    overflow: auto;
    display: flex;
    flex-direction: column;
    padding: var(--abstand-1);
    background: var(--flaeche-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    box-shadow: var(--schatten-2);
  }
  .menue button {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.1rem;
    padding: var(--abstand-1) var(--abstand-2);
    border: none;
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .menue button:hover,
  .menue button:focus-visible {
    background: var(--flaeche-2);
  }
  .menue small,
  .kopf,
  .leise {
    color: var(--text-leise);
    font-size: 0.8rem;
  }
  .kopf,
  .leise {
    margin: var(--abstand-1) var(--abstand-2) 0;
  }
</style>
