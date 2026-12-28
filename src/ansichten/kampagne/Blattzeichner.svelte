<script lang="ts">
  // Zeichnen und Schreiben direkt auf einem Blatt im Kampagnenordner (0.6.17).
  // Alles steht am Bogen des Spielers. Die Spielleitung sieht es und ändert
  // nichts, andere Spieler sehen es nicht. Das Bild selbst bleibt, wie es ist.
  import { onDestroy, tick } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { alsText, alsZeile, FARBEN, farbe as gueltig, FARBNAMEN, TINTE, leseStriche, NOTIZ_VOLL, radiere, weg, type Strich } from "../../lib/blatt";
  import { fehlertext, ladeBlatt, speichereBlatt, type Blattnotiz } from "../../lib/kern";

  let { kampagne, datei, src, alt, zoom }: { kampagne: string; datei: string; src: string; alt: string; zoom: number } = $props();
  type Werkzeug = "" | "stift" | "text" | "radierer";
  let werkzeug = $state<Werkzeug>("");
  let farbe = $state<string>("schwarz");
  let dicke = $state(18);
  let bogen = $state("");
  let notizen = $state.raw<Blattnotiz[]>([]);
  let von = $state.raw<Record<string, string>>({});
  let wessen = $state("");
  let geladen = $state(false);
  let fehler = $state<string | null>(null);
  let hoehe = $state(10_000);
  let strich = $state.raw<Strich | null>(null);
  let offenerText = $state<string | null>(null);
  const namen = $derived([...new Set(Object.values(von))].sort((a, b) => a.localeCompare(b, "de")));
  const gezeigt = $derived(wessen ? notizen.filter((n) => von[n.id] === wessen) : notizen);
  const striche = $derived(gezeigt.flatMap((n) => leseStriche(n.striche).map((s, i) => ({ ...s, id: `${n.id}/${i}`, d: weg(s.punkte) }))));
  const texte = $derived(gezeigt.filter((n) => n.text || n.id === offenerText));

  // Je Blatt einmal: Der Zeichner entsteht für jedes Blatt neu.
  const [ort_k, ort_d] = (() => [kampagne, datei])();
  ladeBlatt(ort_k, ort_d).then(
    (s) => ([bogen, notizen, von, geladen] = [s.bogen, s.notizen, Object.fromEntries(Object.entries(s.von).map(([id, n]) => [id, n || "Ohne Namen"])), true]),
    (e) => (fehler = fehlertext(e)),
  );

  const miss = (e: Event) => {
    const b = e.currentTarget as HTMLImageElement;
    hoehe = Math.round((b.naturalHeight / (b.naturalWidth || 1)) * 10_000) || 10_000;
  };

  // ---------- Speichern ----------
  /** Was noch nicht gespeichert ist: Kennungen, die neu oder geändert sind oder fehlen. */
  let offen = new Set<string>();
  let wartet = $state(false);
  let uhr: ReturnType<typeof setTimeout> | undefined;
  let laeuft: Promise<void> | null = null;
  function merke(ids: string[]) {
    ids.forEach((id) => offen.add(id));
    wartet = true;
    clearTimeout(uhr);
    uhr = setTimeout(() => void sichere(), 700);
  }
  async function sichere(): Promise<void> {
    clearTimeout(uhr);
    if (laeuft) await laeuft;
    if (!offen.size || !bogen) return;
    const ids = offen;
    offen = new Set();
    const leer = (n: Blattnotiz) => !n.striche && !n.text;
    const setze = notizen.filter((n) => ids.has(n.id) && !leer(n));
    laeuft = speichereBlatt(bogen, `${ort_k}/${ort_d}`, setze, [...ids].filter((id) => !setze.some((n) => n.id === id)))
      .then(
        () => (fehler = null),
        (e) => {
          ids.forEach((id) => offen.add(id));
          fehler = fehlertext(e);
        },
      )
      .then(() => {
        wartet = offen.size > 0;
        laeuft = null;
      });
    await laeuft;
  }
  onDestroy(() => void sichere());

  // ---------- Rückgängig ----------
  let schritte = $state.raw<Blattnotiz[][]>([]);
  function aendere(neu: Blattnotiz[], ids: string[]) {
    schritte = [...schritte.slice(-49), notizen];
    notizen = neu;
    merke(ids);
  }
  function zurueck() {
    const vorher = schritte.at(-1);
    if (!vorher) return;
    const alle = new Set([...vorher, ...notizen].map((n) => n.id));
    const anders = [...alle].filter((id) => vorher.find((n) => n.id === id) !== notizen.find((n) => n.id === id));
    [notizen, schritte, offenerText] = [vorher, schritte.slice(0, -1), null];
    merke(anders);
  }

  // ---------- Zeichnen ----------
  let flaeche: HTMLElement;
  /** In dieses Stück schreibt der Stift, solange das Fenster offen ist. */
  let stueck = "";
  const ort = (e: { clientX: number; clientY: number }): [number, number] => {
    const r = flaeche.getBoundingClientRect();
    return [Math.round(((e.clientX - r.left) / r.width) * 10_000), Math.round(((e.clientY - r.top) / r.width) * 10_000)];
  };
  let radiert: string[] | null = null;
  function radiereBei(p: [number, number]) {
    const neu = radiere(notizen, ...p);
    if (!neu.length) return;
    if (!radiert!.length) schritte = [...schritte.slice(-49), notizen];
    notizen = notizen.map((n) => neu.find((x) => x.id === n.id) ?? n);
    radiert!.push(...neu.map((n) => n.id));
  }
  function ab(e: PointerEvent) {
    if (!werkzeug || e.button !== 0 || !e.isPrimary) return;
    if (werkzeug === "text") return;
    e.preventDefault();
    flaeche.setPointerCapture?.(e.pointerId);
    if (werkzeug === "radierer") {
      radiert = [];
      radiereBei(ort(e));
    } else strich = { farbe, dicke, punkte: [ort(e)] };
  }
  function zieht(e: PointerEvent) {
    if (radiert) return radiereBei(ort(e));
    if (!strich) return;
    const punkte = [...strich.punkte];
    for (const x of e.getCoalescedEvents?.().length ? e.getCoalescedEvents() : [e]) {
      const p = ort(x);
      const l = punkte[punkte.length - 1];
      if (Math.hypot(p[0] - l[0], p[1] - l[1]) >= 14) punkte.push(p);
    }
    strich = { ...strich, punkte };
  }
  function auf() {
    if (radiert) {
      if (radiert.length) merke(radiert);
      radiert = null;
    }
    if (!strich) return;
    const fertig = strich;
    strich = null;
    const da = notizen.find((n) => n.id === stueck);
    if (da && (da.striche?.length ?? 0) < NOTIZ_VOLL) aendere(notizen.map((n) => (n === da ? { ...n, striche: [n.striche, alsZeile(fertig)].filter(Boolean).join("\n") } : n)), [da.id]);
    else {
      stueck = neueZeile();
      aendere([...notizen, { id: stueck, striche: alsText([fertig]) }], [stueck]);
    }
  }

  // ---------- Schreiben ----------
  async function schreibe(e: MouseEvent) {
    if (werkzeug !== "text" || (e.target as HTMLElement).closest("textarea, .zettel")) return;
    const [x, y] = ort(e);
    const id = neueZeile();
    notizen = [...notizen, { id, text: "", x, y, farbe }];
    offenerText = id;
    await tick();
    flaeche.querySelector("textarea")?.focus();
  }
  async function oeffne(id: string) {
    if (werkzeug === "radierer") return aendere(notizen.filter((n) => n.id !== id), [id]);
    if (werkzeug !== "text") return;
    offenerText = id;
    await tick();
    flaeche.querySelector("textarea")?.focus();
  }
  function schreibeFest(n: Blattnotiz, text: string) {
    offenerText = null;
    const neu = text.trim().slice(0, 4000);
    if (neu === (n.text ?? "")) return void (neu || (notizen = notizen.filter((x) => x.id !== n.id)));
    aendere(neu ? notizen.map((x) => (x.id === n.id ? { ...x, text: neu } : x)) : notizen.filter((x) => x.id !== n.id), [n.id]);
  }
  const WERKZEUGE: [Werkzeug, string][] = [["", "Ansehen"], ["stift", "Stift"], ["text", "Schreiben"], ["radierer", "Radierer"]];
</script>

{#if fehler}<Hinweis art="fehler">{fehler}{#if wartet} <Knopf art="still" onclick={() => void sichere()}>Nochmal speichern</Knopf>{/if}</Hinweis>{/if}
{#if bogen}
  <div class="leiste" role="toolbar" aria-label="Auf dem Blatt zeichnen">
    {#each WERKZEUGE as [w, name] (w)}<button type="button" class="wahl" aria-pressed={werkzeug === w} onclick={() => (werkzeug = w)}>{name}</button>{/each}
    {#if werkzeug === "stift" || werkzeug === "text"}
      <span class="trenner"></span>
      {#each FARBEN as f (f)}<button type="button" class="farbe" style:--tinte={TINTE[f]} aria-pressed={farbe === f} aria-label={FARBNAMEN[f]} title={FARBNAMEN[f]} onclick={() => (farbe = f)}></button>{/each}
    {/if}
    {#if werkzeug === "stift"}
      <Auswahl nebenbei beschriftung="Dicke" bind:wert={() => String(dicke), (v) => (dicke = +v)} moeglichkeiten={[{ wert: "10", anzeige: "fein" }, { wert: "18", anzeige: "mittel" }, { wert: "45", anzeige: "dick" }]} />
    {/if}
    <Knopf art="still" disabled={!schritte.length} onclick={zurueck}>Rückgängig</Knopf>
    <span class="leise" role="status">{wartet ? "Wird gespeichert …" : "Gespeichert. Nur du und deine Spielleitung sehen es."}</span>
  </div>
{:else if namen.length}
  <Auswahl nebenbei beschriftung="Notizen von" bind:wert={wessen} moeglichkeiten={[{ wert: "", anzeige: "allen" }, ...namen.map((n) => ({ wert: n, anzeige: n }))]} />
{:else if geladen}<p class="leise">Auf dieses Blatt schreiben Spieler mit einem Platz in der Kampagne. Noch hat niemand etwas darauf gezeichnet.</p>{/if}

<div class="lupe">
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="blatt {werkzeug}" bind:this={flaeche} style:width={`${zoom * 100}%`} onpointerdown={ab} onpointermove={zieht} onpointerup={auf} onpointercancel={auf} onclick={schreibe}>
    <img {src} {alt} draggable="false" onload={miss} />
    <svg viewBox={`0 0 10000 ${hoehe}`} aria-hidden="true">
      {#each striche as s (s.id)}<path d={s.d} style:stroke={TINTE[s.farbe]} stroke-width={s.dicke} />{/each}
      {#if strich}<path d={weg(strich.punkte)} style:stroke={TINTE[strich.farbe]} stroke-width={strich.dicke} />{/if}
    </svg>
    {#each texte as n (n.id)}
      <div class="zettel" style:left={`${(n.x ?? 0) / 100}%`} style:top={`${((n.y ?? 0) / hoehe) * 100}%`} style:color={TINTE[gueltig(n.farbe)]}>
        {#if n.id === offenerText}
          <textarea rows="2" aria-label="Text auf dem Blatt" value={n.text ?? ""} onblur={(e) => schreibeFest(n, e.currentTarget.value)} onkeydown={(e) => { e.stopPropagation(); if (e.key === "Escape") { e.preventDefault(); e.currentTarget.blur(); } }}></textarea>
        {:else if bogen && werkzeug}<button type="button" onclick={() => void oeffne(n.id)}>{n.text}</button>
        {:else}<span title={von[n.id]}>{n.text}</span>{/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .leiste {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
  }
  .wahl {
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .wahl[aria-pressed="true"] {
    border-color: var(--akzent);
    background: var(--flaeche-2);
    font-weight: 600;
  }
  .trenner {
    width: var(--abstand-2);
  }
  .farbe {
    width: 1.8rem;
    height: 1.8rem;
    border: 3px solid var(--flaeche-1);
    border-radius: 50%;
    background: var(--tinte);
    outline: var(--rahmen) solid var(--rand);
    cursor: pointer;
  }
  .farbe[aria-pressed="true"] {
    outline: 3px solid var(--akzent);
  }
  .leise {
    margin: 0;
    color: var(--text-leise);
  }
  .lupe {
    overflow: auto;
    max-height: 75vh;
  }
  .blatt {
    container-type: inline-size;
    position: relative;
  }
  .stift,
  .radierer {
    touch-action: none;
    cursor: crosshair;
  }
  .text {
    cursor: text;
  }
  img {
    display: block;
    width: 100%;
    user-select: none;
  }
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  path {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .zettel {
    position: absolute;
    max-width: 60%;
    font-family: var(--schrift-titel);
    font-size: 1.7cqw;
    line-height: 1.25;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .zettel button {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    white-space: inherit;
    cursor: inherit;
  }
  .zettel textarea {
    width: 30cqw;
    min-width: 10rem;
    border: 1px dashed currentColor;
    background: var(--blatt-schein);
    color: inherit;
    font: inherit;
  }
</style>
