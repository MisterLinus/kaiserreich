<script lang="ts">
  // Der Lebenslauf eines Charakters (0.6.26), das Neueste oben. Was die App
  // weiß, trägt sie selbst ein; dazu kommen eigene Zeilen. Ein Datum, das
  // niemand kennt, steht als „Datum unbekannt“ da.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { fehlertext, hoere, ladeLebenslauf, type Lebenszeile } from "../../lib/kern";
  import { festseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const z = holeZustand();
  const b = $derived(blatt.bogen!);
  let zeilen = $state.raw<Lebenszeile[] | null>(null);
  let fehler = $state<string | null>(null);
  let nr = 0;
  async function lade() {
    const meine = ++nr;
    try {
      const neu = await ladeLebenslauf(blatt.id);
      if (meine === nr) [zeilen, fehler] = [neu, null];
    } catch (e) {
      if (meine === nr) fehler = fehlertext(e);
    }
  }
  $effect(() => {
    void blatt.bogen;
    void lade();
  });
  // Eine Sitzung oder ein Abschluss ändert nicht den Bogen, sondern die Kampagne.
  $effect(() => {
    let weg = false;
    let ab: (() => void) | undefined;
    void Promise.resolve(hoere("kampagnen", () => void lade())).then((f) => (weg ? f?.() : (ab = f)), () => {});
    return () => {
      weg = true;
      ab?.();
    };
  });
  const lang = (ms: number) => new Date(ms).toLocaleDateString("de-DE", { dateStyle: "long" });
  function wann(x: Lebenszeile) {
    if (x.art === "kampagne") return `${x.am ? lang(x.am) : "Beginn unbekannt"}${x.laeuft ? ", läuft noch" : ` bis ${x.bis ? lang(x.bis) : "unbekannt"}`}`;
    return x.am ? lang(x.am) : x.art === "eigen" && x.wann ? "" : "Datum unbekannt";
  }
  function titel(x: Lebenszeile) {
    if (x.art === "aufstieg") return `Level ${x.level} erreicht`;
    if (x.art === "kampagne") return `Kampagne „${x.titel || "Ohne Namen"}“`;
    if (x.art === "tod") return "Gefallen";
    if (x.art === "fassung") return x.text ? `Bogen eingefroren, Ende der Kampagne „${x.text}“` : x.titel ? `Bogen eingefroren: ${x.titel}` : "Bogen eingefroren";
    return x.titel || "Ohne Titel";
  }
  type Eintrag = { id: string; titel: string; text: string; datum: string; wann: string };
  let offen = $state<Eintrag | null>(null);
  const eigen = (id: string) => b.lebenslauf?.find((e) => `eigen:${e.id}` === id);
  const bearbeite = (id = "") => {
    const e = eigen(id);
    offen = { id: e?.id ?? "", titel: e?.titel ?? "", text: e?.text ?? "", datum: e?.datum ?? "", wann: e?.wann ?? "" };
  };
  async function speichere() {
    if (!offen?.titel.trim()) return;
    const neu = { ...offen, titel: offen.titel.trim(), text: offen.text.trim(), wann: offen.wann.trim(), id: offen.id || neueZeile() };
    const da = !!offen.id;
    if (await blatt.aendere((x) => ({ ...x, lebenslauf: da ? (x.lebenslauf ?? []).map((e) => (e.id === neu.id ? { ...e, ...neu } : e)) : [...(x.lebenslauf ?? []), neu] }), da ? "Lebenslauf geändert" : "Eintrag im Lebenslauf")) offen = null;
  }
  const loesche = (id: string) => blatt.aendere((x) => ({ ...x, lebenslauf: (x.lebenslauf ?? []).filter((e) => `eigen:${e.id}` !== id) }), "Eintrag im Lebenslauf gelöscht");
</script>

<div><Knopf onclick={() => bearbeite()}>Eintrag hinzufügen</Knopf></div>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if zeilen}
  <ol>
    {#each zeilen as x (x.id)}
      <li class={x.art}>
        <span class="leise">{[wann(x), x.wann].filter(Boolean).join(" · ")}</span>
        <strong>{titel(x)}</strong>
        {#if x.art === "eigen" && x.text}<p>{x.text}</p>{/if}
        {#if x.fassung || x.art === "eigen"}
          <div class="knoepfe">
            {#if x.fassung}<Knopf art="still" aria-label={`Bogen von damals ansehen: ${titel(x)}`} onclick={() => z.flaeche.zeige(festseite(blatt.id, x.fassung, x.datei))}>Bogen von damals ansehen</Knopf>{/if}
            {#if x.art === "eigen"}<Knopf art="still" aria-label={`${titel(x)} ändern`} onclick={() => bearbeite(x.id)}>Ändern</Knopf><Knopf art="still" aria-label={`${titel(x)} löschen`} onclick={() => loesche(x.id)}>Löschen</Knopf>{/if}
          </div>
        {/if}
      </li>
    {:else}<li class="leise">Noch steht hier nichts. Aufstiege, Kampagnen und Sitzungen trägt die App von selbst ein.</li>{/each}
  </ol>
{:else if !fehler}<p class="leise">Lädt …</p>{/if}

{#if offen}
  <Fenster titel={offen.id ? "Eintrag ändern" : "Eintrag hinzufügen"} onschliessen={() => (offen = null)}>
    <form id="lebenseintrag" onsubmit={(e) => { e.preventDefault(); void speichere(); }}>
      <Textfeld beschriftung="Was ist geschehen?" bind:wert={offen.titel} maxlength={120} />
      <label>Mehr dazu, freiwillig <textarea rows="4" bind:value={offen.text}></textarea></label>
      <label>Tag, freiwillig <input type="date" bind:value={offen.datum} /></label>
      <p class="leise">Der Tag bestimmt die Stelle in der Zeitleiste. Ohne ihn steht der Eintrag ganz unten.</p>
      <Textfeld beschriftung="Datum in der Spielwelt, freiwillig" bind:wert={offen.wann} maxlength={80} />
    </form>
    {#snippet fuss()}<Knopf art="haupt" type="submit" form="lebenseintrag" disabled={!offen?.titel.trim()}>Speichern</Knopf><Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  ol {
    margin: var(--abstand-2) 0 0;
    padding: 0 0 0 var(--abstand-4);
    border-left: 2px solid var(--bogen-linie);
    list-style: none;
  }
  li {
    position: relative;
    display: grid;
    gap: 2px;
    padding: 0 0 var(--abstand-4);
  }
  /* Ein Punkt auf der Linie, größer bei Kampagne und Tod. */
  li::before {
    content: "";
    position: absolute;
    top: 0.45em;
    left: calc(-1 * var(--abstand-4) - 6px);
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--bogen-messing-hell);
  }
  .kampagne::before,
  .tod::before {
    left: calc(-1 * var(--abstand-4) - 9px);
    width: 16px;
    height: 16px;
    background: var(--bogen-siegel);
  }
  .kampagne strong,
  .tod strong {
    font-family: var(--bogen-schrift-titel);
    font-size: 1.25em;
    font-weight: 400;
  }
  p {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  form,
  label {
    display: grid;
    gap: var(--abstand-2);
  }
  textarea,
  input {
    min-height: var(--ziel);
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
