<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { holeAnsicht } from "../lib/einstellungsansicht.svelte";
  import { GELTUNGSTEXT, kartenangabe, meintAuch } from "../lib/einstellungskarten";

  type Props = {
    titel?: string;
    /** In der Liste der Einstellungen: nur eine Zeile mit „Öffnen“, weil der Inhalt für einzelne Zeilen zu groß ist. */
    gross?: boolean;
    /** Die letzte Meldung in der Karte. Kommt eine neue, während ein Teil verdeckt ist, geht das Fenster auf. */
    meldung?: unknown;
    /** Unter welchem Namen die Karte in der Liste der Einstellungskarten steht, wenn ihr Titel dort schon vergeben ist. */
    eintrag?: string;
    children: Snippet;
  };
  let { titel, gross = false, meldung, eintrag, children }: Props = $props();
  const id = $props.id();
  // Nur in den Einstellungen gesetzt (0.4.5).
  const ansicht = holeAnsicht();
  const liste = $derived(ansicht?.liste === true);
  const klein = $derived(ansicht?.klein === true && !liste);
  const quadrat = $derived(!!ansicht && !liste && !klein);

  /** Für wen das hier gilt (0.5.6). */
  const gilt = $derived.by(() => {
    const g = ansicht ? kartenangabe(eintrag ?? titel)?.gilt : null;
    return g ? GELTUNGSTEXT[g === "wiki" && ansicht?.nurHier ? "pc" : g] : null;
  });

  let karte = $state<HTMLElement>();
  let innen = $state<HTMLElement>();
  let offen = $state(false);
  let erklaert = $state(false);
  let zuHoch = $state(false);
  /** Der untere Rand geht mitten durch etwas hindurch. */
  let schneidet = $state(false);
  let hatMehr = $state(false);
  let hatErklaerung = $state(false);
  let passt = $state(true);
  /** Als kleine Kachel zu eng für den Inhalt: Sie geht über die ganze Breite. */
  let breit = $state(false);
  let trefferUnten = $state(false);
  /** Ein Knopf führte hierher. */
  let gesucht = $state(false);
  /** Bei diesem Suchwort hat jemand das Fenster von Hand eingeklappt. */
  let zuBei = "";
  const zeigtAlles = $derived(offen || trefferUnten);

  /** Was in der Karte einen Namen trägt, nach dem man suchen kann. */
  const NAMEN = "h2, h3, h4, legend, label, button, [aria-label]";
  const nameVon = (e: Element) => `${e.getAttribute("aria-label") ?? ""} ${e.textContent ?? ""}`.toLocaleLowerCase("de");

  function pruefe() {
    if (!ansicht || !karte || !innen) return;
    hatErklaerung = !!innen.querySelector("p.leise");
    hatMehr = gross || [...innen.querySelectorAll("*")].some((e) => !e.closest(".zeile, p.leise") && !e.querySelector(".zeile, p.leise"));
    if (quadrat && !zeigtAlles) {
      zuHoch = innen.scrollHeight > innen.clientHeight + 2;
      const unten = innen.getBoundingClientRect().bottom;
      schneidet = [...innen.children].map((k) => k.getBoundingClientRect()).some((k) => k.top < unten && k.bottom > unten + 1);
    }
    // Einmal breit bleibt sie es, sonst spränge sie beim Messen hin und her.
    if (!klein) breit = false;
    else if (!breit && innen.clientWidth > 0) breit = innen.scrollWidth > innen.clientWidth + 2;
    const wort = ansicht.wort;
    const alles = !wort || (titel ?? "").toLocaleLowerCase("de").includes(wort) || (karte.closest("[data-gruppe]")?.getAttribute("data-gruppe") ?? "").toLocaleLowerCase("de").includes(wort) || meintAuch(eintrag ?? titel, wort);
    const funde = alles ? [] : [...innen.querySelectorAll(NAMEN)].filter((e) => nameVon(e).includes(wort));
    passt = alles || funde.length > 0;
    for (const zeile of innen.querySelectorAll(".zeile")) zeile.classList.toggle("ohnetreffer", liste && !alles && !funde.some((f) => zeile.contains(f)));
    // Liegt der Fund unter dem Rand des Quadrats, geht es für die Suche auf.
    if (!wort) trefferUnten = false;
    else if (quadrat && funde.length && !trefferUnten && zuBei !== wort) {
      const rand = innen.getBoundingClientRect().bottom;
      trefferUnten = funde.every((f) => f.getBoundingClientRect().bottom > rand + 1);
    }
    if (wort && passt) ansicht.treffer.add(id);
    else ansicht.treffer.delete(id);
  }

  $effect(() => {
    if (!ansicht || !innen) return;
    // Neu prüfen, wenn sich davon etwas ändert:
    void [ansicht.wort, liste, klein, offen, titel, gross];
    untrack(pruefe);
  });
  $effect(() => {
    if (!ansicht || !innen) return;
    const beobachter = new MutationObserver(pruefe);
    beobachter.observe(innen, { childList: true, subtree: true, characterData: true });
    // Auch ohne Umbau der Karte ändert sich die Höhe: Schriftgröße, Bilder, Fensterbreite.
    const groesse = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(pruefe);
    groesse?.observe(innen);
    for (const kind of innen.children) groesse?.observe(kind);
    return () => {
      beobachter.disconnect();
      groesse?.disconnect();
      ansicht.treffer.delete(id);
    };
  });

  $effect(() => {
    if (!ansicht?.ziel || karte?.closest("[data-abschnitt]")?.getAttribute("data-abschnitt") !== ansicht.ziel) return;
    ansicht.ziel = null;
    gesucht = true;
  });
  // In der Liste geht sie auf, als Fenster nur, wenn nicht alles hineinpasst.
  $effect(() => {
    if (!gesucht || !(liste || zuHoch)) return;
    gesucht = false;
    offen = true;
  });

  $effect(() => {
    if (!meldung || !quadrat || !zuHoch) return;
    offen = true;
    // Aufgeklappt sitzt die Karte woanders.
    void tick().then(() => innen?.querySelector('[role="alert"], [role="status"]')?.scrollIntoView?.({ block: "nearest" }));
  });

  /** Wandert die Tastatur in den verdeckten Teil, geht das Fenster auf. */
  function fokus(e: FocusEvent) {
    if (!quadrat || zeigtAlles || !innen) return;
    if ((e.target as HTMLElement).getBoundingClientRect().top >= innen.getBoundingClientRect().bottom - 4 || innen.scrollTop > 0) {
      innen.scrollTop = 0;
      offen = true;
    }
  }

  /** In der Liste erklärt ein Klick auf den Namen; geschaltet wird rechts. */
  function klick(e: MouseEvent) {
    if (!liste || offen) return;
    const ziel = e.target as HTMLElement;
    if (!ziel.closest(".zeile") || ziel.closest("input, select, button, output, .bahn, .zustand")) return;
    e.preventDefault();
    if (hatErklaerung) erklaert = !erklaert;
  }
</script>

{#if !ansicht}
  <section class="karte" aria-labelledby={titel ? id : undefined}>
    {#if titel}<h2 {id}>{titel}</h2>{/if}
    {@render children()}
  </section>
{:else}
  <section
    bind:this={karte}
    class="karte"
    class:quadrat
    class:gekuerzt={quadrat && schneidet && !zeigtAlles}
    class:alsliste={liste}
    class:klein
    class:breit={klein && breit}
    class:offen={zeigtAlles}
    class:gross
    class:erklaert
    hidden={!passt}
    aria-labelledby={titel ? id : undefined}
  >
    <div class="kopf">
      {#if titel}<h2 {id}>{titel}</h2>{/if}
      {#if gilt}<span class="gilt">{gilt}</span>{/if}
      {#if liste}
        {#if hatErklaerung && !offen}
          <button type="button" class="leiser" aria-expanded={erklaert} aria-label={`${titel ?? "Einstellung"} erklären`} onclick={() => (erklaert = !erklaert)}>?</button>
        {/if}
        {#if hatMehr}
          <button type="button" class="leiser" aria-expanded={offen} aria-label={`${titel ?? "Einstellung"} ${offen ? "schließen" : "öffnen"}`} onclick={() => (offen = !offen)}>{offen ? "Schließen" : "Öffnen"}</button>
        {/if}
      {/if}
    </div>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="innen" bind:this={innen} onfocusin={fokus} onclickcapture={klick}>
      {@render children()}
    </div>
    {#if quadrat && zuHoch}
      <button
        type="button"
        class="klappe"
        aria-expanded={zeigtAlles}
        aria-label={`${titel ?? "Fenster"} ${zeigtAlles ? "einklappen" : "ausklappen"}`}
        onclick={() => {
          offen = !zeigtAlles;
          trefferUnten = false;
          zuBei = ansicht.wort;
        }}>{zeigtAlles ? "Einklappen" : "Ausklappen"}</button
      >
    {/if}
  </section>
{/if}

<style>
  .karte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--verlauf-flaeche);
    box-shadow: var(--schatten-1);
  }
  .karte[hidden] {
    display: none;
  }
  .kopf {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--abstand-2);
  }
  .kopf h2 {
    flex: 1;
  }
  .gilt {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  /* Außer in der Liste steht es unter dem Namen. */
  .karte:not(.alsliste) .kopf {
    flex-direction: column;
    align-items: stretch;
    gap: 0;
  }
  .innen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }

  /* Als Fenster: ein Quadrat, das nur aufgeht, wenn der Inhalt höher ist. */
  .quadrat {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    aspect-ratio: 1;
    overflow: hidden;
  }
  .quadrat .innen {
    flex: 1 1 0;
    min-height: 0;
    overflow: hidden;
  }
  /* Läuft unten aus, statt Zeilen mittendurch zu schneiden. */
  .gekuerzt .innen {
    mask-image: linear-gradient(to top, transparent, black 1.5rem);
  }
  .quadrat .innen > :global(*) {
    flex-shrink: 0;
  }
  .quadrat.offen {
    grid-column: 1 / -1;
    aspect-ratio: auto;
    overflow: visible;
  }
  .quadrat.offen .innen {
    flex: none;
    overflow: visible;
  }
  .klappe,
  .leiser {
    flex: none;
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    color: var(--text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .klappe:hover,
  .leiser:hover {
    border-color: var(--akzent);
  }

  /* Als kleine Kachel: so hoch wie der Inhalt, in Spalten ohne Lücken. */
  .klein {
    box-sizing: border-box;
    min-width: 0;
    margin-bottom: var(--abstand-4);
    break-inside: avoid;
  }
  .breit {
    column-span: all;
  }

  /* Als Liste: der Name links, der Wert rechts, sonst nichts. */
  .alsliste {
    gap: 0;
    padding: var(--abstand-2) var(--abstand-4);
    box-shadow: none;
  }
  .alsliste h2 {
    font-size: var(--text-normal);
  }
  .alsliste .innen {
    gap: 0;
  }
  .alsliste.offen .innen {
    gap: var(--abstand-3);
    padding-block: var(--abstand-2);
  }
  .alsliste.gross:not(.offen) .innen {
    display: none;
  }
  .alsliste.erklaert.gross:not(.offen) .innen {
    display: flex;
  }
  .alsliste:not(.offen):not(.gross) .innen :global(:not(.zeile, .zeile *, :has(.zeile), p.leise, p.leise *)),
  .alsliste.gross:not(.offen) .innen > :global(:not(p.leise)),
  .alsliste:not(.offen):not(.erklaert) .innen :global(p.leise),
  .alsliste:not(.offen) .innen :global(.ohnetreffer) {
    display: none;
  }
  /* Hüllen um mehrere Regler werden zu einer Spalte. */
  .alsliste:not(.offen):not(.gross) .innen :global(:has(> .zeile)) {
    display: flex;
    flex-flow: column nowrap;
    align-items: stretch;
    gap: 0;
  }
  .alsliste:not(.offen):not(.gross) .innen :global(.zeile) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 18rem);
    align-items: center;
    gap: var(--abstand-3);
    max-width: none;
    min-height: var(--ziel);
    padding-block: 0.2rem;
    border-top: var(--rahmen) solid var(--rand);
    color: var(--text);
    font-size: var(--text-normal);
  }
  .alsliste:not(.offen):not(.gross) .innen :global(.zeile > span:first-child) {
    color: var(--text);
    font-size: inherit;
  }
  .alsliste:not(.offen):not(.gross) .innen :global(.zeile.ohnetreffer) {
    display: none;
  }
</style>
