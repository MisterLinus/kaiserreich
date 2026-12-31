<script lang="ts">
  // Das Schnellmenü oben links (0.6.22): Wiki, Pen & Paper, Einstellungen, das
  // Hauptmenü und die Seitenleiste. Strg+B schaltet die Leiste weiter direkt.
  import { tick } from "svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { EINSTELLUNGEN, istPenPaper } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  let offen = $state(false);
  let feld = $state<HTMLElement>();
  let knopf = $state<HTMLButtonElement>();
  const hier = $derived(z.flaeche.aktiveSeite);
  const imPenPaper = $derived(z.darfPenPaper && istPenPaper(hier));
  const punkte = $derived([
    { name: "Wiki", da: !imPenPaper && hier !== EINSTELLUNGEN, tu: () => (imPenPaper ? z.verlassePenPaper() : z.oeffneWiki()) },
    ...(z.darfPenPaper ? [{ name: "Pen & Paper", da: imPenPaper, tu: () => z.oeffnePenPaper() }] : []),
    { name: "Einstellungen", da: hier === EINSTELLUNGEN, tu: () => z.flaeche.zeige(EINSTELLUNGEN) },
    ...(z.hauptfenster ? [{ name: "Hauptmenü", da: false, tu: () => z.zumMenue() }] : []),
  ]);
  const knoepfe = () => [...(feld?.querySelectorAll<HTMLElement>("[role^=menuitem]") ?? [])];
  async function schalte() {
    offen = !offen;
    if (!offen) return;
    await tick();
    knoepfe()[0]?.focus();
  }
  function waehle(tu: () => unknown) {
    offen = false;
    knopf?.focus();
    void tu();
  }
  $effect(() => {
    if (!offen) return;
    const zu = (e: PointerEvent) => {
      if (!feld?.contains(e.target as Node)) offen = false;
    };
    const taste = (e: KeyboardEvent) => {
      if (e.key === "Tab") return void (offen = false);
      if (e.key === "Escape") {
        offen = false;
        knopf?.focus();
      } else {
        const alle = knoepfe();
        const da = alle.indexOf(document.activeElement as HTMLElement);
        const n = { ArrowDown: da + 1, ArrowUp: da - 1, Home: 0, End: -1 }[e.key];
        if (n === undefined) return;
        alle.at(n % alle.length)?.focus();
      }
      e.preventDefault();
      e.stopPropagation();
    };
    window.addEventListener("pointerdown", zu, true);
    window.addEventListener("keydown", taste, true);
    return () => {
      window.removeEventListener("pointerdown", zu, true);
      window.removeEventListener("keydown", taste, true);
    };
  });
</script>

<div class="schnellmenue" bind:this={feld}>
  <button type="button" class="knopf" aria-label="Schnellmenü" aria-haspopup="menu" aria-expanded={offen} title="Schnellmenü" bind:this={knopf} onclick={schalte}><Zeichen name="menue" /></button>
  {#if offen}
    <div class="menue" role="menu" aria-label="Schnellmenü">
      {#each punkte as p (p.name)}<button type="button" role="menuitem" tabindex="-1" aria-current={p.da ? "page" : undefined} onclick={() => waehle(p.tu)}>{p.name}</button>{/each}
      <hr />
      <button type="button" role="menuitemcheckbox" tabindex="-1" aria-checked={z.seitenleiste} onclick={() => waehle(() => z.schalteSeitenleiste())}>Seitenleiste {z.seitenleiste ? "ausblenden" : "einblenden"}</button>
    </div>
  {/if}
</div>

<style>
  .schnellmenue {
    position: relative;
    display: flex;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: var(--ziel);
    padding: 0 var(--abstand-2);
    border: 0;
    background: transparent;
    color: var(--text);
    cursor: pointer;
  }
  .knopf:hover,
  .knopf[aria-expanded="true"] {
    background: color-mix(in oklab, var(--text) 12%, transparent);
  }
  .knopf:focus-visible {
    outline-offset: -3px;
  }
  .menue {
    position: absolute;
    top: 100%;
    left: 0;
    z-index: 40;
    display: flex;
    flex-direction: column;
    min-width: 15rem;
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .menue button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .menue button[aria-current] {
    font-weight: 700;
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .menue button:hover,
  .menue button:focus-visible {
    background: color-mix(in oklab, var(--text) 12%, transparent);
  }
  hr {
    width: 100%;
    margin: var(--abstand-1) 0;
    border: 0;
    border-top: var(--rahmen) solid var(--rand);
  }
</style>
