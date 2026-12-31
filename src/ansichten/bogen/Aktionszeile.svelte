<script lang="ts">
  // Eine Zeile im Kampf (0.6.3): Name, Kosten zum Einsetzen, Häkchen und was
  // es tut. Dieselbe für den Charakter und seine Begleiter (0.6.7).
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { bezahlung, elementwort, freierVorrat, merkeEffekt, PUNKTE, rundeVon, rundenAus, setzeBenutzt, setzeEin, setzeGewirkt, ZUSTAND } from "../../lib/faehigkeit";
  import type { Kampf, Kampfaktion } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, BEGRENZT, BEIM_WIRKEN } from "../../lib/regelwerk";
  import Knopf from "../../design/Knopf.svelte";

  type Props = { blatt: Bogenblatt; a: Kampfaktion; staende: Kampf["staende"]; waffenton?: number; /** Die Aktionsart steht dabei, wo keine Überschrift sie nennt. */ mitart?: boolean; onherkunft: (id: string) => void };
  let { blatt, a: roh, staende, waffenton, mitart = false, onherkunft }: Props = $props();
  /** Bei einem Begleiter heißt der Vorrat im Kern nur „begleiter:“, hier ist es seiner. */
  const a = $derived({ ...roh, kosten: roh.kosten.map((k) => { const s = k.vorrat === PUNKTE ? staende.find((x) => x.id.startsWith(PUNKTE)) : undefined; return k.vorrat === PUNKTE ? { ...k, vorrat: s?.id ?? k.vorrat, name: "Fähigkeitspunkte" } : k; }) });
  const verbraucht = (a: Kampfaktion) => a.grenzen.some((g) => g.benutzt >= g.anzahl);
  const zahlt = (a: Kampfaktion) => bezahlung(a, staende, buch.finde);
  const summe = (t: { menge: number; name: string }[]) => t.map((k) => `${k.menge} ${k.name}`).join(" und ");
  /** Womit man ein variables Element belegen kann (0.6.7). */
  const elemente = $derived(buch.eintraege.filter((e) => e.liste === "element" && !e.felder?.[BEIM_WIRKEN]));
  const waehle = (a: Kampfaktion, element: string) => void blatt.aendere((b) => setzeGewirkt(b, a.id, element), `„${a.name}“ mit ${buch.finde(element)?.name ?? "anderem Element"}`);
  /** Kostet es Leben, fragt die App einmal nach. */
  let frage = $state<string | null>(null);
  function einsetzen(a: Kampfaktion, sicher = false) {
    if (!sicher && zahlt(a).ersatz) return void (frage = frage === a.id ? null : a.id);
    frage = null;
    void blatt.aendere((b) => setzeEin(b, a, staende, buch.finde), `„${a.name}“ eingesetzt`).then((ok) => ok && fragDauer(a));
  }
  // Wie lange es wirkt (0.6.11): Nennt der Text genau eine Dauer in Runden, ist
  // sie vorgeschlagen. Sonst fragt die App nur, solange Runden gezählt werden.
  let dauer = $state<string | null>(null);
  function fragDauer(a: Kampfaktion) {
    const vorschlag = rundenAus(a);
    if (vorschlag === null && !rundeVon(blatt.bogen!)) return;
    dauer = vorschlag === null ? "" : String(vorschlag);
  }
  const dauerGut = $derived(dauer !== null && Number.isInteger(Number(dauer)) && Number(dauer) > 0);
  async function merke(a: Kampfaktion) {
    if (!dauerGut) return;
    const n = Number(dauer);
    if (await blatt.aendere((b) => merkeEffekt(b, a.name, n), `„${a.name}“ läuft ${n} ${n === 1 ? "Runde" : "Runden"}`)) dauer = null;
  }
  // Ein Zauber ohne feste Kosten: Die Menge sagst du beim Wirken (0.6.11).
  const frei = $derived(roh.art === "zauber" && !roh.kosten.some((k) => k.menge) && /Kosten:/i.test(roh.text));
  let menge = $state<{ zahl: string; vorrat: string } | null>(null);
  const mengeGut = $derived(!!menge?.vorrat && Number.isInteger(Number(menge.zahl)) && Number(menge.zahl) > 0);
  const zahlbar = $derived(staende.filter((s) => s.hoechstens > 0 && !s.id.includes(":")));
  function wirkeFrei(a: Kampfaktion) {
    if (!menge || !mengeGut) return;
    const s = staende.find((x) => x.id === menge!.vorrat);
    const mit: Kampfaktion = { ...a, kosten: [{ vorrat: menge.vorrat, name: s?.name ?? menge.vorrat, menge: Number(menge.zahl), sonst: null }] };
    void blatt.aendere((b) => setzeEin(b, mit, staende, buch.finde), `„${a.name}“ für ${menge.zahl} ${s?.name ?? ""} eingesetzt`).then((ok) => ok && ((menge = null), fragDauer(a)));
  }
  const je = (w: string) => BEGRENZT.find((b) => b.wert === w)?.anzeige ?? w;
  const hake = (a: Kampfaktion, g: Kampfaktion["grenzen"][number], i: number) => blatt.aendere((b) => setzeBenutzt(b, g, i < g.benutzt ? i : i + 1), `„${a.name}“ ${i < g.benutzt ? "wieder frei" : "eingesetzt"}`).then((ok) => ok && i >= g.benutzt && fragDauer(a));
  const angaben = (a: Kampfaktion) => [mitart && a.aktionsarten.map(aktionsart).join(", "), a.art === "technik" && a.quelle && `Technik: ${a.quelle}`, a.felder.Schaden && `Schaden ${a.felder.Schaden}${a.schadensformel ? ` (${a.schadensformel})` : ""}`, a.felder[ZUSTAND] && `Zustand ${a.felder[ZUSTAND]}`, a.felder.Reichweite, a.felder.Dauer && `Dauer ${a.felder.Dauer}`, !a.element_frei && elementwort(a, buch.finde)].filter(Boolean).join(" · ");
</script>

<li class:aus={verbraucht(a)} data-waffe={waffenton}>
  <div class="oben">
    <strong class="name" title={a.quelle || undefined}>{a.name}</strong>
    {#if a.angriff !== null}<button type="button" class="zahl" aria-label={`Attacke mit ${a.name}: ${a.angriff}. Herkunft zeigen`} onclick={() => onherkunft(a.angriff_aus || `waffe:${a.id}`)}>AT {a.angriff}</button>{/if}
    {#if a.element_frei}
      <select class="elementwahl" aria-label={`Element für ${a.name}`} value={a.element} onchange={(e) => waehle(a, e.currentTarget.value)}>
        {#if !a.element}<option value="">Element wählen …</option>{/if}
        {#each elemente as e (e.id)}<option value={e.id}>{e.name}</option>{/each}
      </select>
    {/if}
    {#if a.kosten.some((k) => k.menge)}
      {@const z = zahlt(a)}
      <button type="button" class="zahl kosten" class:knapp={z.offen > 0} disabled={a.element_frei && !a.element} aria-expanded={z.ersatz ? frage === a.id : undefined} title={a.element_frei && !a.element ? "Wähle zuerst das Element" : z.offen ? "Dafür reicht es gerade nicht" : z.ersatz ? "Ein Teil kostet Leben, die App fragt vorher nach" : "Einsetzen: zieht die Kosten ab und hakt ab"} aria-label={`${a.name} einsetzen, kostet ${summe(z.teile)}`} onclick={() => einsetzen(a)}
        >{summe(z.teile)}{#each a.kosten.filter((k) => k.menge && k.sonst !== null) as k (k.vorrat)}<span class="sonst" title="Ohne die Regeln deiner Klasse"> ({k.sonst})</span>{/each}</button
      >
    {/if}
    {#if frei}<button type="button" class="zahl kosten" aria-expanded={!!menge} title="Die Kosten stehen nicht fest. Trag ein, wie viel du ausgibst." onclick={() => (menge = menge ? null : { zahl: "", vorrat: freierVorrat(a, staende) })}>Kosten …</button>{/if}
    {#each a.grenzen as g (g.id)}
      <span class="haken" role="group" aria-label={`${a.name}, ${g.anzahl}× ${je(g.je)}`}>
        {#if g.anzahl <= 5}
          {#each { length: g.anzahl } as _, i (i)}<button type="button" class="haekchen" aria-pressed={i < g.benutzt} aria-label={`${a.name}: ${i + 1}. Mal eingesetzt`} title={`${g.anzahl}× ${je(g.je)}`} onclick={() => hake(a, g, i)}></button>{/each}
        {:else}
          <button type="button" class="zahl" aria-label={`${a.name}: einmal weniger`} onclick={() => hake(a, g, Math.max(0, g.benutzt - 1))} disabled={!g.benutzt}>−</button>{g.benutzt}/{g.anzahl}<button type="button" class="zahl" aria-label={`${a.name}: einmal mehr`} onclick={() => hake(a, g, g.benutzt)} disabled={g.benutzt >= g.anzahl}>+</button>
        {/if}
        <span class="je">{je(g.je).replace("pro ", "/")}</span>
      </span>
    {/each}
  </div>
  {#if frage === a.id && zahlt(a).ersatz}
    {@const z = zahlt(a)}
    <div class="frage" role="alert">
      <span>Kostet {summe(z.teile)}.{#if z.leer} <strong>Danach ist nichts mehr übrig: {z.teile.filter((t) => t.ersatz).map((t) => t.name).join(", ")} fällt auf 0.</strong>{/if}</span>
      <Knopf onclick={() => einsetzen(a, true)}>Trotzdem einsetzen</Knopf>
      <Knopf art="still" onclick={() => (frage = null)}>Doch nicht</Knopf>
    </div>
  {/if}
  {#if menge}
    <form class="frage" onsubmit={(e) => (e.preventDefault(), wirkeFrei(a))}>
      <label>Wie viel? <input type="text" inputmode="numeric" size="4" bind:value={menge.zahl} aria-label={`Kosten für ${a.name}`} /></label>
      <select bind:value={menge.vorrat} aria-label="Woraus">{#each zahlbar as s (s.id)}<option value={s.id}>{s.name} ({s.aktuell})</option>{/each}</select>
      <Knopf type="submit" disabled={!mengeGut}>Abziehen</Knopf>
      <Knopf art="still" onclick={() => (menge = null)}>Doch nicht</Knopf>
    </form>
  {/if}
  {#if dauer !== null}
    <form class="frage" onsubmit={(e) => (e.preventDefault(), merke(a))}>
      <label>Wirkt wie viele Runden? <input type="text" inputmode="numeric" size="3" bind:value={dauer} aria-label={`Dauer von ${a.name} in Runden`} /></label>
      <Knopf type="submit" disabled={!dauerGut}>Mitzählen</Knopf>
      <Knopf art="still" onclick={() => (dauer = null)}>Nicht nötig</Knopf>
    </form>
  {/if}
  {#if angaben(a)}<span class="angaben">{angaben(a)}</span>{/if}
  {#if a.text}<span class="text">{a.text}</span>{/if}
</li>

<style>
  li {
    padding: var(--abstand-1) 0;
    border-top: var(--rahmen) solid var(--rand);
    line-height: 1.25;
  }
  li[data-waffe] {
    margin: 0 calc(-1 * var(--abstand-2));
    padding-inline: var(--abstand-2);
    background: color-mix(in oklab, var(--waffenton) 26%, transparent);
    box-shadow: inset 4px 0 0 var(--waffenton);
  }
  .oben {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--abstand-2);
  }
  .name {
    flex: 1 1 6em;
  }
  .aus .name {
    color: var(--text-leise);
    text-decoration: line-through;
  }
  .zahl,
  .haekchen {
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .zahl {
    min-height: 1.6em;
    padding: 0 0.4em;
    font-variant-numeric: tabular-nums;
  }
  .kosten {
    border-color: var(--aktion-reaktiv);
  }
  .frage {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
    padding: var(--abstand-1) 0;
  }
  .knapp {
    border-style: dashed;
    color: var(--text-leise);
  }
  .elementwahl {
    min-height: var(--ziel);
    max-width: 9em;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: inherit;
    font: inherit;
  }
  .zahl:hover:not(:disabled),
  .haekchen:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 30%, var(--flaeche-1));
  }
  .haken {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 3px;
  }
  .haekchen {
    width: 1.45em;
    height: 1.45em;
    padding: 0;
    line-height: 1;
  }
  .haekchen[aria-pressed="true"]::before {
    content: "✓";
    font-weight: 700;
  }
  .haekchen[aria-pressed="true"] {
    background: color-mix(in oklab, var(--bogen-messing-hell) 45%, var(--flaeche-1));
  }
  .je,
  .sonst,
  .text,
  .angaben {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .text,
  .angaben {
    display: block;
  }
  .text {
    white-space: pre-line;
  }
  .angaben {
    color: inherit;
  }
</style>
