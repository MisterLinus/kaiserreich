<script lang="ts">
  // Zauber, eigene Kampfkünste und Buffs am Bogen (0.6.3).
  import Knopf from "../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import { alsRegel, ARTWORT, elementwort, fehltFuerListe, gleicherName, nurVerweis, setzeFaehigkeit, vollstaendig, type Faehigkeitsart } from "../../lib/faehigkeit";
  import { fehlertext, teileZauber, type Bogenfaehigkeit } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, begrenzt, nameVon, zahl } from "../../lib/regelwerk";
  import Faehigkeitsfenster from "./Faehigkeitsfenster.svelte";
  import Zauberwahl from "./Zauberwahl.svelte";

  let { blatt, arten = ["waffenlos", "zauber", "kampfkunst", "buff", "eigen"], neu = ["zauber"] }: { blatt: Bogenblatt; arten?: Faehigkeitsart[]; neu?: Faehigkeitsart[] } = $props();
  const alle = $derived((blatt.bogen?.faehigkeiten ?? []).filter((f) => arten.includes(f.art as Faehigkeitsart)).map((f) => ({ f, voll: vollstaendig(f, buch.finde) })));
  const gruppen = $derived(arten.map((a) => ({ art: a, zeilen: alle.filter((x) => x.f.art === a) })).filter((g) => g.zeilen.length));
  const sammlung = $derived(buch.eintraege.some((e) => e.liste === "zauber"));
  let offen = $state<{ art: Faehigkeitsart; zeile: Bogenfaehigkeit | null; aufnehmen?: boolean } | null>(null);
  let sucht = $state(false);
  const z = holeZustand();
  let laeuft = $state("");
  let fehler = $state<string | null>(null);
  /** Legt einen eigenen Zauber in die Zauberliste (0.6.19), zuerst nicht öffentlich. Danach verweist der
      Bogen auf sie. Fehlt etwas oder gibt es den Namen schon, klärt das Fenster es. */
  async function nimmAuf(f: Bogenfaehigkeit) {
    if (fehltFuerListe(f, buch.finde).length || gleicherName(buch.stand?.eintraege ?? [], f.name ?? "")) return void (offen = { art: "zauber", zeile: f, aufnehmen: true });
    laeuft = f.id;
    fehler = null;
    try {
      const e = { ...alsRegel(f, buch.finde), oeffentlich: false };
      await teileZauber($state.snapshot(e) as typeof e);
      if (await blatt.aendere((b) => setzeFaehigkeit(b, nurVerweis(f, e.id)), `Zauber „${e.name}“ in die Zauberliste aufgenommen`)) z.melde(`„${e.name}“ steht jetzt in der Zauberliste.`);
      else fehler = blatt.fehler;
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = "";
  }
  // Die Kosten, wie sie für diesen Charakter gelten.
  const preis = (id: string) => blatt.offen?.kampf.aktionen.find((a) => a.id === id)?.kosten.filter((k) => k.menge).map((k) => `${k.menge} ${k.name}`).join(" und ");
  const satz = (f: Bogenfaehigkeit) =>
    [f.aktionsarten?.map(aktionsart).join(", "), f.begrenzungen?.map(begrenzt).join(", "), elementwort(f, buch.finde), preis(f.id) || (f.kosten?.[0] ? `${zahl(f.kosten[0].menge)} ${nameVon(f.kosten[0].vorrat, buch.finde)}` : ""), ...(f.schadensteile ?? []).map((s) => `${s.hoehe} ${s.art ?? ""}`.trim()), ...Object.entries(f.felder ?? {}).filter(([, w]) => w).map(([k, w]) => `${k} ${w}`)].filter(Boolean).join(" · ");
</script>

{#each gruppen as g (g.art)}
  {#if gruppen.length > 1}<h4>{{ zauber: "Zauber", kampfkunst: "Eigene Kampfkünste", buff: "Buffs", eigen: "Fähigkeiten", waffenlos: "Waffenlose Angriffe" }[g.art]}</h4>{/if}
  <ul>
    {#each g.zeilen as { f, voll } (f.id)}
      <li class={voll.aktionsarten?.[0]}>
        <button type="button" aria-label={`${ARTWORT[g.art]} „${voll.name}“ ändern`} onclick={() => (offen = { art: g.art, zeile: f })}>
          <strong>{voll.name || "ohne Namen"}</strong>{#if f.vorlage}<span class="leise geteilt">geteilt</span>{/if}
          <span class="satz">{satz(voll)}</span>
          {#if voll.text}<span class="text">{voll.text}</span>{/if}
        </button>
        {#if g.art === "zauber" && !f.vorlage && z.darfRegeln}
          <Knopf art="still" disabled={!!laeuft} aria-label={`„${voll.name}“ in die Zauberliste aufnehmen`} onclick={() => nimmAuf(f)}>In die Zauberliste aufnehmen</Knopf>
        {/if}
      </li>
    {/each}
  </ul>
{:else}
  <p class="leise">{arten.length === 1 ? "Noch nichts eingetragen." : "Noch keine Zauber."}</p>
{/each}
<div class="knoepfe">
  {#each neu as a (a)}<Knopf onclick={() => (offen = { art: a, zeile: null })}>{{ zauber: "Zauber eintragen", kampfkunst: "Eigene Kampfkunst eintragen", buff: "Buff eintragen", eigen: "Fähigkeit eintragen", waffenlos: "Waffenlosen Angriff eintragen" }[a]}</Knopf>{/each}
  {#if neu.includes("zauber") && sammlung}<Knopf onclick={() => (sucht = true)}>Aus der Sammlung nehmen</Knopf>{/if}
</div>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if sucht}<Zauberwahl {blatt} onschliessen={() => (sucht = false)} />{/if}
{#if offen}<Faehigkeitsfenster {blatt} art={offen.art} zeile={offen.zeile} aufnehmen={offen.aufnehmen} onschliessen={() => (offen = null)} />{/if}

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
