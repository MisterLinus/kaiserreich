<script lang="ts">
  // Die schmale Ansicht für den Spieltisch (0.6.9): ein Feld für Ereignisse,
  // die laufenden Quests, die Fraktionen. Gedacht für ein halbes Fenster
  // neben einem anderen Programm.
  import { untrack } from "svelte";
  import Ereignisse from "../ansichten/kampagne/Ereignisse.svelte";
  import Queststand from "../ansichten/kampagne/Queststand.svelte";
  import Langtext from "../ansichten/bogen/Langtext.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { bogenliste } from "../lib/bogenliste.svelte";
  import { aendere, setzeSympathie, sympathie, sympathiewort, zahlwort, zeilen } from "../lib/kampagne";
  import { kampagnen as alle, Kampagnenblatt } from "../lib/kampagnen.svelte";
  import { kampagnenseite } from "../lib/seiten";
  import { nachStand, setzeQuest, sitzungsname } from "../lib/sitzungen";
  import { holeZustand } from "../lib/zustand.svelte";

  let { kampagne, sitzung }: { kampagne: string; sitzung: string } = $props();
  const z = holeZustand();
  const blatt = new Kampagnenblatt(untrack(() => kampagne), (s) => z.verlauf?.merke(s));
  $effect(() => alle.oeffne());
  $effect(() => bogenliste.oeffne(true));
  $effect(() => {
    const k = alle.stand?.kampagnen.find((x) => x.id === kampagne);
    if (alle.stand) untrack(() => blatt.nimm(k));
  });
  const k = $derived(blatt.kampagne);
  const s = $derived(k?.sitzungen?.find((x) => x.id === sitzung));
  const quests = $derived(k ? nachStand(zeilen(k, "quests")).filter((q) => !q.stand || q.stand === "offen" || q.stand === "laeuft" || zuletzt.has(q.id)) : []);
  // Was hier gerade abgeschlossen wurde, bleibt stehen, falls es ein Fehlgriff war.
  let zuletzt = $state.raw(new Set<string>());
  let auf = $state<string | null>(null);
  const zurueck = () => z.flaeche.zeige(kampagnenseite(kampagne));
  async function beende() {
    if (await blatt.aendere((x) => aendere(x, "sitzungen", sitzung, { stand: "beendet" }), "Sitzung beendet")) zurueck();
  }
  const stufe = (id: string, zu: string, um: number) => blatt.aendere((x) => ({ ...x, fraktionen: zeilen(x, "fraktionen").map((f) => (f.id === id ? setzeSympathie(f, zu, { wert: Math.max(-3, Math.min(3, (sympathie(f, zu).wert ?? 0) + um)) }, Date.now(), sitzung) : f)) }), um > 0 ? "Sympathie erhöht" : "Sympathie gesenkt");
</script>

<div class="bogenstil seite {wie.groesse}">
  {#if k && s}
    <header>
      <h2>{sitzungsname(s)}</h2>
      <Knopf art="still" onclick={zurueck}>Zur Kampagne</Knopf>
      {#if s.stand === "laeuft"}<Knopf onclick={beende}>Sitzung beenden</Knopf>{/if}
    </header>
    {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
    <section aria-label="Ereignisse"><Ereignisse {blatt} sitzung={s.id} /></section>
    {#if quests.length}
      <section>
        <h3>Quests</h3>
        {#each quests as q (q.id)}
          <div class="quest">
            <strong>{q.titel || "Ohne Titel"}</strong>
            <Queststand quest={q} onwahl={(stand) => ((zuletzt = new Set([...zuletzt, q.id])), blatt.aendere((x) => setzeQuest(x, q.id, (y) => ({ ...y, stand })), "Stand der Quest geändert"))} />
            {#each q.schritte ?? [] as t (t.id)}<label><input type="checkbox" checked={!!t.fertig} onchange={(e) => { const fertig = e.currentTarget.checked; void blatt.aendere((x) => setzeQuest(x, q.id, (y) => ({ ...y, schritte: y.schritte?.map((v) => (v.id === t.id ? { ...v, fertig } : v)) })), "Schritt abgehakt"); }} /> {t.text}{#if t.geheim}<span class="leise">(nur du)</span>{/if}</label>{/each}
          </div>
        {/each}
      </section>
    {/if}
    {#if k.mit_fraktionen && zeilen(k, "fraktionen").length > 1}
      <section>
        <h3>Fraktionen</h3>
        {#each zeilen(k, "fraktionen") as f (f.id)}
          <button type="button" class="klappe" aria-expanded={auf === f.id} onclick={() => (auf = auf === f.id ? null : f.id)}>{f.name || "Ohne Namen"}</button>
          {#if auf === f.id}
            {#each zeilen(k, "fraktionen").filter((x) => x.id !== f.id) as x (x.id)}
              {@const w = sympathie(f, x.id).wert ?? 0}
              <div class="stufen">
                <span>{x.name || "Ohne Namen"}: {sympathiewort(w)}</span>
                <button type="button" disabled={w <= -3} aria-label={`${f.name} zu ${x.name}: eine Stufe schlechter`} onclick={() => stufe(f.id, x.id, -1)}>−</button>
                <output>{zahlwort(w)}</output>
                <button type="button" disabled={w >= 3} aria-label={`${f.name} zu ${x.name}: eine Stufe besser`} onclick={() => stufe(f.id, x.id, 1)}>+</button>
              </div>
            {/each}
          {/if}
        {/each}
      </section>
    {/if}
    {#if s.plan?.trim()}<details><summary>Meine Vorbereitung</summary><Langtext fest text={s.plan} beschriftung="Vorbereitung" onfertig={async () => {}} /></details>{/if}
    <details><summary>Protokoll</summary><Langtext text={s.protokoll ?? ""} beschriftung="Protokoll" onfertig={(t) => blatt.aendere((x) => aendere(x, "sitzungen", s.id, { protokoll: t }), "Protokoll geändert")} /></details>
  {:else if alle.stand}<p>Diese Sitzung gibt es nicht mehr.</p><div><Knopf onclick={zurueck}>Zur Kampagne</Knopf></div>{/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    max-width: 46rem;
    padding: var(--abstand-4);
    border-radius: var(--ecke-2);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  h2 {
    flex: 1;
    min-width: 10rem;
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .quest {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  label,
  .stufen {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .stufen {
    padding-left: var(--abstand-4);
  }
  .stufen span {
    flex: 1;
  }
  .stufen button {
    width: var(--ziel);
    height: var(--ziel);
    padding: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    font-size: 1.3rem;
    line-height: 1;
    cursor: pointer;
  }
  .stufen button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  output {
    width: 2.5rem;
    text-align: center;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .klappe {
    min-height: calc(var(--ziel) + 4px);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    font-weight: 600;
    cursor: pointer;
  }
</style>
