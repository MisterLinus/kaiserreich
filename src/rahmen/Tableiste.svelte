<script lang="ts">
  // Die Tabs eines Bereichs und rechts daneben die Knöpfe für neuen Tab,
  // geteilte Ansicht und eigenes Fenster. Tabs lassen sich mit Maus oder
  // Finger ziehen: an eine andere Stelle, in die andere Hälfte oder aus dem
  // Fenster heraus, wodurch ein eigenes Fenster entsteht.
  import { onDestroy } from "svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { seiteAus } from "../lib/arbeitsflaeche.svelte";
  import { seitentitel } from "../lib/seiten";
  import { erlaubteStelle, rueckt } from "../lib/tabzug";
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

  /** Maus oder Finger liegt auf einem Tab, gezogen ist er vielleicht noch nicht. */
  let griff: { nr: number; x: number; y: number; dx: number; dy: number; kasten: HTMLElement; laeuft: boolean; aussen: boolean } | null = null;
  const zug = $derived(z.tabzug);

  /** Die Tabs einer Hälfte mit ihren Plätzen in Ruhe, also ohne das Rücken beim Ziehen. */
  function plaetze(hier: number) {
    const tabs = [...document.querySelectorAll<HTMLElement>(`[data-bereich="${hier}"] [data-tab]`)];
    const rolle = tabs[0]?.parentElement;
    const r = rolle?.getBoundingClientRect();
    const anfang = (r?.left ?? 0) - (rolle?.scrollLeft ?? 0) - (tabs[0]?.offsetLeft ?? 0);
    return { r, tabs: tabs.map((t) => ({ links: anfang + t.offsetLeft, breite: t.offsetWidth })) };
  }

  /** Findet heraus, wohin der Tab an dieser Stelle des Fensters fallen würde. */
  function zielBei(x: number, y: number): { bereich: number; stelle: number } | null {
    const flaeche = document.elementFromPoint?.(x, y)?.closest<HTMLElement>("[data-bereich]");
    if (!flaeche) return null;
    const ziel = Number(flaeche.dataset.bereich);
    const { r, tabs } = plaetze(ziel);
    // Über dem Inhalt einer Hälfte losgelassen: hinten anfügen.
    const stelle = r && y <= r.bottom ? tabs.filter((t) => t.links + t.breite / 2 < x).length : tabs.length;
    const angeheftet = !!bereich.tabs.find((t) => t.nr === griff?.nr)?.angeheftet;
    return { bereich: ziel, stelle: erlaubteStelle(stelle, angeheftet, f.bereiche[ziel]?.tabs.filter((t) => t.angeheftet).length ?? 0) };
  }

  function zugBeginnt(ereignis: PointerEvent, nr: number) {
    if (ereignis.button !== 0) return;
    lande?.();
    const knopf = ereignis.currentTarget as HTMLElement;
    const kasten = knopf.parentElement!;
    const r = kasten.getBoundingClientRect();
    griff = { nr, x: ereignis.clientX, y: ereignis.clientY, dx: ereignis.clientX - r.left, dy: ereignis.clientY - r.top, kasten, laeuft: false, aussen: false };
    // Hält den Zug fest, auch wenn der Zeiger den Tab oder das Fenster verlässt.
    try {
      knopf.setPointerCapture?.(ereignis.pointerId);
    } catch {
      // Ohne Festhalten endet der Zug schlimmstenfalls am Rand des Tabs.
    }
  }

  function zugLaeuft(ereignis: PointerEvent) {
    if (!griff) return;
    const { clientX: x, clientY: y } = ereignis;
    // Erst ab einem kleinen Weg gilt es als Ziehen, sonst bleibt es ein Klick.
    if (!griff.laeuft && Math.hypot(x - griff.x, y - griff.y) < 8) return;
    const alt = bereich.tabs.findIndex((t) => t.nr === griff!.nr);
    if (alt < 0) return zugBricht();
    griff.laeuft = true;
    griff.aussen = x < 0 || y < 0 || x > window.innerWidth || y > window.innerHeight;
    // Wo er nirgends hinfiele, bleibt sein alter Platz frei.
    const ziel = griff.aussen ? { bereich: -1, stelle: 0 } : (zielBei(x, y) ?? { bereich: index, stelle: alt });
    const r = griff.kasten;
    z.tabzug = { nr: griff.nr, von: index, alt, ...ziel, titel: seitentitel(bereich.tabs[alt].seite, z.bereiche, z.mitKi), breite: r.offsetWidth, hoehe: r.offsetHeight, links: x - griff.dx, oben: y - griff.dy, gleitet: false };
  }

  /** Beendet das Gleiten sofort, etwa wenn schon der nächste Tab gegriffen wird. */
  let lande: (() => void) | null = null;
  /** Der Tab gleitet in die Lücke, erst dort wird umgeordnet. */
  function gleite(fertig: () => void) {
    const t = z.tabzug!;
    const { r, tabs } = plaetze(t.bereich);
    const s = t.stelle;
    const davor = tabs[s - 1];
    let links = tabs[s]?.links ?? (davor ? davor.links + davor.breite : (r?.left ?? 0));
    if (t.bereich === t.von && s > t.alt && davor) links = davor.links + davor.breite - t.breite;
    const tempo = getComputedStyle(griff?.kasten ?? document.body).getPropertyValue("--tempo");
    const ms = (parseFloat(tempo) || 0) * (/\ds$/.test(tempo.trim()) ? 1000 : 1);
    z.tabzug = { ...t, links: r ? Math.min(links, Math.max(r.left, r.right - t.breite)) : links, oben: r?.top ?? t.oben, gleitet: true };
    let uhr = 0;
    lande = () => {
      clearTimeout(uhr);
      lande = null;
      z.tabzug = null;
      fertig();
    };
    if (ms > 0) uhr = window.setTimeout(() => lande?.(), ms);
    else lande();
  }

  function zugEndet(ereignis: PointerEvent) {
    const [ende, ziel] = [griff, z.tabzug];
    if (ende?.laeuft && ziel) {
      if (ende.aussen) {
        z.tabzug = null;
        z.loese(index, ende.nr, { x: ereignis.screenX, y: ereignis.screenY });
      } else gleite(() => f.verschiebe(ziel.von, ende.nr, ziel.bereich, ziel.stelle));
    }
    griff = null;
  }

  /** Abgebrochen: zurück an den alten Platz. */
  function zugBricht() {
    if (griff?.laeuft && z.tabzug) {
      z.tabzug = { ...z.tabzug, bereich: z.tabzug.von, stelle: z.tabzug.alt };
      gleite(() => {});
    }
    griff = null;
  }
  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape" || !griff?.laeuft) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    zugBricht();
  }
  onDestroy(() => {
    if (lande) lande();
    else if (griff?.laeuft) z.tabzug = null;
  });
</script>

<svelte:window onkeydowncapture={taste} />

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
        class:zieht={zug?.von === index && zug.nr === tab.nr}
        class:rueckt={!!zug}
        style:transform={rueckt(zug, index, stelle) ? `translateX(${rueckt(zug, index, stelle)}px)` : null}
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
  /* Seinen Platz hält die Lücke frei, ihn selbst zeigt `Tabgeist`. */
  .tab.zieht {
    opacity: 0;
  }
  .tab.rueckt {
    transition: transform var(--tempo) ease-out;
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
