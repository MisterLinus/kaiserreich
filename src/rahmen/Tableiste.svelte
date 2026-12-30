<script lang="ts">
  // Die Tabs eines Bereichs und rechts daneben die Knöpfe für neuen Tab,
  // geteilte Ansicht und eigenes Fenster. Tabs lassen sich mit Maus oder
  // Finger ziehen: an eine andere Stelle, in die andere Hälfte oder aus dem
  // Fenster heraus, wodurch ein eigenes Fenster entsteht.
  import Zeichen from "../design/Zeichen.svelte";
  import { seiteAus } from "../lib/arbeitsflaeche.svelte";
  import { seitentitel } from "../lib/seiten";
  import { BEFEHLE, tasteFuer } from "../lib/tasten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { index }: { index: number } = $props();
  const z = holeZustand();
  const f = $derived(z.flaeche);
  const bereich = $derived(f.bereiche[index]);
  const seite = $derived(index === 0 ? "links" : "rechts");
  const aktiv = $derived(bereich?.tabs.find((t) => t.nr === bereich.aktiv));

  /** Beschriftung eines Knopfs samt Tastenkürzel, falls eines gilt. */
  function tipp(befehl: string, text: string): string {
    const b = BEFEHLE.find((x) => x.id === befehl);
    const taste = b ? tasteFuer(b, z.kuerzel) : "";
    return taste ? `${text} (${taste})` : text;
  }

  /** Der Tab, der gerade gezogen wird. */
  let zug = $state<{ nr: number; x: number; y: number; laeuft: boolean; aussen: boolean } | null>(null);

  /** Findet heraus, wohin der Tab an dieser Stelle des Fensters fallen würde. */
  function zielBei(x: number, y: number): { bereich: number; stelle: number } | null {
    const flaeche = document.elementFromPoint?.(x, y)?.closest<HTMLElement>("[data-bereich]");
    if (!flaeche) return null;
    const tabs = [...flaeche.querySelectorAll<HTMLElement>("[data-tab]")];
    const leiste = tabs[0]?.parentElement?.getBoundingClientRect();
    // Über dem Inhalt einer Hälfte losgelassen: hinten anfügen.
    const stelle = leiste && y <= leiste.bottom ? tabs.filter((tab) => {
      const r = tab.getBoundingClientRect();
      return r.left + r.width / 2 < x;
    }).length : tabs.length;
    return { bereich: Number(flaeche.dataset.bereich), stelle };
  }

  function zugBeginnt(ereignis: PointerEvent, nr: number) {
    if (ereignis.button !== 0) return;
    zug = { nr, x: ereignis.clientX, y: ereignis.clientY, laeuft: false, aussen: false };
    // Hält den Zug fest, auch wenn der Zeiger den Tab oder das Fenster verlässt.
    try {
      (ereignis.currentTarget as HTMLElement).setPointerCapture?.(ereignis.pointerId);
    } catch {
      // Ohne Festhalten endet der Zug schlimmstenfalls am Rand des Tabs.
    }
  }

  function zugLaeuft(ereignis: PointerEvent) {
    if (!zug) return;
    const { clientX: x, clientY: y } = ereignis;
    // Erst ab einem kleinen Weg gilt es als Ziehen, sonst bleibt es ein Klick.
    if (!zug.laeuft && Math.hypot(x - zug.x, y - zug.y) < 8) return;
    zug.laeuft = true;
    zug.aussen = x < 0 || y < 0 || x > window.innerWidth || y > window.innerHeight;
    z.tabzug = zug.aussen ? null : zielBei(x, y);
  }

  function zugEndet(ereignis: PointerEvent) {
    const ende = zug;
    const ziel = z.tabzug;
    zug = null;
    z.tabzug = null;
    if (!ende?.laeuft) return;
    if (ende.aussen) z.loese(index, ende.nr, { x: ereignis.screenX, y: ereignis.screenY });
    else if (ziel) f.verschiebe(index, ende.nr, ziel.bereich, ziel.stelle);
  }

  function zugBricht() {
    zug = null;
    z.tabzug = null;
  }

  const fallstelle = $derived(z.tabzug?.bereich === index ? z.tabzug.stelle : -1);
</script>

<div class="leiste" class:fokus={f.geteilt && f.fokus === index}>
  {#if aktiv}
    <div class="knoepfe blaettern">
      <button
        type="button"
        aria-label="Eine Seite zurück"
        title={tipp("tab.zurueck", aktiv.zurueck.length ? `Zurück zu „${seitentitel(seiteAus(aktiv.zurueck[aktiv.zurueck.length - 1]), z.bereiche, z.mitKi)}“` : "Eine Seite zurück")}
        disabled={aktiv.zurueck.length === 0}
        onclick={() => f.blaettere(-1, index)}
      >
        <Zeichen name="links" />
      </button>
      <button
        type="button"
        aria-label="Eine Seite vor"
        title={tipp("tab.vor", aktiv.vor.length ? `Vor zu „${seitentitel(seiteAus(aktiv.vor[aktiv.vor.length - 1]), z.bereiche, z.mitKi)}“` : "Eine Seite vor")}
        disabled={aktiv.vor.length === 0}
        onclick={() => f.blaettere(1, index)}
      >
        <Zeichen name="rechts" />
      </button>
    </div>
  {/if}
  <div class="tabs" role="tablist" aria-label={f.geteilt ? `Tabs ${seite}` : "Tabs"}>
    {#each bereich.tabs as tab, stelle (tab.nr)}
      {@const titel = seitentitel(tab.seite, z.bereiche, z.mitKi)}
      <div
        class="tab"
        class:angeheftet={tab.angeheftet}
        class:aktiv={tab.nr === bereich.aktiv}
        class:zieht={zug?.laeuft && zug.nr === tab.nr}
        class:davor={fallstelle === stelle}
        class:danach={fallstelle === bereich.tabs.length && stelle === bereich.tabs.length - 1}
        role="presentation"
        data-tab={tab.nr}
      >
        <button
          type="button"
          role="tab"
          class="name"
          aria-selected={tab.nr === bereich.aktiv}
          title={titel}
          onclick={() => f.waehle(index, tab.nr)}
          onpointerdown={(e) => zugBeginnt(e, tab.nr)}
          onpointermove={zugLaeuft}
          onpointerup={zugEndet}
          onpointercancel={zugBricht}
          onauxclick={(e) => e.button === 1 && f.schliesse(index, tab.nr)}
        >
          {titel}
        </button>
        {#if tab.angeheftet}
          <button type="button" class="zu nadel" aria-label={`Tab „${titel}“ lösen`} title="Angeheftet. Klick löst den Tab wieder." onclick={() => f.hefte(index, tab.nr)}>
            <Zeichen name="nadel" />
          </button>
        {:else}
          <button type="button" class="zu" aria-label={`Tab „${titel}“ schließen`} title={tipp("tab.schliessen", "Tab schließen")} onclick={() => f.schliesse(index, tab.nr)}>
            <Zeichen name="schliessen" />
          </button>
        {/if}
      </div>
    {/each}
  </div>

  <div class="knoepfe">
    <button
      type="button"
      class="schmal"
      aria-label="Geschlossenen Tab wieder öffnen"
      title={tipp("tab.wiederoeffnen", f.geschlossen.length ? `„${seitentitel(f.geschlossen[f.geschlossen.length - 1].tab.seite, z.bereiche, z.mitKi)}“ wieder öffnen` : "Geschlossenen Tab wieder öffnen")}
      disabled={f.geschlossen.length === 0}
      onclick={() => f.oeffneGeschlossenen()}
    >
      <Zeichen name="tabzurueck" />
    </button>
    <button type="button" aria-label="Neuer Tab" title={tipp("tab.neu", "Neuer Tab")} onclick={() => f.oeffne("start", index)}>
      <Zeichen name="plus" />
    </button>
    {#if f.geteilt}
      <button
        type="button"
        aria-label="Tab in die andere Hälfte schieben"
        title={tipp("tab.hinueber", "Tab in die andere Hälfte schieben")}
        onclick={() => f.hinueber(index)}
      >
        <Zeichen name="hinueber" />
      </button>
      <button type="button" aria-label="Ansicht zusammenführen" title={tipp("ansicht.teilen", "Ansicht zusammenführen")} onclick={() => f.vereine()}>
        <Zeichen name="vereinen" />
      </button>
    {:else}
      <button
        type="button"
        class="breit"
        aria-label="Ansicht teilen"
        title={tipp("ansicht.teilen", "Ansicht teilen: zwei Seiten nebeneinander")}
        onclick={() => {
          f.fokus = index;
          f.teile();
        }}
      >
        <Zeichen name="teilen" />
      </button>
    {/if}
    <button type="button" class="breit" aria-label="Tab in ein eigenes Fenster lösen" title={tipp("tab.loesen", "Tab in ein eigenes Fenster lösen")} onclick={() => z.loese(index)}>
      <Zeichen name="loesen" />
    </button>
  </div>
</div>

<style>
  /* So schmal wie ein Handy: kein Platz für zwei Seiten nebeneinander. */
  @media (max-width: 40rem) {
    .knoepfe .breit {
      display: none;
    }
  }
  .leiste {
    display: flex;
    align-items: stretch;
    flex: none;
    min-height: var(--ziel);
    background: color-mix(in oklab, var(--flaeche-2) 85%, transparent);
    border-bottom: var(--rahmen) solid var(--rand);
    border-top: 2px solid transparent;
  }
  .leiste.fokus {
    border-top-color: var(--akzent);
  }
  .tabs {
    display: flex;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }
  .tab {
    display: flex;
    align-items: stretch;
    flex: 0 1 14rem;
    min-width: 4.5rem;
    border-right: var(--rahmen) solid var(--rand);
    color: var(--text-leise);
  }
  .tab.aktiv {
    background: var(--flaeche-0);
    color: var(--text);
    box-shadow: inset 0 -2px 0 var(--akzent);
  }
  .tab.angeheftet {
    flex-basis: 10rem;
  }
  .nadel {
    color: var(--akzent);
    opacity: 1;
  }
  .tab.zieht {
    opacity: 0.5;
  }
  /* Zeigt, wo ein gezogener Tab landen würde. */
  .tab.davor {
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .tab.danach {
    box-shadow: inset -3px 0 0 var(--akzent);
  }
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition: background var(--tempo);
  }
  button:hover {
    background: color-mix(in oklab, var(--text) 10%, transparent);
  }
  button:focus-visible {
    outline-offset: -3px;
  }
  .name {
    display: block;
    flex: 1;
    min-width: 0;
    padding: 0 var(--abstand-1) 0 var(--abstand-3);
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    text-align: left;
    touch-action: none;
  }
  .zu {
    flex: none;
    width: 2rem;
    opacity: 0.7;
  }
  .zu:hover {
    opacity: 1;
  }
  .knoepfe {
    display: flex;
    flex: none;
    color: var(--text);
  }
  .knoepfe button {
    min-width: var(--ziel);
  }
  .knoepfe .schmal {
    min-width: 2rem;
  }
  @media (pointer: coarse) {
    .knoepfe .schmal {
      min-width: var(--ziel);
    }
  }
  .knoepfe button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .blaettern {
    border-right: var(--rahmen) solid var(--rand);
  }
  @media (pointer: coarse) {
    .zu {
      width: var(--ziel);
    }
  }
</style>
