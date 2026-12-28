<script lang="ts">
  // Die Sternkarte einer Kampagne (0.6.12): ein Nachthimmel im Vollbild. Himmel,
  // Nebel und Berge ziehen verschieden schnell, die Sterne liegen davor. Spieler
  // sehen genau die Sterne, die der Kern ihnen schickt. Die Spielleitung legt
  // hier Sterne an, verschiebt und verbindet sie.
  import { onMount, untrack } from "svelte";
  import { klaenge } from "../../lib/klaenge.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import type { Werkzeug, Werkzeugzeile } from "../../lib/kern";
  import { SICHTNAMEN, entfache as entfacheStern, himmelFuer, karteFuerSpieler, kartenhoehe, neuEntfacht, sternlinien, sternschluessel, sternsicht, wuchs } from "../../lib/werkzeug";

  /** Womit die Spielleitung die Karte ändert. Fehlt es, ist die Karte nur zum Ansehen. */
  export interface Kartenwerk {
    lege: (z: Werkzeugzeile) => unknown;
    aendere: (id: string, neu: Partial<Werkzeugzeile>, was: string) => unknown;
    verbinde: (a: string, b: string) => unknown;
    nimm: (id: string) => unknown;
  }
  let { kampagne, werkzeug, werk, onschliessen }: { kampagne: string; werkzeug: Werkzeug; werk?: Kartenwerk; onschliessen: () => void } = $props();

  let wieSpieler = $state(false);
  const aendert = $derived(!!werk && !wieSpieler);
  // Beim Spieler ist die Karte schon vom Kern gefiltert: Ein zweites Filtern
  // hielte entfachte Sterne, die als Schemen reisen, für nicht entfacht.
  const w = $derived(werk && wieSpieler ? karteFuerSpieler(werkzeug) : werkzeug);
  const sterne = $derived(w.zeilen ?? []);
  const linien = $derived(sternlinien(w));
  /** Was die Spieler von jedem Stern sehen. Die Spielleitung sieht es als Hinweis. */
  const sicht = $derived(sternsicht(werkzeug));
  const hoch_ = $derived(kartenhoehe(w));
  const bilder = $derived(w.bilder ?? []);
  $effect(() => {
    kampagnen.hole(kampagne, w.bild);
    for (const b of bilder) {
      kampagnen.hole(kampagne, b.bild);
      kampagnen.hole(kampagne, b.hell);
    }
  });
  const bild = (name: string | undefined) => kampagnen.datei(kampagne, name);
  const eines = (art: string) => bild(bilder.find((b) => b.art === art)?.bild);
  const [SCHLAEFT, BRENNT] = [34, 46];
  /** Höhe durch Breite je Sternbild, sobald es geladen ist. */
  let verhaeltnis = $state<Record<string, number>>({});
  const miss = (id: string, i: HTMLImageElement) => (verhaeltnis[id] = i.naturalHeight / (i.naturalWidth || 1));
  /** Gruppen, deren Sternbild da ist: Es trägt den Weg von Stern zu Stern selbst. */
  const getragen = $derived(new Set(bilder.filter((b) => b.art === "sternbild" && b.gruppe && bild(b.bild)).map((b) => b.gruppe!)));

  // Im Sparmodus steht die Karte still: keine Fahrt, kein Ziehen der Ebenen, kein Leuchten.
  const still = typeof document !== "undefined" && (document.documentElement.dataset.bewegung === "aus" || !!globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches);

  // ---------- Blick ----------
  let breite = $state(1200);
  let hoehe = $state(800);
  /** Mitte des Blicks in Karteneinheiten (0 bis 1000) und Vergrößerung. */
  let blick = $state({ x: 500, y: 500, zoom: 1 });
  const himmel = $derived(bilder.some((b) => b.art === "himmel") ? himmelFuer(w, blick.y) : w.bild ? [{ bild: w.bild, deckt: 1 }] : []);
  const mass = $derived((Math.min(breite, hoehe) / 720) * blick.zoom);
  /** Waagerecht ist die Karte gestreckt: So hat jeder Ast seinen eigenen Platz, und die Sternbilder berühren sich nicht. */
  const STRECKUNG = 2.2;
  const massX = $derived(mass * STRECKUNG);
  const px = (x: number | undefined) => breite / 2 + ((x ?? 500) - blick.x) * massX;
  const py = (y: number | undefined) => hoehe / 2 + ((y ?? 500) - blick.y) * mass;
  /** Eine Ebene dahinter zieht langsamer: je tiefer, desto weniger. */
  /** Eine Ebene dahinter zieht langsamer: je tiefer, desto weniger. Sie ist
      rundum ein Achtel größer als das Fenster und wandert nie weiter als
      dieser Rand, und sie wird nur größer, nie kleiner: So füllt der Himmel
      bei jedem Zoom und an jeder Stelle das ganze Fenster. */
  const ebene = (tiefe: number) => (still ? "" : `translate(${((0.5 - blick.x / 1000) * breite * 0.22 * Math.min(1, tiefe * 2)).toFixed(1)}px, ${((0.5 - blick.y / hoch_) * hoehe * 0.22 * Math.min(1, tiefe * 2)).toFixed(1)}px) scale(${(1 + Math.max(0, blick.zoom - 1) * tiefe * 0.3).toFixed(3)})`);
  const grenze = (n: number, von: number, bis: number) => Math.min(bis, Math.max(von, n));
  const setze = (x: number, y: number, zoom: number) => (blick = { x: grenze(x, 0, 1000), y: grenze(y, 0, hoch_), zoom: grenze(zoom, 0.3, 3.2) });
  /** Ein Sternbild liegt genau unter seinen Sternen: Sie sitzen auf seiner Linie. */
  const hinten = (b: { x?: number; y?: number; breite?: number }) => `left: ${(breite / 2 + ((b.x ?? 500) - blick.x) * massX).toFixed(1)}px; top: ${(hoehe / 2 + ((b.y ?? hoch_ / 2) - blick.y) * mass).toFixed(1)}px; width: ${((b.breite || 400) * mass).toFixed(1)}px;`;

  let fahrt = 0;
  let faehrt = $state(false);
  /** Fährt weich zu einem Blick. Im Sparmodus springt die Karte. */
  function fahre(ziel: { x: number; y: number; zoom: number }, dauer: number, danach?: () => void) {
    cancelAnimationFrame(fahrt);
    if (still || dauer <= 0) {
      setze(ziel.x, ziel.y, ziel.zoom);
      faehrt = false;
      return void danach?.();
    }
    const von = { ...blick };
    const start = performance.now();
    faehrt = true;
    const schritt = (jetzt: number) => {
      const t = Math.min(1, (jetzt - start) / dauer);
      const e = 1 - Math.pow(1 - t, 3);
      setze(von.x + (ziel.x - von.x) * e, von.y + (ziel.y - von.y) * e, von.zoom + (ziel.zoom - von.zoom) * e);
      if (t < 1) fahrt = requestAnimationFrame(schritt);
      else {
        faehrt = false;
        danach?.();
      }
    };
    fahrt = requestAnimationFrame(schritt);
  }
  /** Der Blick auf alle Sterne dieser Ansicht, oder auf die ganze Karte, wenn es keine gibt. */
  function ganz(): { x: number; y: number; zoom: number } {
    const [xs, ys] = [sterne.map((z) => z.x ?? 500), sterne.map((z) => z.y ?? hoch_ / 2)];
    if (!xs.length) return { x: 500, y: hoch_ / 2, zoom: 1 };
    // Über dem höchsten Stern bleibt Platz für die Spitze seines Sternbilds und die Leiste, rechts für die Namen.
    const [links, rechts, oben, unten] = [Math.min(...xs) - 90, Math.max(...xs) + 130, Math.min(...ys) - 250, Math.max(...ys) + 100];
    const leiste = 70;
    const zoom = grenze(Math.min(breite / ((rechts - links) * STRECKUNG), (hoehe - leiste) / (unten - oben)) / (Math.min(breite, hoehe) / 720), 0.3, 1.4);
    return { x: (links + rechts) / 2, y: (oben + unten) / 2 - leiste / 2 / ((Math.min(breite, hoehe) / 720) * zoom), zoom };
  }
  /** Bricht eine laufende Fahrt ab und springt an ihr Ziel. */
  let ziel = { x: 500, y: 500, zoom: 1 };
  let nachFahrt: (() => void) | undefined;
  function ueberspringe() {
    if (!faehrt) return false;
    cancelAnimationFrame(fahrt);
    setze(ziel.x, ziel.y, ziel.zoom);
    faehrt = false;
    nachFahrt?.();
    nachFahrt = undefined;
    return true;
  }
  function fahreZu(z: { x: number; y: number; zoom: number }, dauer: number, danach?: () => void) {
    [ziel, nachFahrt] = [z, danach];
    fahre(z, dauer, () => ((nachFahrt = undefined), danach?.()));
  }

  // ---------- Entfachen: einmal je Stern ----------
  const merkname = $derived(`kaiserreich.sternkarte.${kampagne}.${werkzeug.id}`);
  let leuchtet = $state<string[]>([]);
  function gesehenes(): string[] {
    try {
      return JSON.parse(localStorage.getItem(merkname) ?? "[]");
    } catch {
      return [];
    }
  }
  /** Neu entfachte Sterne, zu denen das Sternbild erst nach der Fahrt hinaufwächst. */
  let wartend = $state<string[]>(untrack(() => (werk ? [] : neuEntfacht(w, new Set(gesehenes())).map((z) => z.id))));
  function entfache() {
    wartend = [];
    if (werk) return;
    const gesehen = gesehenes();
    const neu = neuEntfacht(w, new Set(gesehen));
    if (!neu.length) return;
    leuchtet = neu.map((z) => z.id);
    klaenge.spiele("entfachen");
    hell = [...new Set(neu.map((z) => z.gruppe ?? ""))];
    try {
      localStorage.setItem(merkname, JSON.stringify([...new Set([...gesehen, ...neu.map(sternschluessel)])].slice(-500)));
    } catch {
      // Ohne Speicher leuchtet es beim nächsten Öffnen noch einmal.
    }
    if (!still) setTimeout(() => ([leuchtet, hell] = [[], []]), 6000);
  }
  /** Sternbilder, die gerade heller aufleuchten, weil in ihnen ein Stern entfacht wurde. */
  let hell = $state<string[]>([]);
  // Einmal beim Öffnen. Ein $effect finge die Fahrt bei jedem Bild von vorn an.
  onMount(() => {
    const z = ganz();
    klaenge.spiele("karte");
    if (!still) setze(z.x, Math.min(hoch_, z.y + 260), z.zoom * 0.6);
    fahreZu(z, 2600, entfache);
    return () => cancelAnimationFrame(fahrt);
  });

  // Der Klangteppich liegt nur, solange die Karte offen und zu sehen ist.
  let sichtbar = $state(true);
  $effect(() => (sichtbar && klaenge.teppich && klaenge.laut > 0 ? klaenge.legeTeppich() : undefined));

  // ---------- Bedienen ----------
  let offen = $state<string | null>(null);
  const gewaehlt = $derived(sterne.find((z) => z.id === offen));
  // Ein Klang, sobald ein Stern gewählt ist, nicht beim Schließen.
  $effect(() => {
    if (offen) klaenge.spiele("stern");
  });
  let verbindet = $state(false);
  let zieht: { id: string | null; x: number; y: number; bx: number; by: number; weit: boolean } | null = null;
  let verschoben = $state<{ id: string; x: number; y: number } | null>(null);
  const ort = (z: Werkzeugzeile) => (verschoben?.id === z.id ? verschoben : { x: z.x ?? 500, y: z.y ?? hoch_ / 2 });
  /** Ein Schemen ist stumm: Spieler können ihn nicht öffnen. */
  const stumm = (z: Werkzeugzeile) => z.status === "schemen";

  function waehle(z: Werkzeugzeile) {
    if (aendert && verbindet && offen && offen !== z.id) {
      void werk!.verbinde(offen, z.id);
      verbindet = false;
      return;
    }
    if (stumm(z)) return;
    offen = z.id;
    fahreZu({ x: z.x ?? 500, y: z.y ?? hoch_ / 2, zoom: Math.max(blick.zoom, 1.7) }, 650);
  }
  function runter(e: PointerEvent, id: string | null) {
    if (ueberspringe()) return;
    if (e.button !== 0) return;
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    zieht = { id: aendert ? id : null, x: e.clientX, y: e.clientY, bx: blick.x, by: blick.y, weit: false };
    if (id) e.stopPropagation();
  }
  function bewegt(e: PointerEvent) {
    if (!zieht) return;
    const [dx, dy] = [e.clientX - zieht.x, e.clientY - zieht.y];
    if (Math.abs(dx) + Math.abs(dy) > 5) zieht.weit = true;
    if (!zieht.weit) return;
    if (zieht.id) {
      const z = sterne.find((s) => s.id === zieht!.id);
      if (z) verschoben = { id: z.id, x: grenze(Math.round((z.x ?? 500) + dx / massX), 0, 1000), y: grenze(Math.round((z.y ?? hoch_ / 2) + dy / mass), 0, hoch_) };
    } else setze(zieht.bx - dx / massX, zieht.by - dy / mass, blick.zoom);
  }
  function hoch(e: PointerEvent, z: Werkzeugzeile | null) {
    const war = zieht;
    zieht = null;
    if (!war) return;
    if (z) e.stopPropagation();
    if (war.id && verschoben) {
      const { id, x, y } = verschoben;
      verschoben = null;
      return void werk!.aendere(id, { x, y }, "Stern verschoben");
    }
    if (!war.weit && z) waehle(z);
    else if (!war.weit && !z) [offen, verbindet] = [null, false];
  }
  function rad(e: WheelEvent) {
    e.preventDefault();
    ueberspringe();
    setze(blick.x, blick.y, blick.zoom * (e.deltaY < 0 ? 1.12 : 1 / 1.12));
  }
  function taste(e: KeyboardEvent) {
    if ((e.target as HTMLElement | null)?.closest?.("input, textarea, select")) return;
    if (ueberspringe()) return void e.preventDefault();
    const weg = 60 / blick.zoom;
    const tu: Record<string, () => void> = {
      Escape: () => (offen ? ([offen, verbindet] = [null, false]) : onschliessen()),
      ArrowLeft: () => setze(blick.x - weg, blick.y, blick.zoom),
      ArrowRight: () => setze(blick.x + weg, blick.y, blick.zoom),
      ArrowUp: () => setze(blick.x, blick.y - weg, blick.zoom),
      ArrowDown: () => setze(blick.x, blick.y + weg, blick.zoom),
      "+": () => setze(blick.x, blick.y, blick.zoom * 1.2),
      "-": () => setze(blick.x, blick.y, blick.zoom / 1.2),
      "0": () => fahreZu(ganz(), 500),
    };
    if (tu[e.key]) {
      e.preventDefault();
      tu[e.key]();
    }
  }
  /** Ein Doppelklick auf den leeren Himmel legt dort einen Stern an. */
  function doppelt(e: MouseEvent) {
    if (!aendert || (e.target as Element | null)?.closest?.(".stern")) return;
    const z: Werkzeugzeile = { id: neueZeile(), name: "", x: grenze(Math.round(blick.x + (e.clientX - breite / 2) / massX), 0, 1000), y: grenze(Math.round(blick.y + (e.clientY - hoehe / 2) / mass), 0, hoch_) };
    void werk!.lege(z);
    offen = z.id;
  }
  const GABE = "Was der Stern schenkt";
  const gabe = (z: Werkzeugzeile) => z.felder?.find((f) => f.id === GABE)?.wert ?? "";
  const setzeGabe = (z: Werkzeugzeile, wert: string) => werk!.aendere(z.id, { felder: [...(z.felder ?? []).filter((f) => f.id !== GABE), ...(wert.trim() ? [{ id: GABE, wert }] : [])] }, "Text geändert");
</script>

<svelte:window onkeydown={taste} />
<svelte:document onvisibilitychange={() => (sichtbar = !document.hidden)} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="karte" class:still role="application" tabindex="-1" aria-label={w.name || "Sternkarte"} bind:clientWidth={breite} bind:clientHeight={hoehe} onpointerdown={(e) => runter(e, null)} onpointermove={bewegt} onpointerup={(e) => hoch(e, null)} onpointercancel={() => (zieht = null)} onwheel={rad} ondblclick={doppelt}>
  {#each himmel as h, i (h.bild)}
    {#if bild(h.bild)}<img class="ebene" src={bild(h.bild)} alt="" draggable="false" style:opacity={h.deckt} style:transform={ebene(0.12 + 0.02 * i)} />{/if}
  {/each}
  {#if eines("nebel")}<img class="ebene nebel" class:hell={hell.length > 0} src={eines("nebel")} alt="" draggable="false" style:transform={ebene(0.4)} />{/if}
  {#each bilder.filter((b) => b.art === "sternbild") as b (b.id)}
    {#if bild(b.bild)}
      {@const hinauf = `${hinten(b)} --wuchs: ${wuchs(w, b, verhaeltnis[b.id] ?? 0, wartend)}%;`}
      <img class="sternbild" class:endet={!aendert} src={bild(b.bild)} alt="" draggable="false" style={aendert ? hinten(b) : `${hinten(b)} --wuchs: ${wuchs(w, b, verhaeltnis[b.id] ?? 0, [], true)}%;`} onload={(e) => miss(b.id, e.currentTarget as HTMLImageElement)} />
      <img class="sternbild waechst" src={bild(b.bild)} alt="" draggable="false" style={hinauf} />
      {#if hell.includes(b.gruppe ?? "")}<img class="sternbild waechst auf" src={bild(b.hell) ?? bild(b.bild)} alt="" draggable="false" style={hinauf} />{/if}
    {/if}
  {/each}

  <!-- Vor den Sternbildern, aber hinter den Sternen: So bleibt jeder Name lesbar. -->
  {#if eines("berge")}<img class="berge" src={eines("berge")} alt="" draggable="false" />{/if}

  <svg class="sterne" width={breite} height={hoehe} aria-hidden={faehrt}>
    <defs>
      <!-- Ein weicher Schein ohne Kante statt einer Scheibe. -->
      <radialGradient id="sternschein"><stop offset="0" class="schein innen" /><stop offset="0.55" class="schein mitte" /><stop offset="1" class="schein aussen" /></radialGradient>
      <radialGradient id="sternfeuer"><stop offset="0" class="feuer innen" /><stop offset="0.55" class="feuer mitte" /><stop offset="1" class="feuer aussen" /></radialGradient>
    </defs>
    {#each linien as l (l.von.id + "|" + l.zu.id)}
      {@const [a, b] = [ort(l.von), ort(l.zu)]}
      {#if aendert || !l.von.gruppe || l.von.gruppe !== l.zu.gruppe || !getragen.has(l.von.gruppe)}
      <line class:an={l.von.status === "erfuellt" && l.zu.status === "erfuellt"} class:licht={leuchtet.includes(l.zu.id)} pathLength="1" x1={px(a.x)} y1={py(a.y)} x2={px(b.x)} y2={py(b.y)} />
      {/if}
    {/each}
    {#each sterne as z (z.id)}
      {@const o = ort(z)}
      {@const an = z.status === "erfuellt"}
      {@const sprite = eines(an ? "stern_an" : "stern")}
      {@const gross = an ? BRENNT : SCHLAEFT}
      <g
        class="stern"
        class:an
        class:schemen={stumm(z) || (aendert && sicht.get(z.id) === "schemen")}
        class:fehlt={aendert && sicht.get(z.id) === "fehlt"}
        class:gewaehlt={offen === z.id}
        class:neu={leuchtet.includes(z.id)}
        transform={`translate(${px(o.x).toFixed(1)} ${py(o.y).toFixed(1)})`}
        role="button"
        tabindex={stumm(z) ? -1 : 0}
        aria-disabled={stumm(z)}
        aria-label={stumm(z) ? "Ein Schemen, noch stumm" : `${z.name || "Stern ohne Namen"}${z.gruppe ? `, ${z.gruppe}` : ""}${an ? ", entfacht" : ""}${aendert ? `, ${SICHTNAMEN[sicht.get(z.id) ?? "fehlt"]}` : ""}`}
        onpointerdown={(e) => runter(e, z.id)}
        onpointerup={(e) => hoch(e, z)}
        onkeydown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), e.stopPropagation(), waehle(z))}
      >
        <circle class="hof" r={an ? 34 : 22} fill={an ? "url(#sternfeuer)" : "url(#sternschein)"} />
        {#if sprite && !stumm(z)}
          <image href={sprite} x={-gross / 2} y={-gross / 2} width={gross} height={gross} />
        {:else}
          <circle class="kern" r={an ? 5 : 3.2} />
        {/if}
        {#if !stumm(z)}<text class:daneben={getragen.has(z.gruppe ?? "")} x={getragen.has(z.gruppe ?? "") ? (sprite ? gross / 2 : 12) + 4 : 0} y={getragen.has(z.gruppe ?? "") ? 5 : (sprite ? gross / 2 : 12) + 16}>{z.name || (aendert ? "Ohne Namen" : "")}</text>{/if}
      </g>
    {/each}
  </svg>

  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
  <div class="leiste" onpointerdown={(e) => e.stopPropagation()} ondblclick={(e) => e.stopPropagation()} role="presentation">
    <strong>{w.name || "Sternkarte"}</strong>
    {#if werk}<Schalter beschriftung="Wie der Spieler sie sieht" bind:an={() => wieSpieler, (an) => ([wieSpieler, offen, verbindet] = [an, null, false])} />{/if}
    <span class="hilfe">{faehrt ? "Taste oder Klick überspringt die Fahrt." : aendert ? "Doppelklick legt einen Stern an. Ziehen verschiebt ihn." : "Ziehen, Mausrad und Pfeiltasten bewegen den Himmel."}</span>
    <Knopf art="still" onclick={() => fahreZu(ganz(), 500)}>Alle Sterne</Knopf>
    <Knopf onclick={onschliessen}>Schließen</Knopf>
  </div>

  {#if leuchtet.length && still}
    <p class="meldung" role="status">Neu entfacht: {sterne.filter((z) => leuchtet.includes(z.id)).map((z) => z.name || "ein Stern").join(", ")}.</p>
  {/if}

  {#if gewaehlt}{@render tafel(gewaehlt)}{/if}
</div>

{#snippet tafel(gewaehlt: Werkzeugzeile)}
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
    <div class="tafel" role="group" aria-label={gewaehlt.name || "Stern"} onpointerdown={(e) => e.stopPropagation()} ondblclick={(e) => e.stopPropagation()} onwheel={(e) => e.stopPropagation()}>
      {#if aendert}
        <Textfeld beschriftung="Name des Sterns" bind:wert={() => gewaehlt.name ?? "", (v) => void werk!.aendere(gewaehlt.id, { name: v }, "Stern umbenannt")} maxlength={120} />
        <Textfeld beschriftung="Gruppe, etwa der Ast oder das Sternbild" bind:wert={() => gewaehlt.gruppe ?? "", (v) => void werk!.aendere(gewaehlt.id, { gruppe: v }, "Gruppe geändert")} maxlength={80} />
        <p class="leise">{SICHTNAMEN[sicht.get(gewaehlt.id) ?? "fehlt"]}. Das folgt aus seinen Voraussetzungen: Lesbar ist ein Stern, sobald alle entfacht sind, ein Schemen, sobald eine davon lesbar ist.</p>
        <label class="lang"><span>Was zu erfüllen ist</span><textarea rows="3" value={gewaehlt.text ?? ""} onchange={(e) => void werk!.aendere(gewaehlt.id, { text: e.currentTarget.value }, "Text geändert")}></textarea></label>
        <label class="lang"><span>{GABE}</span><textarea rows="3" value={gabe(gewaehlt)} onchange={(e) => void setzeGabe(gewaehlt, e.currentTarget.value)}></textarea></label>
        <label class="lang"><span>Weisheit, für Spieler erst nach dem Entfachen</span><textarea rows="3" value={gewaehlt.spaeter ?? ""} onchange={(e) => void werk!.aendere(gewaehlt.id, { spaeter: e.currentTarget.value }, "Text geändert")}></textarea></label>
        <div class="knoepfe">
          {#if gewaehlt.status === "erfuellt"}
            <Knopf onclick={() => werk!.aendere(gewaehlt.id, entfacheStern(false, 0), "Entfachen zurückgenommen")}>Entfachen zurücknehmen</Knopf>
          {:else}
            <Knopf art="haupt" onclick={() => (klaenge.spiele("entfachen"), werk!.aendere(gewaehlt.id, entfacheStern(true, Date.now()), "Stern entfacht"))}>Entfachen</Knopf>
          {/if}
          <Knopf art={verbindet ? "haupt" : undefined} onclick={() => (verbindet = !verbindet)}>{verbindet ? "Jetzt den Stern anklicken, den dieser voraussetzt" : "Voraussetzung wählen oder lösen …"}</Knopf>
        </div>
        <Schalter beschriftung="Nur für mich: Spieler sehen ihn nie" bind:an={() => !!gewaehlt.verdeckt, (an) => void werk!.aendere(gewaehlt.id, { verdeckt: an }, an ? "Stern verborgen" : "Stern nicht mehr verborgen")} />
        <div class="knoepfe">
          <Knopf art="gefahr" onclick={() => (void werk!.nimm(gewaehlt.id), (offen = null))}>Stern löschen</Knopf>
          <Knopf art="still" onclick={() => ([offen, verbindet] = [null, false])}>Fertig</Knopf>
        </div>
      {:else}
        <h3>{gewaehlt.name || "Stern ohne Namen"}</h3>
        {#if gewaehlt.gruppe}<p class="leise">{gewaehlt.gruppe}</p>{/if}
        <p class="leise">{gewaehlt.status === "erfuellt" ? "Entfacht" : "Noch nicht entfacht"}</p>
        {#if gewaehlt.text}<h4>Was zu erfüllen ist</h4><p>{gewaehlt.text}</p>{/if}
        {#each gewaehlt.felder ?? [] as f (f.id)}<h4>{f.id}</h4><p>{f.wert}</p>{/each}
        {#if gewaehlt.spaeter}<h4>Weisheit</h4><p>{gewaehlt.spaeter}</p>{/if}
        <div class="knoepfe"><Knopf art="still" onclick={() => (offen = null)}>Zurück zum Himmel</Knopf></div>
      {/if}
    </div>
{/snippet}

<style>
  .karte {
    position: fixed;
    /* Unter dem Band der Testversion, sonst verdeckte es die Leiste. */
    inset: var(--testband) 0 0 0;
    z-index: 400;
    overflow: hidden;
    background: var(--stern-grund);
    color: var(--stern);
    touch-action: none;
    user-select: none;
    cursor: grab;
  }
  .ebene {
    position: absolute;
    inset: -12.5%;
    width: 125%;
    height: 125%;
    object-fit: cover;
    pointer-events: none;
    will-change: transform;
  }
  .still .ebene {
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .nebel {
    opacity: 0.5;
    transition: opacity 1.2s ease;
  }
  /* Der Nebel treibt langsam. Im Sparmodus steht er still. */
  .karte:not(.still) .nebel {
    animation: treibt 90s ease-in-out infinite alternate;
  }
  .nebel.hell {
    opacity: 0.7;
  }
  .sternbild {
    position: absolute;
    transform: translate(-50%, -50%);
    opacity: 0.13;
    pointer-events: none;
  }
  /* Was ein Spieler noch nicht lesen kann, sieht er auch blass nicht. */
  .sternbild.endet {
    mask-image: linear-gradient(to top, black calc(var(--wuchs) * 1.12 - 6%), transparent calc(var(--wuchs) * 1.12));
  }
  /* Bis zum höchsten entfachten Stern leuchtet es, darüber verliert es sich im Dunkeln. */
  .sternbild.waechst {
    opacity: 0.85;
    mask-image: linear-gradient(to top, black calc(var(--wuchs) * 1.12 - 6%), transparent calc(var(--wuchs) * 1.12));
    transition: --wuchs 3.2s ease-in-out;
  }
  .still .sternbild.waechst {
    transition: none;
  }
  .sternbild.auf {
    opacity: 0;
    mix-blend-mode: screen;
    animation: flammt 5s ease-in-out both;
  }
  .berge {
    position: absolute;
    left: 0;
    bottom: 0;
    width: 100%;
    translate: 0 38%;
    pointer-events: none;
  }
  .sterne {
    position: absolute;
    inset: 0;
  }
  line {
    stroke: var(--stern-linie);
    stroke-width: 1.2;
    stroke-dasharray: 0.012 0.012;
  }
  line.an {
    stroke: var(--stern-feuer);
    stroke-dasharray: none;
    stroke-width: 1.6;
  }
  line.licht {
    stroke: var(--stern-feuer);
    stroke-dasharray: 1;
    stroke-width: 2.4;
    animation: zieht 2.4s ease-out both;
  }
  .stern {
    cursor: pointer;
    outline: none;
  }
  .schein {
    stop-color: var(--stern);
  }
  .feuer {
    stop-color: var(--stern-feuer);
  }
  .innen {
    stop-opacity: 0.55;
  }
  .mitte {
    stop-opacity: 0.16;
  }
  .aussen {
    stop-opacity: 0;
  }
  .hof {
    opacity: 0.45;
    transition: opacity 0.2s ease;
  }
  .kern {
    fill: var(--stern);
  }
  .stern.an .kern {
    fill: var(--stern-feuer);
  }
  .stern.an .hof {
    opacity: 0.8;
  }
  .stern.schemen {
    opacity: 0.45;
  }
  .stern.schemen[aria-disabled="true"] {
    cursor: grab;
  }
  .stern.fehlt {
    opacity: 0.6;
  }
  .stern.fehlt .hof {
    fill: none;
    stroke: var(--stern);
    stroke-dasharray: 2 3;
    opacity: 0.7;
  }
  .stern:hover .hof,
  .stern:focus-visible .hof,
  .stern.gewaehlt .hof {
    opacity: 1;
  }
  .stern:focus-visible .kern {
    stroke: var(--stern);
    stroke-width: 2;
  }
  .stern.neu .hof {
    animation: glimmt 1.6s ease-in-out 3;
  }
  text {
    fill: var(--stern);
    font-size: var(--text-klein);
    text-anchor: middle;
    /* Ein dunkler Saum hält jeden Namen lesbar, auch über hellem Nebel. */
    paint-order: stroke;
    stroke: var(--stern-schatten);
    stroke-width: 4px;
    stroke-linejoin: round;
    pointer-events: none;
  }
  .leiste,
  .tafel,
  .meldung {
    position: absolute;
    background: var(--stern-schatten);
    color: var(--stern);
    border: var(--rahmen) solid var(--stern-linie);
    border-radius: var(--ecke-1);
    cursor: default;
    user-select: text;
  }
  .leiste {
    top: var(--abstand-3);
    left: var(--abstand-3);
    right: var(--abstand-3);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
    padding: var(--abstand-2) var(--abstand-3);
  }
  .hilfe {
    flex: 1;
    font-size: var(--text-klein);
    opacity: 0.8;
  }
  .meldung {
    left: var(--abstand-3);
    bottom: var(--abstand-3);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
  }
  .tafel {
    right: var(--abstand-3);
    bottom: var(--abstand-3);
    width: min(26rem, calc(100% - 2 * var(--abstand-3)));
    max-height: 70%;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-4);
  }
  .tafel h4 {
    margin: 0;
    font-size: var(--text-klein);
    opacity: 0.75;
  }
  .tafel h3,
  .tafel p {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .leise {
    opacity: 0.75;
    font-size: var(--text-klein);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .lang {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
  }
  .lang textarea {
    font: inherit;
    color: var(--text);
    background: var(--flaeche-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-2);
    resize: vertical;
  }
  text.daneben {
    text-anchor: start;
  }
  @property --wuchs {
    syntax: "<percentage>";
    inherits: false;
    initial-value: 0%;
  }
  @keyframes treibt {
    from {
      translate: -2.5% -1%;
    }
    to {
      translate: 2.5% 1.5%;
    }
  }
  @keyframes zieht {
    from {
      stroke-dashoffset: 1;
    }
    to {
      stroke-dashoffset: 0;
    }
  }
  @keyframes flammt {
    30%,
    60% {
      opacity: 0.9;
    }
  }
  @keyframes glimmt {
    50% {
      opacity: 0.95;
    }
  }
</style>
