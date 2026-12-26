<script lang="ts">
  // Verbrauchsgüter, Waffen und Ausrüstung (0.6.7): ein Blick auf das
  // Inventar. Was man hier ändert, ist im Inventar geändert.
  import Knopf from "../../../design/Knopf.svelte";
  import { legeAn } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogengegenstand } from "../../../lib/kern";
  import { regelbuch as buch } from "../../../lib/regelbuch.svelte";
  import { nameVon, wertVonBruch, zahl } from "../../../lib/regelwerk";
  import Gegenstandsfenster from "../Gegenstandsfenster.svelte";

  let { blatt, was }: { blatt: Bogenblatt; was: "verbrauch" | "waffen" | "ausruestung" } = $props();
  const gehoert = (g: Bogengegenstand) => (was === "waffen" ? g.art === "waffe" : was === "verbrauch" ? g.art === "trank" : g.art !== "waffe" && g.art !== "trank" && g.art !== "geld" && (g.art === "ruestung" || g.art === "schild" || !!g.angelegt));
  const alles = $derived(blatt.bogen?.gegenstaende ?? []);
  const dinge = $derived(alles.filter(gehoert));
  const ordner = $derived([...new Set(alles.map((g) => g.ordner ?? "").filter(Boolean))]);
  const techniken = (g: Bogengegenstand) => (blatt.offen?.kampf.aktionen ?? []).filter((a) => a.art === "technik" && a.zu === g.id);
  let offen = $state<string | null>(null);
  const name = (g: Bogengegenstand) => g.name || nameVon(g.vorlage, buch.finde);
  const menge = (g: Bogengegenstand) => (g.anzahl === undefined ? 1 : wertVonBruch(g.anzahl));
  // Auf null bleibt es stehen, damit man es beim Nachkaufen wiederfindet.
  const setze = (g: Bogengegenstand, n: number) => blatt.aendere((b) => ({ ...b, gegenstaende: (b.gegenstaende ?? []).map((x) => (x.id === g.id ? { ...x, anzahl: n } : x)) }), `${name(g)}: ${n}`);
  const LEER = { verbrauch: "Noch nichts, das weniger wird. Trag im Inventar etwas als „Verbrauchsgut“ ein.", waffen: "Noch keine Waffe.", ausruestung: "Noch nichts zum Anlegen." };
</script>

<ul>
  {#each dinge as g (g.id)}
    {@const at = blatt.rechnung?.werte.find((w) => w.id === `waffe:${g.id}`)?.zahl}
    {@const schaden = g.felder?.Schaden ?? buch.finde(g.vorlage ?? "")?.felder?.Schaden}
    <li class:leer={was === "verbrauch" && menge(g) <= 0}>
      <button type="button" class="ding" aria-label={`${name(g)} ändern`} onclick={() => (offen = g.id)}>
        <strong>{name(g)}</strong>{#if was === "waffen"}{[at === undefined ? "" : ` AT ${at}`, schaden ? ` Schaden ${schaden}` : ""].filter(Boolean).join(" ·")}{/if}
        {#if g.text}<span class="leise zeile">{g.text}</span>{/if}
        {#each techniken(g) as t (t.id)}<span class="zeile"><strong>{t.name}:</strong> {t.text}</span>{/each}
      </button>
      {#if was === "verbrauch"}
        <span class="menge"><button type="button" class="rund" aria-label={`${name(g)}: eins weniger`} disabled={menge(g) < 1} onclick={() => setze(g, menge(g) - 1)}>−</button><strong>{zahl(g.anzahl ?? 1)}</strong><button type="button" class="rund" aria-label={`${name(g)}: eins mehr`} onclick={() => setze(g, menge(g) + 1)}>+</button></span>
      {:else}<Knopf aria-pressed={!!g.angelegt} aria-label={`${name(g)} ${g.angelegt ? "ablegen" : "anlegen"}`} onclick={() => blatt.aendere((b) => legeAn(b, g.id), `„${name(g)}“ ${g.angelegt ? "abgelegt" : "angelegt"}`)}>{g.angelegt ? "Ablegen" : "Anlegen"}</Knopf>{/if}
    </li>
  {:else}<li class="leise">{LEER[was]}</li>{/each}
</ul>
<div><Knopf onclick={() => (offen = "neu")}>{{ verbrauch: "Verbrauchsgut", waffen: "Waffe", ausruestung: "Ausrüstung" }[was]} eintragen</Knopf></div>
{#if offen}<Gegenstandsfenster {blatt} ding={alles.find((g) => g.id === offen) ?? null} neueArt={{ verbrauch: "trank", waffen: "waffe", ausruestung: "ruestung" }[was]} {ordner} onschliessen={() => (offen = null)} />{/if}

<style>
  ul {
    margin: 0 0 var(--abstand-1);
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
    border-top: var(--rahmen) solid var(--rand);
  }
  .leer {
    opacity: 0.6;
  }
  .ding {
    flex: 1;
    min-width: 0;
    min-height: var(--ziel);
    padding: var(--abstand-1);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .ding:hover,
  .rund:hover:not(:disabled) {
    background: color-mix(in oklab, var(--bogen-messing-hell) 16%, transparent);
  }
  .zeile {
    display: block;
    font-size: var(--text-klein);
  }
  .menge {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    font-variant-numeric: tabular-nums;
  }
  .rund {
    min-width: var(--ziel);
    min-height: var(--ziel);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
</style>
