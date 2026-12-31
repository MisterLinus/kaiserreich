<script lang="ts">
  // Die Fähigkeiten einer Form, einer Stufe oder eines Begleiters (0.6.7), mit
  // derselben Eingabe wie eigene Kampfkünste.
  import Knopf from "../../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenfaehigkeit } from "../../../lib/kern";
  import { regelbuch as buch } from "../../../lib/regelbuch.svelte";
  import { aktionsart, begrenzt, nameVon, zahl } from "../../../lib/regelwerk";
  import type { Faehigkeitsart } from "../../../lib/faehigkeit";
  import Faehigkeitsfenster from "../Faehigkeitsfenster.svelte";

  let { blatt, alle = $bindable(), punkte = false, waffenlos = false }: { blatt: Bogenblatt; alle: Bogenfaehigkeit[]; punkte?: boolean; /** Auch waffenlose Angriffe, etwa die Tierformen eines Artefakts (0.6.22). */ waffenlos?: boolean } = $props();
  let offen = $state<{ art: Faehigkeitsart; zeile: Bogenfaehigkeit | null } | null>(null);
  const satz = (f: Bogenfaehigkeit) => [f.aktionsarten?.map(aktionsart).join(", ") || "wirkt immer", f.begrenzungen?.map(begrenzt).join(", "), f.kosten?.[0] ? `${zahl(f.kosten[0].menge)} ${punkte ? "Fähigkeitspunkte" : nameVon(f.kosten[0].vorrat, buch.finde)}` : "", f.felder?.Schaden && `Schaden ${f.felder.Schaden}`, f.schadensteile?.map((s) => `${s.hoehe} ${s.art ?? ""}`.trim()).join(" und "), f.felder?.Zustand].filter(Boolean).join(" · ");
  const setze = (f: Bogenfaehigkeit) => (alle = alle.some((x) => x.id === f.id) ? alle.map((x) => (x.id === f.id ? f : x)) : [...alle, f]);
</script>

<div class="teil">
  <h3>Fähigkeiten</h3>
  {#if alle.length}
    <ul>{#each alle as f (f.id)}<li><button type="button" aria-label={`Fähigkeit „${f.name}“ ändern`} onclick={() => (offen = { art: f.art === "waffenlos" ? "waffenlos" : "eigen", zeile: $state.snapshot(f) as Bogenfaehigkeit })}><strong>{f.name}</strong> <span class="leise">{satz(f)}</span></button></li>{/each}</ul>
  {/if}
  <div class="neu">
    {#if waffenlos}<Knopf onclick={() => (offen = { art: "waffenlos", zeile: null })}>Waffenlosen Angriff eintragen</Knopf>{/if}
    <Knopf onclick={() => (offen = { art: "eigen", zeile: null })}>Fähigkeit eintragen</Knopf>
  </div>
</div>
{#if offen}<Faehigkeitsfenster {blatt} art={offen.art} zeile={offen.zeile} woanders={{ setze, nimm: (id) => (alle = alle.filter((x) => x.id !== id)), punkte }} onschliessen={() => (offen = null)} />{/if}

<style>
  .teil {
    display: grid;
    gap: var(--abstand-1);
  }
  .neu {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  h3 {
    margin: 0;
    font-size: 1em;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    border-top: var(--rahmen) solid var(--rand);
  }
  button {
    width: 100%;
    min-height: var(--ziel);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: var(--flaeche-2);
  }
</style>
