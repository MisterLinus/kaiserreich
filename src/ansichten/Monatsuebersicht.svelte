<script lang="ts">
  // Ein Monat mit den Spielterminen (0.6.27). Ein Klick auf einen Tag zeigt ihn
  // nur, angelegt wird dabei nichts.
  import { tick } from "svelte";
  import Knopf from "../design/Knopf.svelte";
  import type { Spieltermin } from "../lib/kern";
  import { heute, monatswort, plusMonate, plusTage, tageIm, tagname, WOCHENTAGE, wochen } from "../lib/spieltermine";

  let { monat, tag, termine, titel, onmonat, ontag }: { monat: string; tag: string; termine: Spieltermin[]; titel: (t: Spieltermin) => string; onmonat: (m: string) => void; ontag: (t: string) => void } = $props();
  const jetzt = heute();
  const am = (t: string) => termine.filter((x) => x.datum === t);
  const ansage = (x: Spieltermin) => `${titel(x)}${x.aus ? " fällt aus" : x.zeit ? `, ${x.zeit} Uhr` : ""}`;
  let feld = $state<HTMLElement>();
  /** Dieser Tag ist mit der Tabulatortaste erreichbar, die übrigen mit den Pfeiltasten. */
  const ziel = $derived(tag.startsWith(monat) ? tag : jetzt.startsWith(monat) ? jetzt : `${monat}-01`);

  async function taste(e: KeyboardEvent, t: string) {
    const schritt = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[e.key];
    let neu = schritt ? plusTage(t, schritt) : "";
    if (e.key === "Home") neu = `${monat}-01`;
    if (e.key === "End") neu = `${monat}-${tageIm(monat)}`;
    if (e.key === "PageUp" || e.key === "PageDown") {
      const m = plusMonate(monat, e.key === "PageUp" ? -1 : 1);
      neu = `${m}-${String(Math.min(Number(t.slice(8)), tageIm(m))).padStart(2, "0")}`;
    }
    if (!neu || e.ctrlKey || e.altKey || e.metaKey) return;
    e.preventDefault();
    ontag(neu);
    await tick();
    feld?.querySelector<HTMLElement>(`[data-tag="${neu}"]`)?.focus();
  }
</script>

<section aria-label="Monatsübersicht">
  <div class="kopf">
    <Knopf onclick={() => onmonat(plusMonate(monat, -1))}>Zurück</Knopf>
    <h2 aria-live="polite">{monatswort(monat)}</h2>
    <Knopf onclick={() => onmonat(plusMonate(monat, 1))}>Weiter</Knopf>
    <Knopf art="still" onclick={() => ontag(jetzt)}>Heute</Knopf>
  </div>
  <div class="monat" bind:this={feld}>
    <div class="woche namen" aria-hidden="true">{#each WOCHENTAGE as w (w)}<span>{w}</span>{/each}</div>
    {#each wochen(monat) as w, i (i)}
      <div class="woche">
        {#each w as t, j (j)}
          {#if t}
            {@const da = am(t)}
            <button type="button" data-tag={t} class:heute={t === jetzt} class:voll={da.some((x) => !x.aus)} aria-pressed={t === tag} aria-current={t === jetzt ? "date" : undefined} tabindex={t === ziel ? 0 : -1} aria-label={`${tagname(t)}${da.length ? `: ${da.map(ansage).join("; ")}` : ", kein Spieltermin"}`} onclick={() => ontag(t)} onkeydown={(e) => void taste(e, t)}>
              <span class="zahl">{Number(t.slice(8))}</span>
              {#each da.slice(0, 2) as x (x.id)}<span class="termin" class:aus={x.aus}>{#if x.aus}<s>{titel(x)}</s> fällt aus{:else}{titel(x)} {x.zeit}{/if}</span>{/each}
              {#if da.length > 2}<span class="termin">und {da.length - 2} weitere</span>{/if}
              {#if da.length}<span class="punkt" class:aus={da.every((x) => x.aus)}></span>{/if}
            </button>
          {:else}<span class="leer"></span>{/if}
        {/each}
      </div>
    {/each}
  </div>
</section>

<style>
  section {
    display: grid;
    gap: var(--abstand-3);
    container-type: inline-size;
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  h2 {
    min-width: 11rem;
    margin: 0;
    text-align: center;
    font-size: var(--text-gross);
  }
  /* Schmal bleibt der Kopf eine Zeile, der Monat bricht um. */
  @container (max-width: 32rem) {
    .kopf {
      flex-wrap: nowrap;
    }
    h2 {
      flex: 1;
      min-width: 0;
      font-size: var(--text-normal);
    }
  }
  .monat {
    display: grid;
    gap: 4px;
  }
  .woche {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 4px;
  }
  .namen {
    color: var(--text-leise);
    font-size: var(--text-klein);
    text-align: center;
  }
  button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    min-height: 5.5rem;
    padding: var(--abstand-1) var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: var(--flaeche-2);
  }
  button[aria-pressed="true"] {
    border-color: var(--akzent);
    box-shadow: inset 0 0 0 1px var(--akzent);
  }
  .heute .zahl {
    color: var(--akzent);
    font-weight: 700;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .termin {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: var(--text-klein);
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
  .termin.aus {
    color: var(--text-leise);
  }
  .punkt {
    display: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--akzent);
  }
  .punkt.aus {
    border: var(--rahmen) solid var(--text-leise);
    background: none;
  }
  /* Schmal steht im Kästchen nur ein Punkt. Was es ist, steht darunter beim Tag. */
  @container (max-width: 38rem) {
    button {
      align-items: center;
      min-height: var(--ziel);
      padding: var(--abstand-1);
    }
    .termin {
      display: none;
    }
    .punkt {
      display: block;
    }
  }
</style>
