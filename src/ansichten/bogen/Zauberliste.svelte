<script lang="ts">
  // Zauber, eigene Kampfkünste und Buffs am Bogen (0.6.3).
  import Knopf from "../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { ARTWORT, elementwort, vollstaendig, type Faehigkeitsart } from "../../lib/faehigkeit";
  import type { Bogenfaehigkeit } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, begrenzt, nameVon, zahl } from "../../lib/regelwerk";
  import Faehigkeitsfenster from "./Faehigkeitsfenster.svelte";
  import Zauberwahl from "./Zauberwahl.svelte";

  let { blatt, arten = ["zauber", "kampfkunst", "buff"], neu = ["zauber"] }: { blatt: Bogenblatt; arten?: Faehigkeitsart[]; neu?: Faehigkeitsart[] } = $props();
  const alle = $derived((blatt.bogen?.faehigkeiten ?? []).filter((f) => arten.includes(f.art as Faehigkeitsart)).map((f) => ({ f, voll: vollstaendig(f, buch.finde) })));
  const gruppen = $derived(arten.map((a) => ({ art: a, zeilen: alle.filter((x) => x.f.art === a) })).filter((g) => g.zeilen.length));
  const sammlung = $derived(buch.eintraege.some((e) => e.liste === "zauber"));
  let offen = $state<{ art: Faehigkeitsart; zeile: Bogenfaehigkeit | null } | null>(null);
  let sucht = $state(false);
  // Die Kosten, wie sie für diesen Charakter gelten.
  const preis = (id: string) => blatt.offen?.kampf.aktionen.find((a) => a.id === id)?.kosten.filter((k) => k.menge).map((k) => `${k.menge} ${k.name}`).join(" und ");
  const satz = (f: Bogenfaehigkeit) =>
    [f.aktionsarten?.map(aktionsart).join(", "), f.begrenzungen?.map(begrenzt).join(", "), elementwort(f, buch.finde), preis(f.id) || (f.kosten?.[0] ? `${zahl(f.kosten[0].menge)} ${nameVon(f.kosten[0].vorrat, buch.finde)}` : ""), ...Object.entries(f.felder ?? {}).filter(([, w]) => w).map(([k, w]) => `${k} ${w}`)].filter(Boolean).join(" · ");
</script>

{#each gruppen as g (g.art)}
  {#if gruppen.length > 1}<h4>{{ zauber: "Zauber", kampfkunst: "Eigene Kampfkünste", buff: "Buffs", eigen: "Fähigkeiten" }[g.art]}</h4>{/if}
  <ul>
    {#each g.zeilen as { f, voll } (f.id)}
      <li class={voll.aktionsarten?.[0]}>
        <button type="button" aria-label={`${ARTWORT[g.art]} „${voll.name}“ ändern`} onclick={() => (offen = { art: g.art, zeile: f })}>
          <strong>{voll.name || "ohne Namen"}</strong>{#if f.vorlage}<span class="leise geteilt">geteilt</span>{/if}
          <span class="satz">{satz(voll)}</span>
          {#if voll.text}<span class="text">{voll.text}</span>{/if}
        </button>
      </li>
    {/each}
  </ul>
{:else}
  <p class="leise">{arten.length === 1 ? "Noch nichts eingetragen." : "Noch keine Zauber."}</p>
{/each}
<div class="knoepfe">
  {#each neu as a (a)}<Knopf onclick={() => (offen = { art: a, zeile: null })}>{{ zauber: "Zauber eintragen", kampfkunst: "Eigene Kampfkunst eintragen", buff: "Buff eintragen", eigen: "Fähigkeit eintragen" }[a]}</Knopf>{/each}
  {#if neu.includes("zauber") && sammlung}<Knopf onclick={() => (sucht = true)}>Aus der Sammlung nehmen</Knopf>{/if}
</div>
{#if sucht}<Zauberwahl {blatt} onschliessen={() => (sucht = false)} />{/if}
{#if offen}<Faehigkeitsfenster {blatt} art={offen.art} zeile={offen.zeile} onschliessen={() => (offen = null)} />{/if}

<style>
  h4 {
    margin: var(--abstand-1) 0 0;
    color: var(--akzent-text);
    font-size: var(--text-klein);
  }
  p,
  ul {
    margin: 0;
  }
  ul {
    padding: 0;
    list-style: none;
  }
  li {
    border-top: var(--rahmen) solid var(--rand);
  }
  /* Die Farbe der Aktionsart (0.6.4), der Name steht daneben. */
  .haupt {
    --art: var(--aktion-haupt);
  }
  .neben {
    --art: var(--aktion-neben);
  }
  .schnell {
    --art: var(--aktion-schnell);
  }
  .reaktiv {
    --art: var(--aktion-reaktiv);
  }
  li:is(.haupt, .neben, .schnell, .reaktiv) {
    border-left: 4px solid var(--art);
    background: color-mix(in oklab, var(--art) 15%, transparent);
  }
  li button {
    width: 100%;
    min-height: var(--ziel);
    padding: 2px var(--abstand-1);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    line-height: 1.25;
    text-align: left;
    cursor: pointer;
  }
  li button:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 16%, transparent);
  }
  .geteilt {
    margin-left: var(--abstand-2);
  }
  .satz,
  .text {
    display: block;
    font-size: var(--text-klein);
  }
  .text {
    color: var(--text-leise);
    white-space: pre-line;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
</style>
