<script lang="ts">
  // Eine Reise durchrechnen (0.6.21), nur für die Spielleitung. Gerechnet wird
  // im Kern, gespeichert nur ein Termin, und der erst auf Klick.
  import { tick } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { lege as legeZeile } from "../../lib/kampagne";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { berechneReise, fehlertext, type Landkarte, type Reise } from "../../lib/kern";
  import { WEGARTEN } from "../../lib/landkarte";
  import { dauerwort } from "../../lib/machtapparat";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";

  let { blatt, karte, welt, form, stationen = $bindable() }: {
    blatt: Kampagnenblatt;
    karte: Landkarte;
    welt: string;
    /** Breite durch Höhe des Kartenbilds. */
    form: number;
    /** Die `id`s der angeklickten Orte, der Start zuerst. */
    stationen: string[];
  } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);

  let eigenerTag = $state<string | null>(null);
  const aufbruch = $derived(eigenerTag ?? k.heute ?? "");
  const arten = $derived(karte.reisearten ?? []);
  /** Je Etappe die eigene Reiseart und der gewählte Weg. Neue übernehmen die Reiseart davor. */
  let je = $state<{ art: string; weg: string }[]>([]);
  const artVon = (i: number): string => [...je.slice(0, i + 1)].reverse().find((e) => arten.some((a) => a.id === e?.art))?.art ?? arten[0]?.id ?? "";
  const setzeEtappe = (i: number, neu: Partial<{ art: string; weg: string }>) => (je = Array.from({ length: Math.max(je.length, i + 1) }, (_, n) => (n === i ? { ...(je[n] ?? { art: "", weg: "" }), ...neu } : (je[n] ?? { art: "", weg: "" }))));
  let dazu = $state<string[]>([]);

  const wunsch = $derived({
    aufbruch,
    etappen: stationen.slice(1).map((nach, i) => ({ von: stationen[i], nach, art: artVon(i), weg: je[i]?.weg ?? "" })),
    zuschlaege: dazu,
    hoehe: 1 / form,
  });
  let r = $state.raw<Reise | null>(null);
  let fehler = $state<string | null>(null);
  $effect(() => {
    if (!wunsch.etappen.length) return void (r = null);
    let gilt = true;
    berechneReise(welt, karte, wunsch).then((x) => gilt && ([r, fehler] = [x, null]), (e) => gilt && ([r, fehler] = [null, fehlertext(e)]));
    return () => (gilt = false);
  });

  const ortsname = (id: string) => karte.orte?.find((o) => o.id === id)?.name || "Ohne Namen";
  const orte = $derived([{ wert: "", anzeige: stationen.length ? "Nächste Station …" : "Start …" }, ...(karte.orte ?? []).filter((o) => o.id !== stationen.at(-1)).map((o) => ({ wert: o.id, anzeige: o.name || "Ohne Namen" })).sort((a, b) => a.anzeige.localeCompare(b.anzeige, "de"))]);
  // Was gewählt ist, fällt gleich aus der Liste. Danach steht dort wieder die Aufforderung (0.6.22).
  let naechste = $state("");
  async function nimmStation(o: string) {
    if (!o) return;
    naechste = o;
    stationen = [...stationen, o];
    await tick();
    naechste = "";
  }
  const km = (n: number, geschaetzt: boolean) => `${n.toLocaleString("de-DE")} km${geschaetzt ? " (geschätzt)" : ""}`;
  const wegart = (w: string) => WEGARTEN.find((a) => a.wert === w)?.anzeige ?? "";

  function kuerze() {
    stationen = stationen.slice(0, -1);
    je = je.slice(0, Math.max(0, stationen.length - 1));
  }
  function leere() {
    [stationen, je, dazu] = [[], [], []];
  }
  let titel = $state<string | null>(null);
  const vorschlag = $derived(stationen.length > 1 ? `Ankunft in ${ortsname(stationen.at(-1)!)}, von ${ortsname(stationen[0])}` : "");
  async function inDieListe() {
    const datum = r!.ankunft;
    const t = (titel ?? vorschlag).trim() || vorschlag;
    if (await blatt.aendere((x) => legeZeile(x, "termine", { id: neueZeile(), datum, titel: t }), "Termin aus einer Reise angelegt")) z.melde(`„${t}“ steht am ${datum} bei den Terminen im Machtapparat.`);
  }
</script>

<section class="kaertchen" aria-label="Reise planen">
  <h4>Reise planen, nur für dich</h4>
  {#if !arten.length}
    <p>Trag zuerst unter „Wege und Tempo“ ein, wie schnell jemand reist, oder hol beides über „Neue Lieferung“.</p>
  {:else}
    <Schreibfeld einzeilig beschriftung="Aufbruch" platzhalter="etwa 3. Mai 788" text={aufbruch} onfertig={async (t) => (eigenerTag = t.trim() || null)} />
    <p class="leise">Klick die Orte auf der Karte der Reihe nach an oder wähle sie hier.</p>
    <Auswahl nebenbei beschriftung={stationen.length ? "Station" : "Start"} moeglichkeiten={orte} bind:wert={() => naechste, nimmStation} />
    {#if stationen.length}
      <ol>
        <li><strong>{ortsname(stationen[0])}</strong></li>
        {#each stationen.slice(1) as s, i (i)}
          {@const e = r?.etappen[i]}
          <li>
            <strong>{ortsname(s)}</strong>
            <Auswahl nebenbei beschriftung="Reiseart" aria-label={`Reiseart nach ${ortsname(s)}`} moeglichkeiten={arten.map((a) => ({ wert: a.id, anzeige: a.name || "Ohne Namen" }))} bind:wert={() => artVon(i), (art) => setzeEtappe(i, { art, weg: "" })} />
            {#if e && e.auswahl.length > 1}<Auswahl nebenbei beschriftung="Weg" moeglichkeiten={e.auswahl.map((w) => ({ wert: w.weg, anzeige: `${w.name}, ${km(w.km, false)}` }))} bind:wert={() => e.weg, (weg) => setzeEtappe(i, { weg })} />{/if}
            {#if e?.fehler}<Hinweis art="warnung" ruhig>{e.fehler}</Hinweis>
            {:else if e}<span class="leise">{km(e.km, e.geschaetzt)}, {wegart(e.wegart)}, {e.tage === "1" ? "1 Tag" : `${e.tage} Tage`}</span>{/if}
          </li>
        {/each}
      </ol>
      <div class="zeile"><Knopf onclick={kuerze}>Letzte Station weg</Knopf><Knopf art="still" onclick={leere}>Neu anfangen</Knopf></div>
    {/if}
    {#each karte.zuschlaege ?? [] as x (x.id)}
      <label class="haken"><input type="checkbox" checked={dazu.includes(x.id)} onchange={(e) => (dazu = e.currentTarget.checked ? [...dazu, x.id] : dazu.filter((d) => d !== x.id))} /> <span>{x.name || "Ohne Namen"}: {dauerwort(x.tage ?? 0)} dazu{#if x.wann}{" "}<span class="leise">· {x.wann}</span>{/if}</span></label>
    {/each}
    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    <div role="status">
      {#if r && r.tage !== null}
        <p class="ergebnis"><strong>{km(r.km, r.geschaetzt)} · {dauerwort(r.tage)}{r.ankunft ? ` · Ankunft ${r.ankunft}` : ""}</strong></p>
        <p class="leise">Die Tage je Reiseart sind zusammengezählt und dann aufgerundet.</p>
        {#if r.fehler}<Hinweis art="warnung" ruhig>{r.fehler}</Hinweis>{/if}
      {/if}
    </div>
    {#if r?.ankunft}
      {#key vorschlag}<Schreibfeld einzeilig beschriftung="So heißt der Termin" text={titel ?? vorschlag} onfertig={async (t) => (titel = t.trim() || null)} />{/key}
      <div><Knopf art="haupt" onclick={inDieListe}>In die Fälligliste</Knopf></div>
    {/if}
  {/if}
</section>

<style>
  .kaertchen,
  ol,
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .kaertchen {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  ol {
    padding: 0;
    list-style: none;
  }
  li {
    padding-left: var(--abstand-3);
    border-left: 3px solid var(--k-ton, var(--k-linie));
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .haken {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  ol,
  p,
  h4 {
    margin: 0;
  }
</style>
