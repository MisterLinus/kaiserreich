<script lang="ts">
  // Alle Begleiter eines Charakters (0.6.7). Wer nicht dabei ist, wirkt nicht
  // und steht nicht im Kampf.
  import { SvelteMap } from "svelte/reactivity";
  import Knopf from "../../../design/Knopf.svelte";
  import { aendereBegleiter, neuerBegleiter, nimmBegleiter, setzeBegleiter, VORLAGEN, vorratVon, WERTE, wertVon, zeigt } from "../../../lib/begleiter";
  import { zielVon } from "../../../lib/besonderheit";
  import { abweichungssatz, SCHUTZ } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import { ladeBogenbild, type Begleiter } from "../../../lib/kern";
  import { regelbuch as buch } from "../../../lib/regelbuch.svelte";
  import { aktionsart } from "../../../lib/regelwerk";
  import { seitenblick } from "../../../lib/seitenblick.svelte";
  import Vorrat from "../Vorrat.svelte";
  import Begleiterfenster from "./Begleiterfenster.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const alle = $derived(blatt.bogen?.begleiter ?? []);
  let sucht = $state(false);
  let offen = $state<{ x: Begleiter; neu: boolean } | null>(null);
  const bilder = new SvelteMap<string, string>();
  const geholt = new Set<string>();
  $effect(() => {
    for (const { bild } of alle) {
      if (!bild || geholt.has(bild)) continue;
      geholt.add(bild);
      ladeBogenbild(blatt.id, bild).then((b) => b && bilder.set(bild, b), () => geholt.delete(bild));
    }
  });
  const aendere = (x: Begleiter, neu: Partial<Begleiter>, was: string) => blatt.aendere((b) => aendereBegleiter(b, x.id, neu), `${x.name}: ${was}`);
  const zahlen = (x: Begleiter) => WERTE.filter((w) => zeigt(x, w) && wertVon(x, w) && !((w === "Leben" || w === "Fähigkeitspunkte") && vorratVon(x, w))).map((w) => [w, wertVon(x, w)]);
  const wirkung = (x: Begleiter) => (x.wirkung ?? []).map((a) => `${zielVon(a.ziel, blatt.rechnung, buch.finde)} ${abweichungssatz(a)}`).join(" · ");
</script>

{#each alle as x (x.id)}
  {@const leben = vorratVon(x, "Leben")}
  {@const punkte = vorratVon(x, "Fähigkeitspunkte")}
  <article class:ruht={x.ruht} aria-label={x.name}>
    {#if x.bild && bilder.get(x.bild)}<img src={bilder.get(x.bild)} alt="" />{/if}
    <div class="was">
      <h3>{x.name}{#if x.level}{" "}<span class="leise">Level {x.level}</span>{/if}{#if x.ruht}{" "}<span class="leise">(gerade nicht dabei)</span>{/if}</h3>
      {#if leben || punkte}
        <div class="staende">
          {#if leben}<Vorrat name="Leben" aktuell={leben.aktuell} hoechstens={leben.hoechstens} onsetze={(n) => aendere(x, { leben: n }, "Leben geändert")} />{/if}
          {#if punkte}<Vorrat name="Fähigkeitspunkte" aktuell={punkte.aktuell} hoechstens={punkte.hoechstens} onsetze={(n) => aendere(x, { punkte: Math.max(0, n) }, "Fähigkeitspunkte geändert")} />{/if}
          {#if (leben && leben.aktuell < leben.hoechstens) || (punkte && punkte.aktuell < punkte.hoechstens)}<Knopf art="still" aria-label={`${x.name} ganz auffüllen`} onclick={() => aendere(x, { leben: null, punkte: null }, "aufgefüllt")}>Auffüllen</Knopf>{/if}
        </div>
      {/if}
      {#if zahlen(x).length}<dl>{#each zahlen(x) as [w, zahl] (w)}<div><dt>{w}</dt><dd>{zahl}</dd></div>{/each}</dl>{/if}
      {#if zeigt(x, "Schutz und Schwächen")}{#each SCHUTZ as s (s.wert)}{@const da = (x.schutz ?? []).filter((y) => y.art === s.wert)}{#if da.length}<p><strong>{s.mehrere}:</strong> {da.map((y) => y.name).join(", ")}</p>{/if}{/each}{/if}
      {#if zeigt(x, "Wirkung auf dich") && wirkung(x)}<p><strong>Für dich:</strong> {wirkung(x)}</p>{/if}
      {#if zeigt(x, "Fähigkeiten")}{#each x.faehigkeiten ?? [] as f (f.id)}<p><strong>{f.name}</strong>{#if f.aktionsarten?.length}{" "}<span class="leise">{f.aktionsarten.map(aktionsart).join(", ")}</span>{/if}{#if f.text}: {f.text}{/if}</p>{/each}{/if}
      {#if x.text}<p class="leise lang">{x.text}</p>{/if}
      <div class="knoepfe">
        <Knopf aria-label={`${x.name} ändern`} onclick={() => (offen = { x, neu: false })}>Ändern</Knopf>
        <Knopf art="still" aria-label={x.ruht ? `${x.name} wieder mitnehmen` : `${x.name} zurücklassen`} onclick={() => aendere(x, { ruht: !x.ruht }, x.ruht ? "wieder dabei" : "zurückgelassen")}>{x.ruht ? "Wieder mitnehmen" : "Zurücklassen"}</Knopf>
        {#if x.ziel}<Knopf art="still" aria-label={`${x.name} im Wiki lesen`} onclick={() => seitenblick.zeige(x.ziel!)}>Im Wiki</Knopf>{/if}
      </div>
    </div>
  </article>
{:else}{#if !sucht}<p class="leise">Noch kein Begleiter.</p>{/if}{/each}
{#if sucht}
  <div class="vorlagen" role="group" aria-label="Womit möchtest du beginnen?">
    <p>Womit möchtest du beginnen? Alles lässt sich später ein- und ausblenden.</p>
    {#each VORLAGEN as v (v.id)}<button type="button" onclick={() => ((sucht = false), (offen = { x: neuerBegleiter(v.id), neu: true }))}><strong>{v.name}</strong><span class="leise">{v.satz}</span></button>{/each}
    <Knopf art="still" onclick={() => (sucht = false)}>Abbrechen</Knopf>
  </div>
{:else}<div><Knopf onclick={() => (sucht = true)}>Begleiter anlegen</Knopf></div>{/if}
{#if offen}
  <Begleiterfenster
    {blatt}
    alt={offen.x}
    neu={offen.neu}
    bild={bilder.get(alle.find((y) => y.id === offen!.x.id)?.bild ?? "")}
    onsichere={(x) => blatt.aendere((b) => setzeBegleiter(b, { ...x, bild: b.begleiter?.find((y) => y.id === x.id)?.bild }), `Begleiter „${x.name}“ ${offen?.neu ? "angelegt" : "geändert"}`)}
    onweg={async () => { const x = offen!.x; if (await blatt.aendere((b) => nimmBegleiter(b, x.id), `Begleiter „${x.name}“ weggenommen`)) offen = null; }}
    onschliessen={() => (offen = null)}
  />
{/if}

<style>
  article {
    display: flex;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .ruht {
    opacity: 0.7;
  }
  img {
    flex: none;
    width: 5em;
    height: 6em;
    border-radius: var(--ecke-1);
    object-fit: cover;
  }
  .was {
    display: grid;
    gap: var(--abstand-1);
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  h3,
  p,
  dl,
  dd {
    margin: 0;
  }
  h3 {
    font-size: 1.05em;
  }
  h3 span {
    font-size: var(--text-klein);
    font-weight: 400;
  }
  p {
    font-size: var(--text-klein);
  }
  .lang {
    white-space: pre-line;
  }
  .staende,
  .knoepfe,
  dl {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-3);
  }
  dl div {
    display: flex;
    gap: var(--abstand-1);
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    font-weight: 700;
  }
  .vorlagen {
    display: grid;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
  }
  .vorlagen > button {
    display: grid;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .vorlagen > button:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 20%, var(--flaeche-1));
  }
</style>
