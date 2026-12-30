<script lang="ts" module>
  export type Kartenteil = "provinz" | "ort" | "pin";
  export type Gewaehlt = { teil: Kartenteil; id: string };
</script>

<script lang="ts">
  // Die Landkarte (0.6.20): ein Bild, darüber Provinzen, Orte und Figuren.
  // Spieler und Spielleitung sehen dieselbe Ansicht, bei Spielern steht darin
  // nur, was der Kern ihnen schickt. Verschieben und Vergrößern ändern bloß den
  // Ausschnitt: Dabei wird nichts nachgeladen.
  import { onMount, untrack } from "svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import type { Landkartensicht } from "../../lib/kern";
  import { ANFANG, bilderVon, GANZ, halte, lage, massstab, mitte, naeher, namensplaetze, ORTSARTEN, pfad, schiebe, stelle } from "../../lib/landkarte";

  let { kampagne, karte, gewaehlt = $bindable(null), form = $bindable(1.5), setzt = "", onstelle, onversetze }: {
    kampagne: string;
    karte: Landkartensicht;
    gewaehlt?: Gewaehlt | null;
    /** Breite durch Höhe des Bildes, sobald es geladen ist. */
    form?: number;
    /** Was der nächste Klick setzt, etwa „Hafen“. Leer: Ein Klick wählt aus. */
    setzt?: string;
    onstelle?: (x: number, y: number) => void;
    /** Nur beim Bearbeiten: Orte und Figuren lassen sich ziehen. */
    onversetze?: (teil: "ort" | "pin", id: string, x: number, y: number) => void;
  } = $props();

  const bild = (name: string | undefined) => kampagnen.datei(kampagne, name);
  $effect(() => {
    for (const n of bilderVon(karte)) kampagnen.hole(kampagne, n);
  });
  const grund = $derived(bild(karte.bild));

  let zeigt = $state({ provinzen: true, orte: true, pins: true });
  const EBENEN = [["provinzen", "Provinzen"], ["orte", "Orte"], ["pins", "Figuren"]] as const;

  // ---------- Blick ----------
  let breite = $state(900);
  let hoehe = $state(600);
  const fenster = $derived({ breite, hoehe, form });
  let roh = $state({ ...ANFANG });
  const blick = $derived(halte(roh, fenster));
  const l = $derived(lage(blick, fenster));

  let feld: HTMLElement;
  /** Punkte im Fenster statt auf dem Bildschirm. */
  const hier = (e: { clientX: number; clientY: number }): [number, number] => {
    const r = feld.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
  };
  // Zwei Finger vergrößern, einer schiebt.
  const finger = new Map<number, [number, number]>();
  let zug: { teil: "ort" | "pin"; id: string } | null = null;
  let start: [number, number] = [0, 0];
  let weit = false;
  let versetzt = $state<{ id: string; x: number; y: number } | null>(null);
  function runter(e: PointerEvent) {
    if (e.button !== 0) return;
    finger.set(e.pointerId, hier(e));
    if (finger.size > 1) return void ([zug, versetzt, weit] = [null, null, true]);
    [start, weit] = [hier(e), false];
    const s = (e.target as Element).closest<HTMLElement>("[data-ziehbar]");
    zug = onversetze && s ? { teil: s.dataset.ziehbar as "ort" | "pin", id: s.dataset.id! } : null;
  }
  function bewegt(e: PointerEvent) {
    const vorher = finger.get(e.pointerId);
    if (!vorher) return;
    const jetzt = hier(e);
    if (finger.size === 1) {
      if (!weit && Math.hypot(jetzt[0] - start[0], jetzt[1] - start[1]) < 6) return;
      // Erst ab hier gehört der Zeiger der Karte, sonst käme kein Klick mehr an.
      if (!weit) feld.setPointerCapture?.(e.pointerId);
      weit = true;
      if (zug) versetzt = { id: zug.id, ...stelle(blick, fenster, ...jetzt) };
      else roh = schiebe(blick, fenster, jetzt[0] - vorher[0], jetzt[1] - vorher[1]);
    } else if (finger.size === 2) {
      const andere = [...finger].find(([id]) => id !== e.pointerId)![1];
      const abstand = (p: [number, number]) => Math.hypot(p[0] - andere[0], p[1] - andere[1]) || 1;
      const m = [(vorher[0] + andere[0]) / 2, (vorher[1] + andere[1]) / 2];
      const gezogen = schiebe(blick, fenster, (jetzt[0] - vorher[0]) / 2, (jetzt[1] - vorher[1]) / 2);
      roh = naeher(gezogen, fenster, abstand(jetzt) / abstand(vorher), m[0], m[1]);
    }
    finger.set(e.pointerId, jetzt);
  }
  function hoch(e: PointerEvent, gilt = true) {
    if (!finger.delete(e.pointerId) || finger.size) return;
    if (gilt && zug && versetzt) onversetze?.(zug.teil, zug.id, versetzt.x, versetzt.y);
    [zug, versetzt] = [null, null];
  }
  /** Ein Klick nach dem Ziehen wählt nichts aus. */
  function klick(e: MouseEvent) {
    if (weit && e.detail) return void (e.stopPropagation(), (weit = false));
    if (setzt && e.detail) {
      e.stopPropagation();
      const s = stelle(blick, fenster, ...hier(e));
      onstelle?.(s.x, s.y);
    } else if (!(e.target as Element).closest("[data-teil]")) gewaehlt = null;
  }
  // Das Rad soll nur vergrößern, nicht zugleich die Seite rollen.
  function rad(e: WheelEvent) {
    e.preventDefault();
    roh = naeher(blick, fenster, e.deltaY < 0 ? 1.18 : 1 / 1.18, ...hier(e));
  }
  onMount(() => {
    feld.addEventListener("wheel", rad, { passive: false });
    return () => feld.removeEventListener("wheel", rad);
  });
  function taste(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const tu: Record<string, () => void> = {
      ArrowLeft: () => (roh = schiebe(blick, fenster, 80, 0)),
      ArrowRight: () => (roh = schiebe(blick, fenster, -80, 0)),
      ArrowUp: () => (roh = schiebe(blick, fenster, 0, 80)),
      ArrowDown: () => (roh = schiebe(blick, fenster, 0, -80)),
      "+": () => (roh = naeher(blick, fenster, 1.3)),
      "-": () => (roh = naeher(blick, fenster, 1 / 1.3)),
      "0": () => (roh = { ...ANFANG }),
    };
    if (setzt && (e.key === "Enter" || e.key === " ")) {
      const s = stelle(blick, fenster, breite / 2, hoehe / 2);
      tu[e.key] = () => onstelle?.(s.x, s.y);
    } else if (gewaehlt && e.key === "Escape") tu.Escape = () => (gewaehlt = null);
    if (!tu[e.key]) return;
    e.preventDefault();
    e.stopPropagation();
    tu[e.key]();
  }
  /** Wer mit der Tabtaste ankommt, soll auch sehen, wo er ist. */
  function insBild(x: number, y: number) {
    const [px, py] = [l.links + (x / GANZ) * l.breite, l.oben + (y / GANZ) * l.hoehe];
    if (!finger.size && (px < 0 || py < 0 || px > breite || py > hoehe)) roh = halte({ ...blick, x, y }, fenster);
  }

  // ---------- Was darauf liegt ----------
  const besitzer = $derived(new Map(karte.kartenbesitzer.map((b) => [b.id, b])));
  // Die Mitte hängt nur an der Grenze, nicht am Besitzer oder am Ausschnitt.
  const gemerkt = new Map<string, ReturnType<typeof mitte>>();
  const mitteVon = (umriss: string[]) => {
    const s = umriss.join("|");
    if (!gemerkt.has(s)) gemerkt.set(s, mitte(umriss));
    return gemerkt.get(s) ?? null;
  };
  const provinzen = $derived(karte.provinzen.map((p) => ({ ...p, bei: besitzer.get(p.besitzer), m: mitteVon(p.umriss), d: pfad(p.umriss) })));
  // Gerechnet für die ganze Karte: Beim Vergrößern bleibt jeder Name, wo er ist.
  const ganz = $derived(lage(ANFANG, fenster));
  const namen = $derived(namensplaetze(karte.provinzen, [...(zeigt.orte ? karte.orte : []), ...(zeigt.pins ? karte.pins.map((x) => ({ ...x, name: "" })) : [])], ganz.breite, ganz.hoehe));
  const zeichen = $derived(new Map(karte.ortszeichen.map((z) => [z.id, z.bild])));
  const artname = (art: string) => ORTSARTEN.find((a) => a.wert === art)?.anzeige ?? "Ort";
  const ort = <T extends { id: string; x: number; y: number }>(o: T) => (versetzt?.id === o.id ? versetzt : o);
  const wo = (o: { x: number; y: number }) => `left:${o.x / 100}%;top:${o.y / 100}%`;
  const ist = (teil: Kartenteil, id: string) => gewaehlt?.teil === teil && gewaehlt.id === id;
  const waehle = (teil: Kartenteil, id: string) => (gewaehlt = untrack(() => ist(teil, id)) ? null : { teil, id });
  /** Seitenlänge des Wappens in Pixeln: Es bleibt in der Fläche und wächst mit ihr. */
  const wappen = (platz: number) => Math.min(320, (platz / GANZ) * l.hoehe * 1.8);
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<div class="landkarte">
<div class="fenster" class:setzt={!!setzt} role="application" tabindex="0" aria-label={`Karte: ${karte.name || "ohne Namen"}. Pfeiltasten verschieben, Plus und Minus vergrößern, Null zeigt alles.`}
  style:--form={form} style:--mass={massstab(l.breite)} bind:this={feld} bind:clientWidth={breite} bind:clientHeight={hoehe}
  onpointerdown={runter} onpointermove={bewegt} onpointerup={hoch} onpointercancel={(e) => hoch(e, false)} onlostpointercapture={(e) => hoch(e, false)} onclickcapture={klick} onkeydown={taste}>
  <div class="blatt" style:left="{l.links}px" style:top="{l.oben}px" style:width="{l.breite}px" style:height="{l.hoehe}px">
    {#if grund}<img class="grund" src={grund} alt="" draggable="false" onload={(e) => { const i = e.currentTarget as HTMLImageElement; if (i.naturalHeight) form = i.naturalWidth / i.naturalHeight; }} />{:else}<p class="fehlt" role="status">{karte.bild ? "Das Kartenbild ist noch nicht da." : "Zu dieser Karte gehört noch kein Bild."}</p>{/if}
    {#if zeigt.provinzen}
      <svg viewBox="0 0 {GANZ} {GANZ}" preserveAspectRatio="none">
        {#each provinzen as p (p.id)}
          {#if p.d}
            <path d={p.d} fill-rule="evenodd" class="provinz" class:gewaehlt={ist("provinz", p.id)} class:verborgen={p.verborgen} style:--farbe={p.bei?.farbe || "var(--karte-frei)"} vector-effect="non-scaling-stroke"
              data-teil="provinz" role="button" tabindex="0" aria-pressed={ist("provinz", p.id)} aria-label={`Provinz ${p.name || "ohne Namen"}, ${p.bei ? `Besitzer: ${p.bei.name === "?" ? "unbekannt" : p.bei.name}` : "ohne Besitzer"}${p.verborgen ? ", für Spieler verdeckt" : ""}`}
              onfocus={() => p.m && insBild(p.m.x, p.m.y)} onclick={() => waehle("provinz", p.id)} onkeydown={(e) => !setzt && (e.key === "Enter" || e.key === " ") && (e.preventDefault(), waehle("provinz", p.id))} />
          {/if}
        {/each}
      </svg>
      {#each provinzen as p (p.id)}
        {#if p.m}
          <div class="schrift" class:verborgen={p.verborgen} style={wo(p.m)}>
            {#if bild(p.bei?.wappen)}<img src={bild(p.bei!.wappen)} alt="" draggable="false" style:width="{wappen(p.m.platz)}px" style:height="{wappen(p.m.platz)}px" />{:else if p.bei?.name === "?"}<span class="frage" aria-hidden="true" style:font-size="{wappen(p.m.platz) * 0.8}px">?</span>{/if}
          </div>
          <b class="provinzname" class:verborgen={p.verborgen} style={wo(namen.get(p.id) ?? p.m)}>{p.name}</b>
        {/if}
      {/each}
    {/if}
    {#if zeigt.orte}
      {#each karte.orte as o (o.id)}
        {@const z = bild(zeichen.get(o.art))}
        <button type="button" class="ort" class:gewaehlt={ist("ort", o.id)} class:verborgen={o.verborgen} style={wo(ort(o))} data-teil="ort" data-ziehbar={onversetze ? "ort" : undefined} data-id={o.id} aria-pressed={ist("ort", o.id)} aria-label={`${artname(o.art)} ${o.name || "ohne Namen"}${o.verborgen ? ", für Spieler verdeckt" : ""}`} onfocus={() => insBild(o.x, o.y)} onclick={() => waehle("ort", o.id)}>
          {#if z}<img src={z} alt="" draggable="false" />{:else}<span class="punkt" aria-hidden="true"></span>{/if}
          <span class="name">{o.name}</span>
        </button>
      {/each}
    {/if}
    {#if zeigt.pins}
      {#each karte.pins as p (p.id)}
        <button type="button" class="pin" class:gewaehlt={ist("pin", p.id)} class:verborgen={p.verborgen} style={wo(ort(p))} data-teil="pin" data-ziehbar={onversetze ? "pin" : undefined} data-id={p.id} aria-pressed={ist("pin", p.id)} aria-label={`Figur ${p.name || "ohne Namen"}${p.verborgen ? ", für Spieler verdeckt" : ""}`} title={p.name} onfocus={() => insBild(p.x, p.y)} onclick={() => waehle("pin", p.id)}>
          {#if bild(p.bild)}<img src={bild(p.bild)} alt="" draggable="false" />{:else}<span aria-hidden="true">{(p.name || "?").slice(0, 1)}</span>{/if}
        </button>
      {/each}
    {/if}
  </div>
  {#if setzt}<span class="kreuz" aria-hidden="true"></span>{/if}
</div>
  <div class="bedienung">
    <div role="group" aria-label="Ebenen">{#each EBENEN as [id, name] (id)}<label><input type="checkbox" bind:checked={zeigt[id]} />{name}</label>{/each}</div>
    <div role="group" aria-label="Ausschnitt"><Knopf aria-label="Vergrößern" onclick={() => (roh = naeher(blick, fenster, 1.4))}>+</Knopf><Knopf aria-label="Verkleinern" onclick={() => (roh = naeher(blick, fenster, 1 / 1.4))}>−</Knopf><Knopf onclick={() => (roh = { ...ANFANG })}>Ganze Karte</Knopf></div>
  </div>
</div>

<style>
  .landkarte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .fenster {
    position: relative;
    /* So hoch wie die Karte bei dieser Breite, aber nie höher als der Bildschirm. */
    aspect-ratio: var(--form);
    min-height: 16rem;
    max-height: min(74vh, 60rem);
    overflow: hidden;
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--karte-grund);
    touch-action: none;
    user-select: none;
    cursor: grab;
  }
  .fenster:active {
    cursor: grabbing;
  }
  .setzt,
  .setzt :is(.provinz, .ort, .pin) {
    cursor: crosshair;
  }
  .blatt,
  .blatt > svg,
  .grund {
    position: absolute;
  }
  .blatt > svg,
  .grund {
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .provinz {
    fill: var(--farbe);
    fill-opacity: 0.34;
    stroke: color-mix(in oklab, var(--farbe) 55%, var(--karte-schrift));
    stroke-width: 2px;
    cursor: pointer;
    outline: none;
  }
  .provinz:hover {
    fill-opacity: 0.46;
  }
  .provinz.gewaehlt,
  .provinz:focus-visible {
    fill-opacity: 0.52;
    stroke: var(--karte-schrift);
    stroke-width: 4px;
  }
  .provinz.verborgen {
    stroke-dasharray: 7 6;
    fill-opacity: 0.18;
  }
  .schrift {
    position: absolute;
    display: grid;
    place-items: center;
    transform: translate(-50%, -50%);
    pointer-events: none;
  }
  .schrift img {
    object-fit: contain;
    opacity: 0.4;
  }
  .frage {
    color: var(--karte-schrift);
    font-family: var(--k-schrift);
    line-height: 1;
    opacity: 0.4;
  }
  .provinzname,
  .name {
    color: var(--karte-schrift);
    /* Ein heller Saum hält jeden Namen lesbar, über jeder Farbe und jedem Wappen. */
    paint-order: stroke;
    -webkit-text-stroke: 4px var(--karte-saum);
    white-space: nowrap;
  }
  .provinzname {
    position: absolute;
    transform: translate(-50%, -50%);
    pointer-events: none;
    font-family: var(--k-schrift);
    font-size: calc(1.2rem * var(--mass));
  }
  .ort,
  .pin {
    position: absolute;
    padding: 0;
    border: 0;
    background: none;
    font-family: inherit;
    cursor: pointer;
    transform: translate(-50%, -50%);
  }
  .ort {
    display: grid;
    place-items: center;
    width: calc(2.6rem * var(--mass));
    height: calc(2.6rem * var(--mass));
  }
  .ort img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .punkt {
    width: 0.9rem;
    height: 0.9rem;
    border: 2px solid var(--karte-saum);
    border-radius: 50%;
    background: var(--karte-schrift);
  }
  .name {
    position: absolute;
    top: 100%;
    font-size: calc(0.85rem * var(--mass));
    font-weight: 600;
    line-height: 1.1;
  }
  .ort.gewaehlt,
  .ort:hover,
  .pin.gewaehlt,
  .pin:hover {
    z-index: 2;
  }
  .ort:focus-visible,
  .ort.gewaehlt,
  .pin:focus-visible,
  .pin.gewaehlt {
    outline: 3px solid var(--karte-schrift);
    outline-offset: 2px;
    border-radius: var(--ecke-1);
  }
  .pin {
    z-index: 1;
    display: grid;
    place-items: center;
    width: calc(3.2rem * var(--mass));
    height: calc(3.2rem * var(--mass));
    overflow: hidden;
    border: 3px solid var(--karte-saum);
    border-radius: 50%;
    background: var(--karte-schrift);
    color: var(--karte-saum);
    box-shadow: 0 1px 6px var(--karte-schrift);
  }
  .pin.gewaehlt,
  .pin:focus-visible {
    border-radius: 50%;
  }
  .pin img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .ort.verborgen,
  .pin.verborgen,
  .schrift.verborgen {
    opacity: 0.6;
  }
  .pin.verborgen {
    border-style: dashed;
  }
  .kreuz {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 1.6rem;
    height: 1.6rem;
    border: 2px solid var(--karte-schrift);
    outline: 2px solid var(--karte-saum);
    border-radius: 50%;
    transform: translate(-50%, -50%);
    pointer-events: none;
  }
  .bedienung {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .bedienung > div {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
    cursor: pointer;
  }
  .fehlt {
    padding: var(--abstand-4);
    color: var(--karte-schrift);
  }
</style>
