<script lang="ts">
  // Was der Charakter bei sich hat (0.6.3), in Ordnern, dazu der Geldbeutel.
  import { SvelteMap } from "svelte/reactivity";
  import Knopf from "../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { ladeBogenbild, type Bogengegenstand } from "../../lib/kern";
  import { legeAn } from "../../lib/bogen";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { geldteile } from "../../lib/beute.svelte";
  import { nameVon, zahl } from "../../lib/regelwerk";
  import Gegenstandsfenster from "./Gegenstandsfenster.svelte";
  import Geldbeutel from "./Geldbeutel.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const dinge = $derived(blatt.bogen?.gegenstaende ?? []);
  const ordner = $derived([...new Set(dinge.map((g) => g.ordner ?? "").filter(Boolean))].sort((a, b) => a.localeCompare(b, "de")));
  const gruppen = $derived([
    { titel: "Angelegt", dinge: dinge.filter((g) => g.angelegt) },
    { titel: "Dabei", dinge: dinge.filter((g) => !g.angelegt && !g.ordner) },
    ...ordner.map((o) => ({ titel: o, dinge: dinge.filter((g) => !g.angelegt && g.ordner === o) })),
  ].filter((g) => g.dinge.length));
  /** Was die Spielleitung verteilt hat, das Neueste oben (0.6.23). */
  const beute = $derived([...(blatt.bogen?.beute ?? [])].sort((a, b) => (b.am ?? 0) - (a.am ?? 0)));
  let offen = $state<string | null>(null);
  const gewaehlt = $derived(dinge.find((g) => g.id === offen) ?? null);

  const bilder = new SvelteMap<string, string>();
  const geholt = new Set<string>();
  $effect(() => {
    for (const g of dinge) {
      const name = g.bild;
      if (!name || geholt.has(name)) continue;
      geholt.add(name);
      ladeBogenbild(blatt.id, name).then((b) => b && bilder.set(name, b), () => geholt.delete(name));
    }
  });
  const wert = (g: Bogengegenstand) => (g.art === "waffe" ? [g.felder?.Schaden ?? buch.finde(g.vorlage ?? "")?.felder?.Schaden, blatt.rechnung?.werte.find((w) => w.id === `waffe:${g.id}`)?.zahl] : [undefined, undefined]);
  const lege = (g: Bogengegenstand) =>
    blatt.aendere((b) => legeAn(b, g.id), `„${g.name}“ ${g.angelegt ? "abgelegt" : "angelegt"}`);
</script>

<Geldbeutel {blatt} />
{#snippet zeile(x: (typeof beute)[number])}
  <li class="beute"><span>{[x.was, ...geldteile(x.geld, buch.finde)].filter(Boolean).join(", ")}</span><span class="text">{[x.von, x.am && new Date(x.am).toLocaleDateString("de-DE", { dateStyle: "medium" })].filter(Boolean).join(" · ")}</span></li>
{/snippet}
{#if beute.length}
  <section aria-label="Beute">
    <h4>Beute, die dazukam</h4>
    <ul>{#each beute.slice(0, 3) as x (x.id)}{@render zeile(x)}{/each}</ul>
    {#if beute.length > 3}<details><summary>Frühere ({beute.length - 3})</summary><ul>{#each beute.slice(3) as x (x.id)}{@render zeile(x)}{/each}</ul></details>{/if}
  </section>
{/if}
{#each gruppen as g (g.titel)}
  <section aria-label={g.titel}>
    <h4>{g.titel}</h4>
    <ul>
      {#each g.dinge as d (d.id)}
        {@const [schaden, at] = wert(d)}
        <li>
          {#if d.bild && bilder.get(d.bild)}<img src={bilder.get(d.bild)} alt="" />{/if}
          <button type="button" class="ding" aria-label={`${d.name || nameVon(d.vorlage, buch.finde)} ändern`} onclick={() => (offen = d.id)}>
            <span>{d.anzahl !== undefined && zahl(d.anzahl) !== "1" ? `${zahl(d.anzahl)}× ` : ""}<strong>{d.name || nameVon(d.vorlage, buch.finde)}</strong>{#if at !== undefined}<span class="werte"> AT {at}</span>{/if}{#if schaden}<span class="werte"> Schaden {schaden}</span>{/if}</span>
            {#if d.text}<span class="text">{d.text}</span>{/if}
          </button>
          <button type="button" class="lege" aria-pressed={!!d.angelegt} aria-label={`${d.name || nameVon(d.vorlage, buch.finde)} angelegt`} onclick={() => lege(d)}>{d.angelegt ? "ablegen" : "anlegen"}</button>
        </li>
      {/each}
    </ul>
  </section>
{:else}
  <p class="leise">Noch nichts dabei.</p>
{/each}
<div><Knopf onclick={() => (offen = "neu")}>Gegenstand eintragen</Knopf></div>
{#if offen === "neu"}<Gegenstandsfenster {blatt} {ordner} onschliessen={() => (offen = null)} />{:else if gewaehlt}<Gegenstandsfenster {blatt} ding={gewaehlt} bild={bilder.get(gewaehlt.bild ?? "")} {ordner} onschliessen={() => (offen = null)} />{/if}

<style>
  .beute {
    display: grid;
  }
  h4 {
    margin: var(--abstand-1) 0 0;
    color: var(--akzent-text);
    font-size: var(--text-klein);
  }
  p {
    margin: 0;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    border-top: var(--rahmen) solid var(--rand);
  }
  img {
    width: 2em;
    height: 2em;
    border-radius: var(--ecke-1);
    object-fit: cover;
  }
  .ding,
  .lege {
    min-height: var(--ziel);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .ding {
    flex: 1;
    min-width: 0;
    padding: 2px var(--abstand-1);
    line-height: 1.25;
    text-align: left;
  }
  .ding:hover,
  .lege:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 16%, transparent);
  }
  .lege {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .werte,
  .text {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .werte {
    margin-left: var(--abstand-2);
  }
  .text {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
</style>
